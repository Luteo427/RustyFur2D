# Записи 700001–701000

[По модулям](README.md) · [Предыдущий том](symbols-0700.md) · [Следующий том](symbols-0702.md)

<a id="sym-700001"></a>

## UMockCharacterAbilityComponent::InitializeNetworkPredictionProxy

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockCharacterAbilitySimulation.cpp, строка 94 · function

```
void UMockCharacterAbilityComponent::InitializeNetworkPredictionProxy()
```

AST · строки 94–102

```
96 Вызывает check(UpdatedComponent)
98 Записывает в OwnedAbilitySimulation значение MakePimpl<FMockCharacterAbilitySimulation>()
99 Вызывает InitMockCharacterAbilitySimulation(OwnedAbilitySimulation.Get())
101 Вызывает NetworkPredictionProxy.Init<FMockCharacterAbilityModelDef>(GetWorld(), GetReplicationProxies(), OwnedAbilitySimulation.Get(), this)
```

<a id="sym-700002"></a>

## UMockCharacterAbilityComponent::InitMockCharacterAbilitySimulation

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockCharacterAbilitySimulation.cpp, строка 104 · function

```
void UMockCharacterAbilityComponent::InitMockCharacterAbilitySimulation(FMockCharacterAbilitySimulation * Simulation)
```

AST · строки 104–108

```
106 Записывает в ActiveAbilitySimulation значение Simulation
107 Вызывает InitCharacterMotionSimulation(Simulation)
```

<a id="sym-700003"></a>

## UMockCharacterAbilityComponent::InitializeSimulationState

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockCharacterAbilitySimulation.cpp, строка 110 · function

```
void UMockCharacterAbilityComponent::InitializeSimulationState(FMockCharacterAbilitySyncState * SyncState,FMockCharacterAbilityAuxState * AuxState)
```

Передаёт управление Super::InitializeSimulationState с аргументами SyncState, AuxState. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает Super::InitializeSimulationState(SyncState, AuxState)
```

<a id="sym-700004"></a>

## UMockCharacterAbilityComponent::ProduceInput

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockCharacterAbilitySimulation.cpp, строка 115 · function

```
void UMockCharacterAbilityComponent::ProduceInput(const int32 SimTimeMS,FMockCharacterAbilityInputCmd * Cmd)
```

Передаёт управление ProduceInputDelegate.ExecuteIfBound с аргументами SimTimeMS, *Cmd. Сам вызов записан как отдельная инструкция.

AST · строки 115–119

```
118 Вызывает ProduceInputDelegate.ExecuteIfBound(SimTimeMS, *Cmd)
```

<a id="sym-700005"></a>

## UMockCharacterAbilityComponent::FinalizeFrame

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockCharacterAbilitySimulation.cpp, строка 121 · function

```
void UMockCharacterAbilityComponent::FinalizeFrame(const FMockCharacterAbilitySyncState * SyncState,const FMockCharacterAbilityAuxState * AuxState)
```

AST · строки 121–154

```
123 Вызывает npCheckSlow(SyncState)
124 Вызывает npCheckSlow(AuxState)
126 Вызывает UCharacterMotionComponent::FinalizeFrame(SyncState, AuxState)
128 Если (AuxState->bIsSprinting != bIsSprinting)
130   Записывает в bIsSprinting значение AuxState->bIsSprinting
131   Вызывает OnSprintStateChange.Broadcast(AuxState->bIsSprinting)
134 Объявляет — const bool bLocalIsDashing = (AuxState->DashTimeLeft > 0);
135 Если (bLocalIsDashing != bIsDashing)
137   Записывает в bIsDashing значение bLocalIsDashing
138   Вызывает OnDashStateChange.Broadcast(bIsDashing)
141 Объявляет — const bool bLocalIsBlinking = (AuxState->BlinkWarmupLeft > 0);
142 Если (bLocalIsBlinking != bIsBlinking)
144   Записывает в bIsBlinking значение bLocalIsBlinking
145   Вызывает OnBlinkStateChange.Broadcast(bLocalIsBlinking)
148 Объявляет — const bool bLocalIsJumping = (AuxState->bIsJumping);
149 Если (bLocalIsJumping != bIsJumping)
151   Записывает в bIsJumping значение bLocalIsJumping
152   Вызывает OnJumpStateChange.Broadcast(bLocalIsJumping)
```

<a id="sym-700006"></a>

## UMockCharacterAbilityComponent::GetBlinkWarmupTimeSeconds

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockCharacterAbilitySimulation.cpp, строка 156 · function

```
float UMockCharacterAbilityComponent::GetBlinkWarmupTimeSeconds() const
```

AST · строки 156–159

```
158 Возвращает MockCharacterAbilityCVars::BlinkWarmupMS() / 1000.f
```

<a id="sym-700007"></a>

## UMockCharacterAbilityComponent::GetStamina

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockCharacterAbilitySimulation.cpp, строка 161 · function

```
float UMockCharacterAbilityComponent::GetStamina() const
```

AST · строки 161–168

```
163 Если (const FMockCharacterAbilitySyncState* Sync = NetworkPredictionProxy.ReadSyncState<FMockCharacterAbilitySyncState>())
165   Возвращает Sync->Stamina
167 Возвращает 0.f
```

<a id="sym-700008"></a>

## UMockCharacterAbilityComponent::GetMaxStamina

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockCharacterAbilitySimulation.cpp, строка 170 · function

```
float UMockCharacterAbilityComponent::GetMaxStamina() const
```

AST · строки 170–177

```
172 Если (const FMockCharacterAbilityAuxState* Aux = NetworkPredictionProxy.ReadAuxState<FMockCharacterAbilityAuxState>())
174   Возвращает Aux->MaxStamina
176 Возвращает 0.f
```

<a id="sym-700009"></a>

## FMockCharacterAbilitySimulation::SimulationTick

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockCharacterAbilitySimulation.cpp, строка 182 · function

```
void FMockCharacterAbilitySimulation::SimulationTick(const FNetSimTimeStep & TimeStep,const TNetSimInput<TMockCharacterAbilityBufferTypes> & Input,const TNetSimOutput<TMockCharacterAbilityBufferTypes> & Output)
```

AST · строки 182–415

```
206 Объявляет — const float DeltaSeconds = (float)TimeStep.StepMS / 1000.f;
209 Объявляет — FMockCharacterAbilityInputCmd LocalCmd = *Input.Cmd;
210 Объявляет — FMockCharacterAbilitySyncState LocalSync = *Input.Sync;
211 Объявляет — FMockCharacterAbilityAuxState LocalAux = *Input.Aux;
213 Объявляет — const bool bAlreadyBlinking = Input.Aux->BlinkWarmupLeft > 0;
214 Объявляет — const bool bAlreadyDashing = Input.Aux->DashTimeLeft > 0;
215 Объявляет — const bool bAllowNewActivations = !bAlreadyBlinking && !bAlreadyDashing;
224 Объявляет — const float NewStamina = FMath::Min<float>(LocalSync.Stamina + (DeltaSeconds * LocalAux.StaminaRegenRate), LocalAux.MaxStamina);
225 Записывает в LocalSync.Stamina значение NewStamina
226 Записывает в Output.Sync->Stamina значение NewStamina
233 Объявляет — static float BlinkCost = 25.f;
234 Объявляет — const int16 BlinkWarmupMS = MockCharacterAbilityCVars::BlinkWarmupMS();
236 Объявляет — auto GetBlinkDestination = [&LocalSync]() { static float BlinkDist = 1000.f; const FVector DestLocation = LocalSync.Location + LocalSync.Rotation.RotateVector(FVector(BlinkDist, 0.f, 0.f)); return DestLocation; };
243 Объявляет — const bool bBlinkActivate = (Input.Cmd->bBlinkPressed && Input.Sync->Stamina > BlinkCost && bAllowNewActivations);
244 Если (bBlinkActivate)
246   Записывает в LocalAux.BlinkWarmupLeft значение BlinkWarmupMS
251   Вызывает UE_LOGF(LogNetworkPrediction, Warning, "Invoking FMockCharacterAbilityBlinkActivateCue from sim")
255 Если (LocalAux.BlinkWarmupLeft > 0)
257   Объявляет — const int16 NewBlinkWarmupLeft = FMath::Max<int16>(0, LocalAux.BlinkWarmupLeft - TimeStep.StepMS);
258   Записывает в Output.Aux.Get()->BlinkWarmupLeft значение NewBlinkWarmupLeft
262   Вызывает LocalCmd.MovementInput.Set(0.f, 0.f, 0.f)
263   Записывает в LocalCmd.bDashPressed значение false
264   Записывает в LocalCmd.bSprintPressed значение false
265   Записывает в LocalCmd.RotationInput значение FRotator::ZeroRotator
267   Вызывает LocalSync.Velocity.Set(0.f, 0.f, 0.f)
269   Если (NewBlinkWarmupLeft <= 0)
271     Объявляет — const FVector DestLocation = GetBlinkDestination();
272     Объявляет — AActor* OwningActor = UpdatedComponent->GetOwner();
273     Вызывает check(OwningActor)
280     Если (OwningActor->TeleportTo(DestLocation, LocalSync.Rotation))
283       Объявляет — const FTransform UpdateComponentTransform = GetUpdateComponentTransform();
284       Записывает в LocalSync.Location значение UpdateComponentTransform.GetLocation()
286       Объявляет — const float NewStamina = FMath::Max<float>(0.f, LocalSync.Stamina - BlinkCost);
287       Записывает в LocalSync.Stamina значение NewStamina
288       Записывает в Output.Sync->Stamina значение NewStamina
332 Объявляет — static float DashCost = 25.f;
333 Объявляет — static int16 DashDurationMS = 500;
335 Объявляет — const bool bDashActivate = (Input.Cmd->bDashPressed && Input.Sync->Stamina > DashCost && bAllowNewActivations);
336 Если (bDashActivate)
339   Записывает в LocalAux.DashTimeLeft значение DashDurationMS
341   Объявляет — const float NewStamina = FMath::Max<float>(0.f, LocalSync.Stamina - DashCost);
342   Записывает в LocalSync.Stamina значение NewStamina
343   Записывает в Output.Sync->Stamina значение NewStamina
346 Если (LocalAux.DashTimeLeft > 0)
348   Объявляет — const int16 NewDashTimeLeft = FMath::Max<int16>(LocalAux.DashTimeLeft - (int16)(DeltaSeconds * 1000.f), 0);
349   Записывает в Output.Aux.Get()->DashTimeLeft значение NewDashTimeLeft
351   Записывает в LocalAux.MaxSpeed значение MockCharacterAbilityCVars::DashMaxSpeed()
352   Записывает в LocalAux.Acceleration значение MockCharacterAbilityCVars::DashAcceleration()
354   Вызывает LocalCmd.MovementInput.Set(1.f, 0.f, 0.f)
355   Записывает в LocalCmd.bBlinkPressed значение false
356   Записывает в LocalCmd.bSprintPressed значение false
358   Вызывает Super::SimulationTick(TimeStep, { &LocalCmd, &LocalSync, &LocalAux }, { Output.Sync, Output.Aux, Output.CueDispatch })
360   Если (NewDashTimeLeft == 0)
363     Вызывает Output.Sync->Velocity.Set(0.f, 0.f, 0.f)
366   Завершает вызов без значения
378 Объявляет — static float SprintBaseCost = 100.f;
379 Объявляет — static float SprintStartMinPCT = 0.15f;
381 Объявляет — bool bIsSprinting = false;
382 Если (Input.Cmd->bSprintPressed && bAllowNewActivations)
384   Объявляет — const float SprintCostThisFrame = SprintBaseCost * DeltaSeconds;
386   Если (Input.Aux->bIsSprinting)
389     Записывает в bIsSprinting значение LocalSync.Stamina > SprintCostThisFrame
391   Иначе
394     Записывает в bIsSprinting значение LocalSync.Stamina > (SprintStartMinPCT * LocalAux.MaxStamina)
397   Если (bIsSprinting)
399     Записывает в LocalAux.MaxSpeed значение MockCharacterAbilityCVars::SprintMaxSpeed()
401     Объявляет — const float NewStamina = FMath::Max<float>(0.f, LocalSync.Stamina - SprintCostThisFrame);
402     Записывает в LocalSync.Stamina значение NewStamina
403     Записывает в Output.Sync->Stamina значение NewStamina
409 Если (bIsSprinting != Input.Aux->bIsSprinting)
411   Записывает в Output.Aux.Get()->bIsSprinting значение bIsSprinting
414 Вызывает Super::SimulationTick(TimeStep, { &LocalCmd, &LocalSync, &LocalAux }, { Output.Sync, Output.Aux, Output.CueDispatch })
```

<a id="sym-700010"></a>

## FMockCharacterAbilitySimulation::SimulationTick::__anona70d94500102

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockCharacterAbilitySimulation.cpp, строка 237 · function

```
FMockCharacterAbilitySimulation::SimulationTick::__anona70d94500102()
```

Лямбда AST · строки 237–241

```
236 Захват лямбды — [&LocalSync]
238 Объявляет — static float BlinkDist = 1000.f;
239 Объявляет — const FVector DestLocation = LocalSync.Location + LocalSync.Rotation.RotateVector(FVector(BlinkDist, 0.f, 0.f));
240 Возвращает DestLocation
```

<a id="sym-700011"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockNetworkSimulation.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMockNetworkSim,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-700012"></a>

## FMockNetworkModelDef::NP_MODEL_BODY

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockNetworkSimulation.cpp, строка 80 · prototype

```
FMockNetworkModelDef::NP_MODEL_BODY()
```

[Одноимённые определения макроса](macros.md#macro-1585)

<a id="sym-700013"></a>

## FMockNetworkModelDef::GetName

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockNetworkSimulation.cpp, строка 86 · function

```
const TCHAR * FMockNetworkModelDef::GetName()
```

Возвращает результат TEXT с аргументами "MockNetSim". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает TEXT("MockNetSim")
```

<a id="sym-700014"></a>

## NP_MODEL_REGISTER

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockNetworkSimulation.cpp, строка 89 · prototype

```
NP_MODEL_REGISTER(FMockNetworkModelDef)
```

[Одноимённые определения макроса](macros.md#macro-1586)

<a id="sym-700015"></a>

## NETSIMCUESET_REGISTER

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockNetworkSimulation.cpp, строка 92 · prototype

```
NETSIMCUESET_REGISTER(UMockNetworkSimulationComponent,FMockCueSet)
```

[Одноимённые определения макроса](macros.md#macro-1580)

<a id="sym-700016"></a>

## FMockNetworkSimulation::SimulationTick

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockNetworkSimulation.cpp, строка 98 · function

```
void FMockNetworkSimulation::SimulationTick(const FNetSimTimeStep & TimeStep,const TNetSimInput<TMockNetworkSimulationBufferTypes> & Input,const TNetSimOutput<TMockNetworkSimulationBufferTypes> & Output)
```

AST · строки 98–123

```
100 Записывает в Output.Sync->Total значение Input.Sync->Total + (Input.Cmd->InputValue * Input.Aux->Multiplier * ((float)TimeStep.StepMS / 1000.f))
102 Если (Input.Cmd->InputValue > 0.f)
104   Вызывает UE_LOGF(LogMockNetworkSim, Warning, "[%d] Output.Sync->Total: %f. Input.Cmd->InputValue: %f... %d", TimeStep.Frame, Output.Sync->Total, Input.Cmd->InputValue, TimeStep.StepMS)
108 Если (ForceMispredict)
110   Объявляет — const float Fudge = FMath::FRand() * 100.f;
111   Обновляет Output.Sync->Total операцией += с Fudge
112   Вызывает UE_LOGF(LogMockNetworkSim, Warning, "ForcingMispredict via CVar. Fudge=%.2f. NewTotal: %.2f", Fudge, Output.Sync->Total)
114   Записывает в ForceMispredict значение false
117 Если ((int32)(Input.Sync->Total/10.f) < (int32)(Output.Sync->Total/10.f))
121   Вызывает Output.CueDispatch.Invoke<FMockCue>( FMath::Rand() % 1024 )
```

<a id="sym-700017"></a>

## UMockNetworkSimulationComponent::UMockNetworkSimulationComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockNetworkSimulation.cpp, строка 136 · function

```
UMockNetworkSimulationComponent::UMockNetworkSimulationComponent()
```

AST · строки 136–160

```
138 Записывает в PrimaryComponentTick.TickGroup значение TG_PrePhysics
139 Записывает в PrimaryComponentTick.bCanEverTick значение true
141 Записывает в bWantsInitializeComponent значение true
142 Записывает в bAutoActivate значение true
143 Вызывает SetIsReplicatedByDefault(true)
145 Записывает в bWantsInitializeComponent значение true
149 Если (HasAnyFlags(RF_ClassDefaultObject) == false && MockNetworkSimCVars::BindAutomatically > 0)
151   Если (ULocalPlayer* LocalPlayer = GetWorld()->GetFirstLocalPlayerFromController())
153     Вызывает LocalPlayer->Exec(GetWorld(), TEXT("setbind Five \"mns.DoLocalInput 1 | OnRelease mns.DoLocalInput 0\""), *GLog)
154     Вызывает LocalPlayer->Exec(GetWorld(), TEXT("setbind Six \"mns.RequestMispredict 1\""), *GLog)
156     Вызывает LocalPlayer->Exec(GetWorld(), TEXT("setbind Nine nms.Debug.LocallyControlledPawn"), *GLog)
157     Вызывает LocalPlayer->Exec(GetWorld(), TEXT("setbind Zero nms.Debug.ToggleContinous"), *GLog)
```

<a id="sym-700018"></a>

## UMockNetworkSimulationComponent::TickComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockNetworkSimulation.cpp, строка 162 · function

```
void UMockNetworkSimulationComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 162–187

```
164 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
166 Объявляет — const ENetRole OwnerRole = GetOwnerRole();
169 Если (OwnerRole == ROLE_Authority && MockNetworkSimCVars::RequestMispredict)
171   Записывает в ForceMispredict значение true
172   Записывает в MockNetworkSimCVars::RequestMispredict значение 0
175 Если (OwnerRole == ROLE_Authority && MockNetworkSimCVars::RequestOOBMod)
177   Вызывает NetworkPredictionProxy.WriteSyncState<FMockSyncState>([](FMockSyncState& Sync) { Sync.Total += 5000; }, "123")
182   Записывает в MockNetworkSimCVars::RequestOOBMod значение 0
186 Вызывает DrawDebugString( GetWorld(), GetOwner()->GetActorLocation() + FVector(0.f,0.f,100.f), *LexToString(MockValue), nullptr, FColor::White, 0.00001f )
```

<a id="sym-700019"></a>

## UMockNetworkSimulationComponent::TickComponent::__anon06dec21f0102

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockNetworkSimulation.cpp, строка 178 · function

```
UMockNetworkSimulationComponent::TickComponent::__anon06dec21f0102(FMockSyncState& Sync)
```

Лямбда AST · строки 178–180

```
177 Захват лямбды — []
179 Обновляет Sync.Total операцией += с 5000
```

<a id="sym-700020"></a>

## UMockNetworkSimulationComponent::HandleCue

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockNetworkSimulation.cpp, строка 189 · function

```
void UMockNetworkSimulationComponent::HandleCue(const FMockCue & MockCue,const FNetSimCueSystemParamemters & SystemParameters)
```

Передаёт управление UE_LOGF с аргументами LogMockNetworkSim, Display, "MockCue Handled! Value: %d", MockCue.RandomData. Сам вызов записан как отдельная инструкция.

AST · строки 189–192

```
191 Вызывает UE_LOGF(LogMockNetworkSim, Display, "MockCue Handled! Value: %d", MockCue.RandomData)
```

<a id="sym-700021"></a>

## UMockNetworkSimulationComponent::InitializeNetworkPredictionProxy

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockNetworkSimulation.cpp, строка 196 · function

```
void UMockNetworkSimulationComponent::InitializeNetworkPredictionProxy()
```

AST · строки 196–200

```
198 Записывает в MockNetworkSimulation значение MakeUnique<FMockNetworkSimulation>()
199 Вызывает NetworkPredictionProxy.Init<FMockNetworkModelDef>(GetWorld(), GetReplicationProxies(), MockNetworkSimulation.Get(), this)
```

<a id="sym-700022"></a>

## UMockNetworkSimulationComponent::InitializeSimulationState

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockNetworkSimulation.cpp, строка 202 · function

```
void UMockNetworkSimulationComponent::InitializeSimulationState(FMockSyncState * Sync,FMockAuxState * Aux)
```

AST · строки 202–208

```
204 Если (Sync)
206   Записывает в Sync->Total значение MockValue
```

<a id="sym-700023"></a>

## UMockNetworkSimulationComponent::ProduceInput

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockNetworkSimulation.cpp, строка 210 · function

```
void UMockNetworkSimulationComponent::ProduceInput(const int32 DeltaTimeMS,FMockInputCmd * Cmd)
```

AST · строки 210–220

```
212 Если (MockNetworkSimCVars::DoLocalInput)
214   Записывает в Cmd->InputValue значение (MockNetworkSimCVars::RandomLocalInput > 0 ? FMath::FRand() * 10.f : 1.f)
216 Иначе
218   Записывает в Cmd->InputValue значение 0.f
```

<a id="sym-700024"></a>

## UMockNetworkSimulationComponent::FinalizeFrame

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockNetworkSimulation.cpp, строка 222 · function

```
void UMockNetworkSimulationComponent::FinalizeFrame(const FMockSyncState * Sync,const FMockAuxState * Aux)
```

AST · строки 222–226

```
224 Вызывает npCheckSlow(Sync)
225 Записывает в MockValue значение Sync->Total
```

<a id="sym-700025"></a>

## __anon06dec21f0202

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockNetworkSimulation.cpp, строка 234 · function

```
__anon06dec21f0202(const TArray< FString >& InArgs, UWorld* World)
```

Лямбда AST · строки 234–266

```
233 Захват лямбды — []
235 Объявляет — bool bFoundWorld = false;
236 Объявляет — int32 NumToSpawn = 1;
237 Если (InArgs.Num() > 0)
239   Вызывает LexFromString(NumToSpawn, *InArgs[0])
242 Цикл — for (TObjectIterator<UWorld> It; It; ++It)
244   Если (It->WorldType == EWorldType::PIE && It->GetNetMode() != NM_Client)
246     Записывает в bFoundWorld значение true
247     Цикл — for (TActorIterator<APawn> ActorIt(*It); ActorIt; ++ActorIt)
249       Если (APawn* Pawn = *ActorIt)
252         Объявляет — UMockNetworkSimulationComponent* NewComponent = NewObject<UMockNetworkSimulationComponent>(Pawn);
253         Вызывает NewComponent->RegisterComponent()
258     Объявляет — AGameStateBase* GameState = It->GetGameState();
259     Цикл — for (int32 i=1; i < NumToSpawn; ++i)
261       Объявляет — UMockNetworkSimulationComponent* NewComponent = NewObject<UMockNetworkSimulationComponent>(GameState);
262       Вызывает NewComponent->RegisterComponent()
```

<a id="sym-700026"></a>

## TLocalTickService::TLocalTickService

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockNetworkSimulation.cpp, строка 296 · function

```
TLocalTickService::TLocalTickService(TModelDataStore<FMockNetworkModelDef> * InDataStore)
```

AST · строки 296–299

```
296 Инициализирует — : TLocalTickServiceBase<FMockNetworkModelDef>(InDataStore)
297 Пустое тело функции.
```

<a id="sym-700027"></a>

## TLocalTickService::RegisterInstance

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockNetworkSimulation.cpp, строка 301 · function

```
void TLocalTickService::RegisterInstance(FNetworkPredictionID ID)
```

AST · строки 301–304

```
303 Вызывает TLocalTickServiceBase<FMockNetworkModelDef>::RegisterInstance(ID)
```

<a id="sym-700028"></a>

## TLocalTickService::UnregisterInstance

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockNetworkSimulation.cpp, строка 306 · function

```
void TLocalTickService::UnregisterInstance(FNetworkPredictionID ID)
```

AST · строки 306–309

```
308 Вызывает TLocalTickServiceBase<FMockNetworkModelDef>::UnregisterInstance(ID)
```

<a id="sym-700029"></a>

## TLocalTickService::Tick

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockNetworkSimulation.cpp, строка 311 · function

```
void TLocalTickService::Tick(const FNetSimTimeStep & Step,const FServiceTimeStep & ServiceStep)
```

AST · строки 311–352

```
313 Вызывает SCOPE_CYCLE_COUNTER(STAT_NetworkPrediction_MockSimTick)
315 Если (MockNetworkSimCVars::UseParallelFor)
317   Объявляет — const int32 InputFrame = ServiceStep.LocalInputFrame;
318   Объявляет — const int32 OutputFrame = ServiceStep.LocalOutputFrame;
320   Объявляет — const int32 StartTime = Step.TotalSimulationTime;
321   Объявляет — const int32 EndTime = ServiceStep.EndTotalSimulationTime;
323   Объявляет — TArray<FInstance> InstancesToTickTempArray;
324   Вызывает InstancesToTick.GenerateValueArray(InstancesToTickTempArray)
326   Вызывает ParallelFor(InstancesToTickTempArray.Num(), [&](int32 Index) { FInstance& InstanceToTick = InstancesToTickTempArray[Index]; TInstanceData<ModelDef>& Instance = DataStore->Instances.GetByIndexChecked(InstanceToTick.InstanceIdx); TInstanceFrameState<ModelDef>& Frames = DataStore->Frames.GetByIndexChecked(InstanceToTick.FrameBufferIdx); typename TInstanceFrameState<ModelDef>::FFrame& InputFrameData = Frames.Buffer[InputFrame]; typename TInstanceFrameState<ModelDef>::FFrame& OutputFrameData = Frames.Buffer[OutputFrame]; UE_NP_TRACE_SIM_TICK(InstanceToTick.TraceID); // Copy current input into the output frame. This is redundant in the case where we are polling // local input but is needed in the other cases. Simpler to just copy it always. if (Instance.NetRole == ROLE_SimulatedProxy) { OutputFrameData.InputCmd = InputFrameData.InputCmd; } TTickUtil<ModelDef>::DoTick(Instance, InputFrameData, OutputFrameData, Step, EndTime, GetTickContext<false>(Instance.NetRole)); })
348 Иначе
350   Вызывает TLocalTickServiceBase<FMockNetworkModelDef>::Tick(Step, ServiceStep)
```

<a id="sym-700030"></a>

## TLocalTickService::Tick::__anon06dec21f0302

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockNetworkSimulation.cpp, строка 327 · function

```
TLocalTickService::Tick::__anon06dec21f0302(int32 Index)
```

Лямбда AST · строки 327–346

```
326 Захват лямбды — [&]
328 Объявляет — FInstance& InstanceToTick = InstancesToTickTempArray[Index];
330 Объявляет — TInstanceData<ModelDef>& Instance = DataStore->Instances.GetByIndexChecked(InstanceToTick.InstanceIdx);
331 Объявляет — TInstanceFrameState<ModelDef>& Frames = DataStore->Frames.GetByIndexChecked(InstanceToTick.FrameBufferIdx);
333 Объявляет — typename TInstanceFrameState<ModelDef>::FFrame& InputFrameData = Frames.Buffer[InputFrame];
334 Объявляет — typename TInstanceFrameState<ModelDef>::FFrame& OutputFrameData = Frames.Buffer[OutputFrame];
336 Вызывает UE_NP_TRACE_SIM_TICK(InstanceToTick.TraceID)
340 Если (Instance.NetRole == ROLE_SimulatedProxy)
342   Записывает в OutputFrameData.InputCmd значение InputFrameData.InputCmd
345 Вызывает TTickUtil<ModelDef>::DoTick(Instance, InputFrameData, OutputFrameData, Step, EndTime, GetTickContext<false>(Instance.NetRole))
```

<a id="sym-700031"></a>

## TLocalTickService::TickResim

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockNetworkSimulation.cpp, строка 354 · function

```
void TLocalTickService::TickResim(const FNetSimTimeStep & Step,const FServiceTimeStep & ServiceStep)
```

AST · строки 354–357

```
356 Вызывает TLocalTickServiceBase<FMockNetworkModelDef>::TickResim(Step, ServiceStep)
```

<a id="sym-700032"></a>

## TLocalTickService::BeginRollback

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockNetworkSimulation.cpp, строка 359 · function

```
void TLocalTickService::BeginRollback(const int32 LocalFrame,const int32 StartTimeMS,const int32 ServerFrame)
```

AST · строки 359–362

```
361 Вызывает TLocalTickServiceBase<FMockNetworkModelDef>::BeginRollback(LocalFrame, StartTimeMS, ServerFrame)
```

<a id="sym-700033"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionComponent.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMockRootMotionComponent,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-700034"></a>

## FMockRootMotionModelDef::NP_MODEL_BODY

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionComponent.cpp, строка 25 · prototype

```
FMockRootMotionModelDef::NP_MODEL_BODY()
```

[Одноимённые определения макроса](macros.md#macro-1585)

<a id="sym-700035"></a>

## FMockRootMotionModelDef::GetName

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionComponent.cpp, строка 31 · function

```
const TCHAR * FMockRootMotionModelDef::GetName()
```

Возвращает результат TEXT с аргументами "MockRootMotion". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает TEXT("MockRootMotion")
```

<a id="sym-700036"></a>

## FMockRootMotionModelDef::GetSortPriority

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionComponent.cpp, строка 32 · function

```
int32 FMockRootMotionModelDef::GetSortPriority()
```

AST · строки 32–32

```
32 Возвращает (int32)ENetworkPredictionSortPriority::PreKinematicMovers + 6
```

<a id="sym-700037"></a>

## NP_MODEL_REGISTER

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionComponent.cpp, строка 35 · prototype

```
NP_MODEL_REGISTER(FMockRootMotionModelDef)
```

[Одноимённые определения макроса](macros.md#macro-1586)

<a id="sym-700038"></a>

## UMockRootMotionComponent::SetUpdatedComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionComponent.cpp, строка 41 · function

```
void UMockRootMotionComponent::SetUpdatedComponent(USceneComponent * NewUpdatedComponent)
```

AST · строки 41–45

```
43 Вызывает Super::SetUpdatedComponent(NewUpdatedComponent)
44 Вызывает FindAndCacheAnimInstance()
```

<a id="sym-700039"></a>

## UMockRootMotionComponent::FindAndCacheAnimInstance

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionComponent.cpp, строка 47 · function

```
void UMockRootMotionComponent::FindAndCacheAnimInstance()
```

AST · строки 47–67

```
49 Если (AnimInstance != nullptr)
51   Завершает вызов без значения
54 Объявляет — AActor* Owner = GetOwner();
55 Вызывает npCheckSlow(Owner)
57 Объявляет — USkeletalMeshComponent* SkelMeshComp = Cast<USkeletalMeshComponent>(Owner->GetRootComponent());
58 Если (SkelMeshComp == nullptr)
60   Записывает в SkelMeshComp значение Owner->FindComponentByClass<USkeletalMeshComponent>()
63 Если (SkelMeshComp)
65   Записывает в AnimInstance значение SkelMeshComp->GetAnimInstance()
```

<a id="sym-700040"></a>

## UMockRootMotionComponent::InitializeNetworkPredictionProxy

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionComponent.cpp, строка 69 · function

```
void UMockRootMotionComponent::InitializeNetworkPredictionProxy()
```

AST · строки 69–89

```
71 Если (!npEnsureMsgf(UpdatedComponent != nullptr, TEXT("No UpdatedComponent set on %s. Skipping root motion init."), *GetPathName()))
73   Завершает вызов без значения
76 Вызывает FindAndCacheAnimInstance()
78 Если (!npEnsureMsgf(AnimInstance != nullptr, TEXT("No AnimInstance set on %s. Skipping root motion init."), *GetPathName()))
80   Завершает вызов без значения
83 Записывает в OwnedMockRootMotionSimulation значение MakeUnique<FMockRootMotionSimulation>()
84 Записывает в OwnedMockRootMotionSimulation->SourceStore значение this
85 Записывает в OwnedMockRootMotionSimulation->RootMotionComponent значение AnimInstance->GetOwningComponent()
86 Вызывает OwnedMockRootMotionSimulation->SetComponents(UpdatedComponent, UpdatedPrimitive)
88 Вызывает NetworkPredictionProxy.Init<FMockRootMotionModelDef>(GetWorld(), GetReplicationProxies(), OwnedMockRootMotionSimulation.Get(), this)
```

<a id="sym-700041"></a>

## UMockRootMotionComponent::InitializeSimulationState

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionComponent.cpp, строка 91 · function

```
void UMockRootMotionComponent::InitializeSimulationState(FMockRootMotionSyncState * SyncState,FMockRootMotionAuxState * AuxState)
```

AST · строки 91–101

```
96 Вызывает npCheckSlow(UpdatedComponent)
97 Вызывает npCheckSlow(SyncState)
99 Записывает в SyncState->Location значение UpdatedComponent->GetComponentLocation()
100 Записывает в SyncState->Rotation значение UpdatedComponent->GetComponentQuat().Rotator()
```

<a id="sym-700042"></a>

## UMockRootMotionComponent::ProduceInput

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionComponent.cpp, строка 103 · function

```
void UMockRootMotionComponent::ProduceInput(const int32 SimTimeMS,FMockRootMotionInputCmd * Cmd)
```

AST · строки 103–107

```
105 Вызывает npCheckSlow(Cmd)
106 Записывает в *Cmd значение PendingInputCmd
```

<a id="sym-700043"></a>

## UMockRootMotionComponent::RestoreFrame

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionComponent.cpp, строка 109 · function

```
void UMockRootMotionComponent::RestoreFrame(const FMockRootMotionSyncState * SyncState,const FMockRootMotionAuxState * AuxState)
```

AST · строки 109–116

```
111 Вызывает npCheckSlow(UpdatedComponent)
114 Объявляет — FTransform Transform(SyncState->Rotation.Quaternion(), SyncState->Location, UpdatedComponent->GetComponentTransform().GetScale3D() );
115 Вызывает UpdatedComponent->SetWorldTransform(Transform, false, nullptr, ETeleportType::TeleportPhysics)
```

<a id="sym-700044"></a>

## UMockRootMotionComponent::FinalizeFrame

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionComponent.cpp, строка 118 · function

```
void UMockRootMotionComponent::FinalizeFrame(const FMockRootMotionSyncState * SyncState,const FMockRootMotionAuxState * AuxState)
```

AST · строки 118–133

```
120 Вызывает npCheckSlow(AnimInstance)
122 Вызывает RestoreFrame(SyncState, AuxState)
127 Объявляет — UMockRootMotionSource* Source = ResolveRootMotionSource(AuxState->Source.GetID(), AuxState->Source.GetParamsDataView());
128 Если (Source)
130   Объявляет — const int32 ElapsedMS = NetworkPredictionProxy.GetTotalSimTimeMS() - AuxState->Source.GetStartMS();
131   Вызывает Source->FinalizePose(ElapsedMS, AnimInstance)
```

<a id="sym-700045"></a>

## UMockRootMotionComponent::CreateRootMotionSource

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionComponent.cpp, строка 135 · function

```
UMockRootMotionSource * UMockRootMotionComponent::CreateRootMotionSource(TSubclassOf<UMockRootMotionSource> Source)
```

AST · строки 135–144

```
137 Если (UClass* ClassPtr = Source.Get())
139   Возвращает NewObject<UMockRootMotionSource>(this, ClassPtr)
142 Вызывает UE_LOGF(LogNetworkPrediction, Warning, "CreateRootMotionSource called with null class")
143 Возвращает nullptr
```

<a id="sym-700046"></a>

## UMockRootMotionComponent::Input_PlayRootMotionSourceByClass

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionComponent.cpp, строка 146 · function

```
void UMockRootMotionComponent::Input_PlayRootMotionSourceByClass(TSubclassOf<UMockRootMotionSource> Source)
```

AST · строки 146–156

```
148 Если (UMockRootMotionSource* CDO = Source.GetDefaultObject())
150   Вызывает Input_PlayRootMotionSource(CDO)
152 Иначе
154   Вызывает UE_LOGF(LogNetworkPrediction, Warning, "Input_PlayRootMotionSourceByClass called with null class")
```

<a id="sym-700047"></a>

## UMockRootMotionComponent::Input_PlayRootMotionSource

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionComponent.cpp, строка 158 · function

```
void UMockRootMotionComponent::Input_PlayRootMotionSource(UMockRootMotionSource * Source)
```

AST · строки 158–190

```
160 Если (!Source || !Source->IsValidRootMotionSource())
162   Вызывает UE_LOGF(LogNetworkPrediction, Warning, "Invalid Source (%ls) in call to Input_PlayRootMotionSource", *GetNameSafe(Source))
163   Завершает вызов без значения
166 Объявляет — UNetworkPredictionWorldManager* NetworkPredictionWorldManager = GetWorld()->GetSubsystem<UNetworkPredictionWorldManager>();
167 Вызывает npCheckSlow(NetworkPredictionWorldManager)
169 Объявляет — ANetworkPredictionReplicatedManager* Manager = NetworkPredictionWorldManager->ReplicatedManager;
170 Если (!npEnsureMsgf(Manager, TEXT("ANetworkPredictionReplicatedManager not available.")))
172   Завершает вызов без значения
175 Объявляет — const int32 ID = Manager->GetIDForObject(Source->GetClass());
176 Вызывает StoreRootMotionSource(ID, Source)
179 Объявляет — const int32& SimTimeMS = NetworkPredictionProxy.GetTotalSimTimeMS();
180 Вызывает PendingInputCmd.PlaySource.WriteSource(ID, SimTimeMS)
183 Если (Source->HasAnyFlags(RF_ClassDefaultObject) == false)
185   Вызывает PendingInputCmd.PlaySource.WriteParams([Source](FBitWriter& Writer) { Source->SerializePayloadParameters(Writer); })
```

<a id="sym-700048"></a>

## UMockRootMotionComponent::Input_PlayRootMotionSource::__anoncc04553d0102

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionComponent.cpp, строка 186 · function

```
UMockRootMotionComponent::Input_PlayRootMotionSource::__anoncc04553d0102(FBitWriter& Writer)
```

Лямбда AST · строки 186–188

```
185 Захват лямбды — [Source]
187 Вызывает Source->SerializePayloadParameters(Writer)
```

<a id="sym-700049"></a>

## UMockRootMotionComponent::PlayRootMotionSource

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionComponent.cpp, строка 192 · function

```
void UMockRootMotionComponent::PlayRootMotionSource(UMockRootMotionSource * Source)
```

AST · строки 192–230

```
194 Если (!Source || !Source->IsValidRootMotionSource())
196   Вызывает UE_LOGF(LogNetworkPrediction, Warning, "Invalid Source (%ls) in call to Input_PlayRootMotionSource", *GetNameSafe(Source))
197   Завершает вызов без значения
200 Объявляет — UNetworkPredictionWorldManager* NetworkPredictionWorldManager = GetWorld()->GetSubsystem<UNetworkPredictionWorldManager>();
201 Вызывает npCheckSlow(NetworkPredictionWorldManager)
203 Объявляет — ANetworkPredictionReplicatedManager* Manager = NetworkPredictionWorldManager->ReplicatedManager;
204 Если (!npEnsureMsgf(Manager, TEXT("ANetworkPredictionReplicatedManager not available.")))
206   Завершает вызов без значения
210 Объявляет — const int32 ID = Manager->GetIDForObject(Source->GetClass());
211 Вызывает StoreRootMotionSource(ID, Source)
213 Объявляет — const int32& SimTimeMS = NetworkPredictionProxy.GetTotalSimTimeMS();
216 Вызывает NetworkPredictionProxy.WriteAuxState<FMockRootMotionAuxState>([Source, ID, SimTimeMS](FMockRootMotionAuxState& Aux) { Aux.Source.WriteSource(ID, SimTimeMS); // If this is instanced, give it a chance to write parameters if (Source->HasAnyFlags(RF_ClassDefaultObject) == false) { Aux.Source.WriteParams([Source](FBitWriter& Writer) { Source->SerializePayloadParameters(Writer); }); } }, "UMockRootMotionComponent::PlayRootMotionSource")
```

<a id="sym-700050"></a>

## UMockRootMotionComponent::PlayRootMotionSource::__anoncc04553d0202

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionComponent.cpp, строка 217 · function

```
UMockRootMotionComponent::PlayRootMotionSource::__anoncc04553d0202(FMockRootMotionAuxState& Aux)
```

Лямбда AST · строки 217–229

```
216 Захват лямбды — [Source, ID, SimTimeMS]
218 Вызывает Aux.Source.WriteSource(ID, SimTimeMS)
221 Если (Source->HasAnyFlags(RF_ClassDefaultObject) == false)
223   Вызывает Aux.Source.WriteParams([Source](FBitWriter& Writer) { Source->SerializePayloadParameters(Writer); })
```

<a id="sym-700051"></a>

## UMockRootMotionComponent::PlayRootMotionSource::__anoncc04553d0202::__anoncc04553d0302

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionComponent.cpp, строка 224 · function

```
UMockRootMotionComponent::PlayRootMotionSource::__anoncc04553d0202::__anoncc04553d0302(FBitWriter& Writer)
```

Лямбда AST · строки 224–226

```
223 Захват лямбды — [Source]
225 Вызывает Source->SerializePayloadParameters(Writer)
```

<a id="sym-700052"></a>

## UMockRootMotionComponent::PlayRootMotionSourceByClass

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionComponent.cpp, строка 232 · function

```
void UMockRootMotionComponent::PlayRootMotionSourceByClass(TSubclassOf<UMockRootMotionSource> Source)
```

AST · строки 232–242

```
234 Если (UMockRootMotionSource* CDO = Source.GetDefaultObject())
236   Вызывает PlayRootMotionSource(CDO)
238 Иначе
240   Вызывает UE_LOGF(LogNetworkPrediction, Warning, "PlayRootMotionSourceByClass called with null class")
```

<a id="sym-700053"></a>

## UMockRootMotionComponent::ResolveRootMotionSource

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionComponent.cpp, строка 244 · function

```
UMockRootMotionSource * UMockRootMotionComponent::ResolveRootMotionSource(int32 ID,const TArrayView<const uint8> & Data)
```

AST · строки 244–293

```
246 Если (RootMotionSourceCache.ClassID == ID)
248   Возвращает RootMotionSourceCache.Instance
251 Объявляет — UNetworkPredictionWorldManager* NetworkPredictionWorldManager = GetWorld()->GetSubsystem<UNetworkPredictionWorldManager>();
252 Вызывает npCheckSlow(NetworkPredictionWorldManager)
254 Объявляет — ANetworkPredictionReplicatedManager* Manager = NetworkPredictionWorldManager->ReplicatedManager;
255 Если (!npEnsureMsgf(Manager, TEXT("ANetworkPredictionReplicatedManager not available.")))
257   Возвращает nullptr
260 Записывает в RootMotionSourceCache.ClassID значение ID
261 Записывает в RootMotionSourceCache.Instance значение nullptr
263 Объявляет — TSoftObjectPtr<UObject> SoftObjPtr = Manager->GetObjectForID(ID);
264 Объявляет — UObject* Obj = SoftObjPtr.Get();
265 Если (Obj == nullptr)
267   Возвращает nullptr
270 Объявляет — UClass* ClassObj = Cast<UClass>(Obj);
271 Если (ClassObj == nullptr || !ClassObj->IsChildOf(UMockRootMotionSource::StaticClass()))
273   Вызывает UE_LOGF(LogNetworkPrediction, Warning, "Resolved object %ls is not a subclass of URootMotionSource", *GetNameSafe(Obj))
274   Возвращает nullptr
277 Если (Data.Num() == 0)
281   Записывает в RootMotionSourceCache.Instance значение Cast<UMockRootMotionSource>(ClassObj->GetDefaultObject(false))
283 Иначе
285   Записывает в RootMotionSourceCache.Instance значение NewObject<UMockRootMotionSource>(this, ClassObj)
287   Объявляет — FBitReader BitReader(const_cast<uint8*>(Data.GetData()), (int64)Data.Num() << 3);
288   Вызывает RootMotionSourceCache.Instance->SerializePayloadParameters(BitReader)
291 Вызывает npCheckSlow(RootMotionSourceCache.Instance)
292 Возвращает RootMotionSourceCache.Instance
```

<a id="sym-700054"></a>

## UMockRootMotionComponent::StoreRootMotionSource

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionComponent.cpp, строка 295 · function

```
void UMockRootMotionComponent::StoreRootMotionSource(int32 ID,UMockRootMotionSource * Source)
```

AST · строки 295–299

```
297 Записывает в RootMotionSourceCache.ClassID значение ID
298 Записывает в RootMotionSourceCache.Instance значение Source
```

<a id="sym-700055"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionSimulation.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMockRootMotion,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-700056"></a>

## FMockRootMotionSimulation::SimulationTick

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionSimulation.cpp, строка 14 · function

```
void FMockRootMotionSimulation::SimulationTick(const FNetSimTimeStep & TimeStep,const TNetSimInput<MockRootMotionStateTypes> & Input,const TNetSimOutput<MockRootMotionStateTypes> & Output)
```

AST · строки 14–121

```
16 Вызывает npCheckSlow(UpdatedComponent)
17 Вызывает npCheckSlow(RootMotionComponent)
18 Вызывает npCheckSlow(SourceStore)
20 Объявляет — FMockRootMotionSyncState LocalSync = *Input.Sync;
21 Объявляет — const FMockRootMotionAuxState* LocalAuxPtr = Input.Aux;
24 Если (Input.Cmd->PlaySource.GetID() != LocalAuxPtr->Source.GetID() && Input.Cmd->PlaySource.GetStartMS() > LocalAuxPtr->EndTimeMS)
33   Объявляет — FMockRootMotionAuxState* OutAux = Output.Aux.Get();
34   Записывает в OutAux->Source значение Input.Cmd->PlaySource
35   Записывает в LocalAuxPtr значение OutAux
45 Записывает в *Output.Sync значение LocalSync
47 Если (LocalAuxPtr->Source.IsValid() == false)
50   Завершает вызов без значения
53 Объявляет — UMockRootMotionSource* Source = this->ResolveRootMotionSource(LocalAuxPtr->Source);
54 Если (!npEnsureMsgf(Source, TEXT("Could not resolve root motion source %d"), LocalAuxPtr->Source.GetID()))
57   Завершает вызов без значения
61 Объявляет — const int32 ElapsedMS = TimeStep.TotalSimulationTime - LocalAuxPtr->Source.GetStartMS();
62 Объявляет — FMockRootMotionReturnValue Result = Source->Step(FMockRootMotionStepParameters{LocalSync.Location, LocalSync.Rotation, ElapsedMS, TimeStep.StepMS});
65 Объявляет — FTransform DeltaWorldTransform;
67 Если (Result.TransformType == FMockRootMotionReturnValue::ETransformType::AnimationRelative)
71   Объявляет — const FTransform ActorToWorld = RootMotionComponent->GetOwner()->GetTransform();
73   Объявляет — const FTransform ComponentToActor = ActorToWorld.GetRelativeTransform(RootMotionComponent->GetComponentTransform());
74   Объявляет — const FTransform NewComponentToWorld = Result.DeltaTransform * RootMotionComponent->GetComponentTransform();
75   Объявляет — const FTransform NewActorTransform = ComponentToActor * NewComponentToWorld;
77   Объявляет — const FVector DeltaWorldTranslation = NewActorTransform.GetTranslation() - ActorToWorld.GetTranslation();
79   Объявляет — const FQuat NewWorldRotation = RootMotionComponent->GetComponentTransform().GetRotation() * Result.DeltaTransform.GetRotation();
80   Объявляет — const FQuat DeltaWorldRotation = NewWorldRotation * RootMotionComponent->GetComponentTransform().GetRotation().Inverse();
82   Записывает в DeltaWorldTransform значение FTransform(DeltaWorldRotation, DeltaWorldTranslation)
90 Иначе
92   Записывает в DeltaWorldTransform значение Result.DeltaTransform
96 Если (Result.State == FMockRootMotionReturnValue::ESourceState::Stop)
99   Объявляет — FMockRootMotionAuxState* OutAux = Output.Aux.Get();
100   Вызывает npCheckSlow(OutAux)
101   Вызывает OutAux->Source.Reset()
102   Записывает в OutAux->EndTimeMS значение TimeStep.TotalSimulationTime
111 Объявляет — FQuat NewRotation(DeltaWorldTransform.Rotator() + LocalSync.Rotation);
114 Объявляет — FHitResult HitResult;
115 Вызывает SafeMoveUpdatedComponent(DeltaWorldTransform.GetTranslation(), NewRotation, true, HitResult, ETeleportType::TeleportPhysics)
118 Объявляет — FTransform EndTransform = UpdatedComponent->GetComponentTransform();
119 Записывает в Output.Sync->Location значение EndTransform.GetTranslation()
120 Записывает в Output.Sync->Rotation значение EndTransform.GetRotation().Rotator()
```

<a id="sym-700057"></a>

## UMockRootMotionSourceClassMap::BeginDestroy

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionSourceObject.cpp, строка 12 · function

```
void UMockRootMotionSourceClassMap::BeginDestroy()
```

AST · строки 12–27

```
14 Вызывает Super::BeginDestroy()
16 Если (this == Singleton)
18   Вызывает this->RemoveFromRoot()
19   Записывает в Singleton значение nullptr
22 Если (AuthoritySpawnCallbackHandle.IsValid())
24   Вызывает ANetworkPredictionReplicatedManager::UnregisterOnAuthoritySpawn(AuthoritySpawnCallbackHandle)
25   Вызывает AuthoritySpawnCallbackHandle.Reset()
```

<a id="sym-700058"></a>

## UMockRootMotionSourceClassMap::InitSingleton

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionSourceObject.cpp, строка 29 · function

```
void UMockRootMotionSourceClassMap::InitSingleton()
```

AST · строки 29–40

```
31 Записывает в Singleton значение NewObject<UMockRootMotionSourceClassMap>(GetTransientPackage())
32 Вызывает Singleton->AddToRoot()
34 Записывает в Singleton->AuthoritySpawnCallbackHandle значение ANetworkPredictionReplicatedManager::OnAuthoritySpawn([](ANetworkPredictionReplicatedManager* Manager) { UMockRootMotionSourceClassMap::Get()->CopyToReplicatedManager(Manager); })
39 Вызывает BuildClassMap()
```

<a id="sym-700059"></a>

## UMockRootMotionSourceClassMap::InitSingleton::__anon6d4203320102

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionSourceObject.cpp, строка 35 · function

```
UMockRootMotionSourceClassMap::InitSingleton::__anon6d4203320102(ANetworkPredictionReplicatedManager* Manager)
```

Лямбда AST · строки 35–37

```
34 Захват лямбды — []
36 Вызывает UMockRootMotionSourceClassMap::Get()->CopyToReplicatedManager(Manager)
```

<a id="sym-700060"></a>

## UMockRootMotionSourceClassMap::BuildClassMap

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionSourceObject.cpp, строка 42 · function

```
void UMockRootMotionSourceClassMap::BuildClassMap()
```

AST · строки 42–46

```
44 Вызывает npCheck(Singleton)
45 Вызывает Singleton->BuildClassMap_Internal()
```

<a id="sym-700061"></a>

## UMockRootMotionSourceClassMap::BuildClassMap_Internal

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionSourceObject.cpp, строка 48 · function

```
void UMockRootMotionSourceClassMap::BuildClassMap_Internal()
```

AST · строки 48–126

```
54 Объявляет — TArray<UClass*> Classes;
55 Вызывает GetDerivedClasses(UMockRootMotionSource::StaticClass(), Classes, true)
59 Вызывает SourceList.Reset()
60 Вызывает LookupMap.Reset()
62 Перебор — for (UClass* FoundClass : Classes)
64   Объявляет — FString Str = FoundClass->GetName();
65   Если (Str.StartsWith("SKEL_") || Str.StartsWith("REINST_"))
67     Переходит к следующей итерации — continue;
70   Объявляет — TSubclassOf<UMockRootMotionSource> AsSubclass(FoundClass);
71   Если (npEnsureMsgfSlow(AsSubclass.Get(), TEXT("%s not valid subclass?"), *FoundClass->GetName()))
73     Вызывает SourceList.Add(AsSubclass.Get())
81 Объявляет — TArray<FAssetData> AssetDataList;
85 Объявляет — UObjectLibrary* Lib = UObjectLibrary::CreateLibrary(UMockRootMotionSource::StaticClass(), true, true);
87 Вызывает Lib->LoadBlueprintAssetDataFromPath(TEXT("/Game"))
88 Вызывает Lib->GetAssetDataList(AssetDataList)
91 Вызывает AssetDataList.Reset()
92 Вызывает Lib->LoadBlueprintAssetDataFromPath(TEXT("/NetworkPredictionExtras"))
93 Вызывает Lib->GetAssetDataList(AssetDataList)
95 Перебор — for (FAssetData& AssetData : AssetDataList)
97   Объявляет — FString ClassPathString = AssetData.GetObjectPathString() + TEXT("_c");
98   Объявляет — FSoftObjectPath SoftObjPath(ClassPathString);
99   Вызывает SourceList.Add(TSoftClassPtr<UMockRootMotionSource>(SoftObjPath))
106 Вызывает Algo::SortBy(SourceList, [](const TSoftClassPtr<UMockRootMotionSource>& Item){ return Item.ToString(); })
108 Цикл — for (auto It = SourceList.CreateIterator(); It; ++It)
110   Объявляет — TSoftClassPtr<UMockRootMotionSource>& Subclass = *It;
111   Объявляет — UClass* LoadedClass = Subclass.Get();
112   Если (LoadedClass)
114     Вызывает LookupMap.Add(LoadedClass, It.GetIndex())
121 Перебор — for (auto& MapIt : LookupMap)
123   Объявляет — const int32 idx = MapIt.Value;
124   Вызывает npEnsure(SourceList.IsValidIndex(idx) && SourceList[idx].Get() == MapIt.Key)
```

<a id="sym-700062"></a>

## UMockRootMotionSourceClassMap::BuildClassMap_Internal::__anon6d4203320202

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionSourceObject.cpp, строка 106 · function

```
UMockRootMotionSourceClassMap::BuildClassMap_Internal::__anon6d4203320202(const TSoftClassPtr<UMockRootMotionSource>& Item)
```

Лямбда AST · строки 106–106

```
106 Захват лямбды — []
106 Возвращает Item.ToString()
```

<a id="sym-700063"></a>

## UMockRootMotionSourceClassMap::CopyToReplicatedManager

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionSourceObject.cpp, строка 128 · function

```
void UMockRootMotionSourceClassMap::CopyToReplicatedManager(ANetworkPredictionReplicatedManager * Manager)
```

AST · строки 128–136

```
130 Вызывает npCheckSlow(Manager)
132 Перебор — for (TSoftClassPtr<UMockRootMotionSource>& Subclass : SourceList)
134   Вызывает Manager->AddObjectToSharedPackageMap(TSoftObjectPtr<UObject>(Subclass.ToSoftObjectPath()))
```

<a id="sym-700064"></a>

## UMockRootMotionSource_Montage::Step

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionSourceObject.cpp, строка 142 · function

```
FMockRootMotionReturnValue UMockRootMotionSource_Montage::Step(const FMockRootMotionStepParameters & Parameters)
```

AST · строки 142–166

```
144 Вызывает npCheckSlow(this->Montage)
146 Объявляет — const float MinPosition = 0.f;
147 Объявляет — const float MaxPosition = Montage->GetPlayLength();
149 Объявляет — const float DeltaPlayPosition = ((float)Parameters.DeltaMS / 1000.f) * PlayRate;
150 Объявляет — const float StartPlayPosition = FMath::Clamp(((float)Parameters.ElapsedMS / 1000.f) * PlayRate, MinPosition, MaxPosition);
151 Объявляет — const float EndPlayPosition = FMath::Clamp(StartPlayPosition + DeltaPlayPosition, MinPosition, MaxPosition);
153 Объявляет — FMockRootMotionReturnValue ReturnValue;
155 Если (EndPlayPosition >= MaxPosition)
157   Вызывает ReturnValue.Stop()
161 Записывает в ReturnValue.DeltaTransform значение Montage->ExtractRootMotionFromTrackRange(StartPlayPosition, EndPlayPosition, FAnimExtractContext())
162 Записывает в ReturnValue.TransformType значение FMockRootMotionReturnValue::ETransformType::AnimationRelative
165 Возвращает ReturnValue
```

<a id="sym-700065"></a>

## UMockRootMotionSource_Montage::FinalizePose

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionSourceObject.cpp, строка 168 · function

```
void UMockRootMotionSource_Montage::FinalizePose(int32 ElapsedMS,UAnimInstance * AnimInstance) const
```

AST · строки 168–180

```
170 Вызывает npCheckSlow(AnimInstance)
171 Вызывает npCheckSlow(this->Montage)
173 Если (!AnimInstance->Montage_IsPlaying(Montage))
175   Вызывает AnimInstance->Montage_Play(Montage)
178 Объявляет — const float PlayPosition = ((float)ElapsedMS / 1000.f) * PlayRate;
179 Вызывает AnimInstance->Montage_SetPosition(Montage, PlayPosition)
```

<a id="sym-700066"></a>

## UMockRootMotionSource_Curve::Step

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionSourceObject.cpp, строка 184 · function

```
FMockRootMotionReturnValue UMockRootMotionSource_Curve::Step(const FMockRootMotionStepParameters & Parameters)
```

AST · строки 184–211

```
186 Вызывает npCheckSlow(this->Curve)
188 Объявляет — FMockRootMotionReturnValue ReturnValue;
190 Объявляет — float MinPosition = 0.f;
191 Объявляет — float MaxPosition = 0.f;
192 Вызывает Curve->GetTimeRange(MinPosition, MaxPosition)
194 Объявляет — const float DeltaPlayPosition = ((float)Parameters.DeltaMS / 1000.f) * PlayRate;
195 Объявляет — const float StartPlayPosition = ((float)Parameters.ElapsedMS / 1000.f) * PlayRate;
196 Объявляет — const float EndPlayPosition = FMath::Clamp(StartPlayPosition + DeltaPlayPosition, MinPosition, MaxPosition);
198 Если (EndPlayPosition >= MaxPosition)
200   Вызывает ReturnValue.Stop()
203 Объявляет — const FVector Start = Curve->GetVectorValue(StartPlayPosition);
204 Объявляет — const FVector End = Curve->GetVectorValue(EndPlayPosition);
206 Объявляет — const FVector DeltaTranslation = (End - Start) * this->TranslationScale;
208 Вызывает ReturnValue.DeltaTransform.SetTranslation(DeltaTranslation)
210 Возвращает ReturnValue
```

<a id="sym-700067"></a>

## UMockRootMotionSource_MoveToLocation::Step

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/MockRootMotionSourceObject.cpp, строка 215 · function

```
FMockRootMotionReturnValue UMockRootMotionSource_MoveToLocation::Step(const FMockRootMotionStepParameters & Parameters)
```

AST · строки 215–237

```
217 Вызывает npEnsureMsgf(this->bDestinationSet, TEXT("UMockRootMotionSource_MoveToLocation::Step called without bDestinationSet"))
219 Объявляет — FMockRootMotionReturnValue ReturnValue;
221 Объявляет — const FVector DeltaToDestination = this->Destination - Parameters.Location;
222 Объявляет — const float DistRemainingSq = DeltaToDestination.SizeSquared();
224 Объявляет — const float StepDistance = this->Velocity * ((float)Parameters.DeltaMS / 1000.f);
226 Если (DistRemainingSq <= StepDistance * StepDistance)
228   Вызывает ReturnValue.DeltaTransform.SetTranslation(DeltaToDestination)
229   Вызывает ReturnValue.Stop()
231 Иначе
233   Вызывает ReturnValue.DeltaTransform.SetTranslation(DeltaToDestination.GetUnsafeNormal() * StepDistance)
236 Возвращает ReturnValue
```

<a id="sym-700068"></a>

## ANetworkPredictionExtrasCharacter::ANetworkPredictionExtrasCharacter

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 34 · function

```
ANetworkPredictionExtrasCharacter::ANetworkPredictionExtrasCharacter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 34–40

```
36 Записывает в CharacterMotionComponent значение CreateDefaultSubobject<UCharacterMotionComponent>(Name_CharacterMotionComponent)
37 Вызывает ensure(CharacterMotionComponent)
39 Вызывает SetReplicateMovement(false)
```

<a id="sym-700069"></a>

## ANetworkPredictionExtrasCharacter::BeginPlay

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 42 · function

```
void ANetworkPredictionExtrasCharacter::BeginPlay()
```

AST · строки 42–63

```
44 Вызывает Super::BeginPlay()
46 Если (UWorld* World = GetWorld())
48   Если (ensure(CharacterMotionComponent))
50     Вызывает CharacterMotionComponent->ProduceInputDelegate.BindUObject(this, &ANetworkPredictionExtrasCharacter::ProduceInput)
54   Если (CharacterCVars::BindAutomatically > 0)
56     Если (ULocalPlayer* LocalPlayer = World->GetFirstLocalPlayerFromController())
58       Вызывает LocalPlayer->Exec(World, TEXT("setbind Nine nms.Debug.LocallyControlledPawn"), *GLog)
59       Вызывает LocalPlayer->Exec(World, TEXT("setbind Zero nms.Debug.ToggleContinous"), *GLog)
```

<a id="sym-700070"></a>

## ANetworkPredictionExtrasCharacter::GetNetConnection

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 65 · function

```
UNetConnection * ANetworkPredictionExtrasCharacter::GetNetConnection() const
```

AST · строки 65–93

```
67 Объявляет — UNetConnection* SuperNetConnection = Super::GetNetConnection();
68 Если (SuperNetConnection)
70   Возвращает SuperNetConnection
73 Если (bFakeAutonomousProxy)
75   Если (GetLocalRole() == ROLE_Authority)
77     Цикл — for (FConstPlayerControllerIterator Iterator = GetWorld()->GetPlayerControllerIterator(); Iterator; ++Iterator)
79       Объявляет — APlayerController* PC = Iterator->Get();
80       Если (PC->GetNetConnection() && PC->GetPawn())
82         Возвращает PC->GetNetConnection()
86   Если (GetLocalRole() == ROLE_AutonomousProxy && GetWorld()->GetFirstPlayerController() && GetWorld()->GetFirstPlayerController()->GetPawn())
88     Возвращает GetWorld()->GetFirstPlayerController()->GetNetConnection()
92 Возвращает nullptr
```

<a id="sym-700071"></a>

## ANetworkPredictionExtrasCharacter::SetupPlayerInputComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 95 · function

```
void ANetworkPredictionExtrasCharacter::SetupPlayerInputComponent(UInputComponent * PlayerInputComponent)
```

AST · строки 95–141

```
102 Если (APlayerController* PC = Cast<APlayerController>(GetController()))
104   Если (PC->PlayerInput)
107     Вызывает PC->PlayerInput->AddAxisMapping(FInputAxisKeyMapping(TEXT("MoveRight"), EKeys::Gamepad_LeftX))
108     Вызывает PC->PlayerInput->AddAxisMapping(FInputAxisKeyMapping(TEXT("MoveForward"), EKeys::Gamepad_LeftY))
109     Вызывает PC->PlayerInput->AddAxisMapping(FInputAxisKeyMapping(TEXT("LookYaw"), EKeys::Gamepad_RightX))
110     Вызывает PC->PlayerInput->AddAxisMapping(FInputAxisKeyMapping(TEXT("LookPitch"), EKeys::Gamepad_RightY))
111     Вызывает PC->PlayerInput->AddAxisMapping(FInputAxisKeyMapping(TEXT("LeftTriggerAxis"), EKeys::Gamepad_LeftTriggerAxis))
112     Вызывает PC->PlayerInput->AddAxisMapping(FInputAxisKeyMapping(TEXT("RightTriggerAxis"), EKeys::Gamepad_RightTriggerAxis))
113     Вызывает PC->PlayerInput->AddActionMapping(FInputActionKeyMapping(TEXT("LeftShoulder"), EKeys::Gamepad_LeftShoulder))
114     Вызывает PC->PlayerInput->AddActionMapping(FInputActionKeyMapping(TEXT("RightShoulder"), EKeys::Gamepad_RightShoulder))
117     Вызывает PC->PlayerInput->AddAxisMapping(FInputAxisKeyMapping(TEXT("MoveRight"), EKeys::D, 1.f))
118     Вызывает PC->PlayerInput->AddAxisMapping(FInputAxisKeyMapping(TEXT("MoveRight"), EKeys::A, -1.f))
119     Вызывает PC->PlayerInput->AddAxisMapping(FInputAxisKeyMapping(TEXT("MoveForward"), EKeys::W, 1.f))
120     Вызывает PC->PlayerInput->AddAxisMapping(FInputAxisKeyMapping(TEXT("MoveForward"), EKeys::S, -1.f))
121     Вызывает PC->PlayerInput->AddAxisMapping(FInputAxisKeyMapping(TEXT("LeftTriggerAxis"), EKeys::C, 1.f))
122     Вызывает PC->PlayerInput->AddAxisMapping(FInputAxisKeyMapping(TEXT("RightTriggerAxis"), EKeys::LeftControl, 1.f))
125     Вызывает PC->PlayerInput->AddAxisMapping(FInputAxisKeyMapping(TEXT("LookYaw"), EKeys::MouseX))
126     Вызывает PC->PlayerInput->AddAxisMapping(FInputAxisKeyMapping(TEXT("LookPitch"), EKeys::MouseY))
130 Вызывает PlayerInputComponent->BindAxis(TEXT("MoveForward"), this, &ThisClass::InputAxis_MoveForward)
131 Вызывает PlayerInputComponent->BindAxis(TEXT("MoveRight"), this, &ThisClass::InputAxis_MoveRight)
132 Вызывает PlayerInputComponent->BindAxis(TEXT("LookYaw"), this, &ThisClass::InputAxis_LookYaw)
133 Вызывает PlayerInputComponent->BindAxis(TEXT("LookPitch"), this, &ThisClass::InputAxis_LookPitch)
134 Вызывает PlayerInputComponent->BindAxis(TEXT("RightTriggerAxis"), this, &ThisClass::InputAxis_MoveUp)
135 Вызывает PlayerInputComponent->BindAxis(TEXT("LeftTriggerAxis"), this, &ThisClass::InputAxis_MoveDown)
137 Вызывает PlayerInputComponent->BindAction(TEXT("LeftShoulder"), IE_Pressed, this, &ThisClass::Action_LeftShoulder_Pressed)
138 Вызывает PlayerInputComponent->BindAction(TEXT("LeftShoulder"), IE_Released, this, &ThisClass::Action_LeftShoulder_Released)
139 Вызывает PlayerInputComponent->BindAction(TEXT("RightShoulder"), IE_Pressed, this, &ThisClass::Action_RightShoulder_Pressed)
140 Вызывает PlayerInputComponent->BindAction(TEXT("RightShoulder"), IE_Released, this, &ThisClass::Action_RightShoulder_Released)
```

<a id="sym-700072"></a>

## ANetworkPredictionExtrasCharacter::InputAxis_MoveForward

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 143 · function

```
void ANetworkPredictionExtrasCharacter::InputAxis_MoveForward(float Value)
```

AST · строки 143–146

```
145 Записывает в CachedMoveInput.X значение FMath::Clamp(Value, -1.0f, 1.0f)
```

<a id="sym-700073"></a>

## ANetworkPredictionExtrasCharacter::InputAxis_MoveRight

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 148 · function

```
void ANetworkPredictionExtrasCharacter::InputAxis_MoveRight(float Value)
```

AST · строки 148–151

```
150 Записывает в CachedMoveInput.Y значение FMath::Clamp(Value, -1.0f, 1.0f)
```

<a id="sym-700074"></a>

## ANetworkPredictionExtrasCharacter::InputAxis_LookYaw

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 153 · function

```
void ANetworkPredictionExtrasCharacter::InputAxis_LookYaw(float Value)
```

AST · строки 153–156

```
155 Записывает в CachedLookInput.X значение FMath::Clamp(Value, -1.0f, 1.0f)
```

<a id="sym-700075"></a>

## ANetworkPredictionExtrasCharacter::InputAxis_LookPitch

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 158 · function

```
void ANetworkPredictionExtrasCharacter::InputAxis_LookPitch(float Value)
```

AST · строки 158–161

```
160 Записывает в CachedLookInput.Y значение FMath::Clamp(Value, -1.0f, 1.0f)
```

<a id="sym-700076"></a>

## ANetworkPredictionExtrasCharacter::InputAxis_MoveUp

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 163 · function

```
void ANetworkPredictionExtrasCharacter::InputAxis_MoveUp(float Value)
```

AST · строки 163–166

```
165 Записывает в CachedMoveInput.Z значение FMath::Clamp(CachedMoveInput.Z + Value, -1.0f, 1.0f)
```

<a id="sym-700077"></a>

## ANetworkPredictionExtrasCharacter::InputAxis_MoveDown

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 168 · function

```
void ANetworkPredictionExtrasCharacter::InputAxis_MoveDown(float Value)
```

AST · строки 168–171

```
170 Записывает в CachedMoveInput.Z значение FMath::Clamp(CachedMoveInput.Z - Value, -1.0f, 1.0f)
```

<a id="sym-700078"></a>

## ANetworkPredictionExtrasCharacter::Tick

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 173 · function

```
void ANetworkPredictionExtrasCharacter::Tick(float DeltaSeconds)
```

AST · строки 173–187

```
175 Вызывает Super::Tick(DeltaSeconds)
178 Если (bFakeAutonomousProxy && GetLocalRole() == ROLE_Authority)
180   Если (GetRemoteRole() != ROLE_AutonomousProxy)
182     Вызывает SetAutonomousProxy(true)
```

<a id="sym-700079"></a>

## ANetworkPredictionExtrasCharacter::PrintDebug

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 189 · function

```
void ANetworkPredictionExtrasCharacter::PrintDebug()
```

AST · строки 189–208

```
191 Вызывает UE_LOGF(LogNetworkPrediction, Warning, "======== ANetworkPredictionExtrasCharacter::PrintDebug ========")
193 Объявляет — FSlowHeartBeatScope SuspendHeartBeat;
194 Объявляет — FDisableHitchDetectorScope SuspendGameThreadHitch;
196 Вызывает PrintScriptCallstack()
198 Объявляет — const SIZE_T StackTraceSize = 65535;
199 Объявляет — ANSICHAR* StackTrace = (ANSICHAR*)FMemory::SystemMalloc(StackTraceSize);
200 Если (StackTrace != nullptr)
202   Записывает в StackTrace[0] значение 0
204   Вызывает FPlatformStackWalk::StackWalkAndDump(StackTrace, StackTraceSize, 1)
205   Вызывает UE_LOGF(LogNetworkPrediction, Log, "Call Stack:\n%ls", ANSI_TO_TCHAR(StackTrace))
206   Вызывает FMemory::SystemFree(StackTrace)
```

<a id="sym-700080"></a>

## ANetworkPredictionExtrasCharacter::GetMaxMoveSpeed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 210 · function

```
float ANetworkPredictionExtrasCharacter::GetMaxMoveSpeed() const
```

Возвращает результат CharacterMotionComponent->GetMaxMoveSpeed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает CharacterMotionComponent->GetMaxMoveSpeed()
```

<a id="sym-700081"></a>

## ANetworkPredictionExtrasCharacter::SetMaxMoveSpeed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 215 · function

```
void ANetworkPredictionExtrasCharacter::SetMaxMoveSpeed(float NewMaxMoveSpeed)
```

Передаёт управление CharacterMotionComponent->SetMaxMoveSpeed с аргументами NewMaxMoveSpeed. Сам вызов записан как отдельная инструкция.

AST · строки 215–218

```
217 Вызывает CharacterMotionComponent->SetMaxMoveSpeed(NewMaxMoveSpeed)
```

<a id="sym-700082"></a>

## ANetworkPredictionExtrasCharacter::AddMaxMoveSpeed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 220 · function

```
void ANetworkPredictionExtrasCharacter::AddMaxMoveSpeed(float AdditiveMaxMoveSpeed)
```

Передаёт управление CharacterMotionComponent->AddMaxMoveSpeed с аргументами AdditiveMaxMoveSpeed. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает CharacterMotionComponent->AddMaxMoveSpeed(AdditiveMaxMoveSpeed)
```

<a id="sym-700083"></a>

## ANetworkPredictionExtrasCharacter::ProduceInput

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 225 · function

```
void ANetworkPredictionExtrasCharacter::ProduceInput(const int32 DeltaMS,FCharacterMotionInputCmd & Cmd)
```

AST · строки 225–419

```
239 Если (InputPreset == ENetworkPredictionExtrasCharacterInputPreset::Forward)
241   Записывает в Cmd.MovementInput значение FVector(1.f, 0.f, 0.f)
242   Записывает в Cmd.RotationInput значение FRotator::ZeroRotator
243   Завершает вызов без значения
247 Если (GetController() == nullptr)
249   Если (GetLocalRole() == ENetRole::ROLE_Authority && GetRemoteRole() == ENetRole::ROLE_SimulatedProxy)
252     Записывает в Cmd значение FCharacterMotionInputCmd()
255   Записывает в CachedMoveInput значение FVector::ZeroVector
256   Записывает в CachedLookInput значение FVector2D::ZeroVector
259   Завершает вызов без значения
262 Если (USpringArmComponent* SpringComp = FindComponentByClass<USpringArmComponent>())
265   Записывает в SpringComp->bUsePawnControlRotation значение true
269 Объявляет — static float LookRateYaw = 150.f;
270 Объявляет — static float LookRatePitch = 150.f;
272 Объявляет — static float ControllerLookRateYaw = 5.0f;
273 Объявляет — static float ControllerLookRatePitch = 5.0;
276 Записывает в Cmd.MovementInput значение FVector::ZeroVector
277 Записывает в Cmd.RotationInput значение FRotator::ZeroRotator
279 Объявляет — const float DeltaTimeSeconds = (float)DeltaMS / 1000.f;
280 Объявляет — const FVector2D LookInput = CachedLookInput;
281 Объявляет — const FVector MoveInput = CachedMoveInput;
283 Выбор ветви — switch (CharacterCVars::CameraStyle)
285   Ветка 0
288     Если (USpringArmComponent* SpringComp = FindComponentByClass<USpringArmComponent>())
291       Записывает в SpringComp->bUsePawnControlRotation значение false
294     Записывает в Cmd.RotationInput.Yaw значение LookInput.X * LookRateYaw
295     Записывает в Cmd.RotationInput.Pitch значение -LookInput.Y * LookRatePitch
296     Записывает в Cmd.RotationInput.Roll значение 0
298     Записывает в Cmd.MovementInput значение MoveInput
299     Выходит из ближайшего цикла или switch — break;
301   Ветка 1
304     Объявляет — APlayerController* PC = Cast<APlayerController>(GetController());
305     Если (ensure(PC))
308       Вызывает PC->AddYawInput(LookInput.X * ControllerLookRateYaw )
309       Вызывает PC->AddPitchInput(-LookInput.Y * ControllerLookRatePitch )
311       Объявляет — const float RotationMagMin = (1e-3f);
313       Объявляет — float RotationInputYaw = 0.f;
314       Если (MoveInput.Size() >= RotationMagMin)
316         Объявляет — FVector DesiredMovementDir = PC->GetControlRotation().RotateVector(MoveInput);
320         Объявляет — FVector DesiredMoveDir2D = FVector(DesiredMovementDir.X, DesiredMovementDir.Y, 0.f);
321         Вызывает DesiredMoveDir2D.Normalize()
323         Объявляет — const float DesiredYaw = DesiredMoveDir2D.Rotation().Yaw;
324         Объявляет — const float DeltaYaw = DesiredYaw - GetActorRotation().Yaw;
325         Записывает в Cmd.RotationInput.Yaw значение DeltaYaw / DeltaTimeSeconds
329       Записывает в Cmd.MovementInput значение FVector(FMath::Clamp<float>(MoveInput.Size2D(), -1.f, 1.f ), 0.0f, MoveInput.Z)
331     Выходит из ближайшего цикла или switch — break;
333   Ветка 2
336     Объявляет — APlayerController* PC = Cast<APlayerController>(GetController());
337     Если (ensure(PC))
340       Вызывает PC->AddYawInput(LookInput.X * ControllerLookRateYaw )
341       Вызывает PC->AddPitchInput(-LookInput.Y * ControllerLookRatePitch )
344       Объявляет — const float RotationMagMin = (1e-3f);
345       Объявляет — const float MoveInputMag = MoveInput.Size();
347       Объявляет — float RotationInputYaw = 0.f;
348       Объявляет — float RotationInputPitch = 0.f;
349       Объявляет — float RotationInputRoll = 0.f;
351       Если (MoveInputMag >= RotationMagMin)
353         Объявляет — FVector DesiredMovementDir = PC->GetControlRotation().RotateVector(MoveInput);
355         Объявляет — const float DesiredYaw = DesiredMovementDir.Rotation().Yaw;
356         Объявляет — const float DeltaYaw = DesiredYaw - GetActorRotation().Yaw;
358         Объявляет — const float DesiredPitch = DesiredMovementDir.Rotation().Pitch;
359         Объявляет — const float DeltaPitch = DesiredPitch - GetActorRotation().Pitch;
361         Объявляет — const float DesiredRoll = DesiredMovementDir.Rotation().Roll;
362         Объявляет — const float DeltaRoll = DesiredRoll - GetActorRotation().Roll;
365         Записывает в RotationInputYaw значение DeltaYaw / DeltaTimeSeconds
366         Записывает в RotationInputPitch значение DeltaPitch / DeltaTimeSeconds
367         Записывает в RotationInputRoll значение DeltaRoll / DeltaTimeSeconds
371       Записывает в Cmd.RotationInput.Yaw значение RotationInputYaw
372       Записывает в Cmd.RotationInput.Pitch значение RotationInputPitch
373       Записывает в Cmd.RotationInput.Roll значение RotationInputRoll
375       Записывает в Cmd.MovementInput значение FVector(FMath::Clamp<float>( MoveInputMag, -1.f, 1.f ), 0.0f, 0.0f)
377     Выходит из ближайшего цикла или switch — break;
379   Ветка 3
382     Объявляет — APlayerController* PC = Cast<APlayerController>(GetController());
383     Если (ensure(PC))
386       Вызывает PC->AddYawInput(LookInput.X * ControllerLookRateYaw )
389       Объявляет — const float RotationMagMin = (1e-3f);
390       Объявляет — const float MoveInputMag = MoveInput.Size2D();
392       Объявляет — float RotationInputYaw = 0.f;
393       Если (MoveInputMag >= RotationMagMin)
395         Объявляет — FVector DesiredMovementDir = PC->GetControlRotation().RotateVector(MoveInput);
397         Объявляет — const bool bIsUpsideDown = FVector::DotProduct(FVector(0.f, 0.f, 1.f), GetActorQuat().GetUpVector() ) < 0.f;
398         Если (bIsUpsideDown)
400           Обновляет DesiredMovementDir операцией *= с -1.f
403         Объявляет — const float DesiredYaw = DesiredMovementDir.Rotation().Yaw;
404         Объявляет — const float DeltaYaw = DesiredYaw - GetActorRotation().Yaw;
407         Записывает в RotationInputYaw значение DeltaYaw / DeltaTimeSeconds
410       Записывает в Cmd.RotationInput.Yaw значение RotationInputYaw
411       Записывает в Cmd.RotationInput.Pitch значение LookInput.Y * LookRatePitch
412       Записывает в Cmd.RotationInput.Roll значение 0
414       Записывает в Cmd.MovementInput значение FVector(FMath::Clamp<float>( MoveInputMag, -1.f, 1.f ), 0.0f, MoveInput.Z)
416     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-700084"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::ANetworkPredictionExtrasCharacter_MockAbility

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 423 · function

```
ANetworkPredictionExtrasCharacter_MockAbility::ANetworkPredictionExtrasCharacter_MockAbility(const FObjectInitializer & ObjectInitializer)
```

AST · строки 423–427

```
424 Инициализирует — : Super(ObjectInitializer.SetDefaultSubobjectClass<UMockCharacterAbilityComponent>(Name_CharacterMotionComponent))
425 Пустое тело функции.
```

<a id="sym-700085"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::GetMockCharacterAbilityComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 429 · function

```
UMockCharacterAbilityComponent * ANetworkPredictionExtrasCharacter_MockAbility::GetMockCharacterAbilityComponent()
```

AST · строки 429–432

```
431 Возвращает Cast<UMockCharacterAbilityComponent>(CharacterMotionComponent)
```

<a id="sym-700086"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::GetMockCharacterAbilityComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 434 · function

```
const UMockCharacterAbilityComponent * ANetworkPredictionExtrasCharacter_MockAbility::GetMockCharacterAbilityComponent() const
```

AST · строки 434–437

```
436 Возвращает Cast<UMockCharacterAbilityComponent>(CharacterMotionComponent)
```

<a id="sym-700087"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::ProduceInput

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 439 · function

```
void ANetworkPredictionExtrasCharacter_MockAbility::ProduceInput(const int32 SimTimeMS,FMockCharacterAbilityInputCmd & Cmd)
```

AST · строки 439–473

```
441 Вызывает Super::ProduceInput(SimTimeMS, Cmd)
443 Записывает в Cmd.bSprintPressed значение false
444 Записывает в Cmd.bDashPressed значение false
445 Записывает в Cmd.bBlinkPressed значение false
446 Записывает в Cmd.bJumpPressed значение false
447 Записывает в Cmd.bPrimaryPressed значение false
448 Записывает в Cmd.bSecondaryPressed значение false
450 Выбор ветви — switch(AbilityInputPreset)
452   Ветка ENetworkPredictionExtrasMockCharacterAbilityInputPreset::None
453     Записывает в Cmd.bSprintPressed значение bSprintPressed
454     Записывает в Cmd.bDashPressed значение bDashPressed
455     Записывает в Cmd.bBlinkPressed значение bBlinkPressed
456     Записывает в Cmd.bJumpPressed значение bJumpPressed
457     Записывает в Cmd.bPrimaryPressed значение bPrimaryPressed
458     Записывает в Cmd.bSecondaryPressed значение bSecondaryPressed
459     Выходит из ближайшего цикла или switch — break;
460   Ветка ENetworkPredictionExtrasMockCharacterAbilityInputPreset::Sprint
461     Записывает в Cmd.bSprintPressed значение true
462     Выходит из ближайшего цикла или switch — break;
463   Ветка ENetworkPredictionExtrasMockCharacterAbilityInputPreset::Dash
464     Записывает в Cmd.bDashPressed значение true
465     Выходит из ближайшего цикла или switch — break;
466   Ветка ENetworkPredictionExtrasMockCharacterAbilityInputPreset::Blink
467     Записывает в Cmd.bBlinkPressed значение true
468     Выходит из ближайшего цикла или switch — break;
469   Ветка ENetworkPredictionExtrasMockCharacterAbilityInputPreset::Jump
470     Записывает в Cmd.bJumpPressed значение true
471     Выходит из ближайшего цикла или switch — break;
472 Операция — ;
```

<a id="sym-700088"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::BeginPlay

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 475 · function

```
void ANetworkPredictionExtrasCharacter_MockAbility::BeginPlay()
```

AST · строки 475–486

```
477 Вызывает Super::BeginPlay()
479 Если (UWorld* World = GetWorld())
481   Если (UMockCharacterAbilityComponent* CharacterAbilityComponent = GetMockCharacterAbilityComponent())
483     Вызывает CharacterAbilityComponent->ProduceInputDelegate.BindUObject(this, &ANetworkPredictionExtrasCharacter_MockAbility::ProduceInput)
```

<a id="sym-700089"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::GetStamina

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 488 · function

```
float ANetworkPredictionExtrasCharacter_MockAbility::GetStamina() const
```

AST · строки 488–495

```
490 Если (const UMockCharacterAbilityComponent* CharacterAbilityComponent = GetMockCharacterAbilityComponent())
492   Возвращает CharacterAbilityComponent->GetStamina()
494 Возвращает 0.f
```

<a id="sym-700090"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::GetMaxStamina

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 497 · function

```
float ANetworkPredictionExtrasCharacter_MockAbility::GetMaxStamina() const
```

AST · строки 497–504

```
499 Если (const UMockCharacterAbilityComponent* CharacterAbilityComponent = GetMockCharacterAbilityComponent())
501   Возвращает CharacterAbilityComponent->GetMaxStamina()
503 Возвращает 0.f
```

<a id="sym-700091"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::SetupPlayerInputComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 506 · function

```
void ANetworkPredictionExtrasCharacter_MockAbility::SetupPlayerInputComponent(UInputComponent * PlayerInputComponent)
```

AST · строки 506–549

```
508 Вызывает Super::SetupPlayerInputComponent(PlayerInputComponent)
510 Если (APlayerController* PC = Cast<APlayerController>(GetController()))
512   Если (PC->PlayerInput)
515     Вызывает PC->PlayerInput->AddActionMapping(FInputActionKeyMapping(TEXT("Sprint"), EKeys::Gamepad_LeftThumbstick))
516     Вызывает PC->PlayerInput->AddActionMapping(FInputActionKeyMapping(TEXT("Dash"), EKeys::Gamepad_FaceButton_Left))
517     Вызывает PC->PlayerInput->AddActionMapping(FInputActionKeyMapping(TEXT("Blink"), EKeys::Gamepad_FaceButton_Top))
518     Вызывает PC->PlayerInput->AddActionMapping(FInputActionKeyMapping(TEXT("Jump"), EKeys::Gamepad_FaceButton_Bottom))
519     Вызывает PC->PlayerInput->AddActionMapping(FInputActionKeyMapping(TEXT("Primary"), EKeys::Gamepad_RightShoulder))
520     Вызывает PC->PlayerInput->AddActionMapping(FInputActionKeyMapping(TEXT("Secondary"), EKeys::Gamepad_LeftShoulder))
523     Вызывает PC->PlayerInput->AddActionMapping(FInputActionKeyMapping(TEXT("Sprint"), EKeys::LeftShift))
524     Вызывает PC->PlayerInput->AddActionMapping(FInputActionKeyMapping(TEXT("Dash"), EKeys::Q))
525     Вызывает PC->PlayerInput->AddActionMapping(FInputActionKeyMapping(TEXT("Blink"), EKeys::E))
526     Вызывает PC->PlayerInput->AddActionMapping(FInputActionKeyMapping(TEXT("Jump"), EKeys::SpaceBar))
527     Вызывает PC->PlayerInput->AddActionMapping(FInputActionKeyMapping(TEXT("Primary"), EKeys::LeftMouseButton))
528     Вызывает PC->PlayerInput->AddActionMapping(FInputActionKeyMapping(TEXT("Secondary"), EKeys::RightMouseButton))
532 Вызывает PlayerInputComponent->BindAction(TEXT("Sprint"), IE_Pressed, this, &ThisClass::Action_Sprint_Pressed)
533 Вызывает PlayerInputComponent->BindAction(TEXT("Sprint"), IE_Released, this, &ThisClass::Action_Sprint_Released)
535 Вызывает PlayerInputComponent->BindAction(TEXT("Dash"), IE_Pressed, this, &ThisClass::Action_Dash_Pressed)
536 Вызывает PlayerInputComponent->BindAction(TEXT("Dash"), IE_Released, this, &ThisClass::Action_Dash_Released)
538 Вызывает PlayerInputComponent->BindAction(TEXT("Blink"), IE_Pressed, this, &ThisClass::Action_Blink_Pressed)
539 Вызывает PlayerInputComponent->BindAction(TEXT("Blink"), IE_Released, this, &ThisClass::Action_Blink_Released)
541 Вызывает PlayerInputComponent->BindAction(TEXT("Jump"), IE_Pressed, this, &ThisClass::Action_Jump_Pressed)
542 Вызывает PlayerInputComponent->BindAction(TEXT("Jump"), IE_Released, this, &ThisClass::Action_Jump_Released)
544 Вызывает PlayerInputComponent->BindAction(TEXT("Primary"), IE_Pressed, this, &ThisClass::Action_Primary_Pressed)
545 Вызывает PlayerInputComponent->BindAction(TEXT("Primary"), IE_Released, this, &ThisClass::Action_Primary_Released)
547 Вызывает PlayerInputComponent->BindAction(TEXT("Secondary"), IE_Pressed, this, &ThisClass::Action_Secondary_Pressed)
548 Вызывает PlayerInputComponent->BindAction(TEXT("Secondary"), IE_Released, this, &ThisClass::Action_Secondary_Released)
```

<a id="sym-700092"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::Action_Sprint_Pressed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 551 · function

```
void ANetworkPredictionExtrasCharacter_MockAbility::Action_Sprint_Pressed()
```

Выполняет присваивание bSprintPressed из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 551–554

```
553 Записывает в bSprintPressed значение true
```

<a id="sym-700093"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::Action_Sprint_Released

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 556 · function

```
void ANetworkPredictionExtrasCharacter_MockAbility::Action_Sprint_Released()
```

Выполняет присваивание bSprintPressed из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 556–559

```
558 Записывает в bSprintPressed значение false
```

<a id="sym-700094"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::Action_Dash_Pressed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 561 · function

```
void ANetworkPredictionExtrasCharacter_MockAbility::Action_Dash_Pressed()
```

Выполняет присваивание bDashPressed из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 561–564

```
563 Записывает в bDashPressed значение true
```

<a id="sym-700095"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::Action_Dash_Released

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 566 · function

```
void ANetworkPredictionExtrasCharacter_MockAbility::Action_Dash_Released()
```

Выполняет присваивание bDashPressed из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 566–569

```
568 Записывает в bDashPressed значение false
```

<a id="sym-700096"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::Action_Blink_Pressed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 571 · function

```
void ANetworkPredictionExtrasCharacter_MockAbility::Action_Blink_Pressed()
```

Выполняет присваивание bBlinkPressed из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 571–574

```
573 Записывает в bBlinkPressed значение true
```

<a id="sym-700097"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::Action_Blink_Released

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 576 · function

```
void ANetworkPredictionExtrasCharacter_MockAbility::Action_Blink_Released()
```

Выполняет присваивание bBlinkPressed из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 576–579

```
578 Записывает в bBlinkPressed значение false
```

<a id="sym-700098"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::Action_Jump_Pressed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 581 · function

```
void ANetworkPredictionExtrasCharacter_MockAbility::Action_Jump_Pressed()
```

Выполняет присваивание bJumpPressed из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 581–584

```
583 Записывает в bJumpPressed значение true
```

<a id="sym-700099"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::Action_Jump_Released

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 586 · function

```
void ANetworkPredictionExtrasCharacter_MockAbility::Action_Jump_Released()
```

Выполняет присваивание bJumpPressed из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 586–589

```
588 Записывает в bJumpPressed значение false
```

<a id="sym-700100"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::Action_Primary_Pressed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 591 · function

```
void ANetworkPredictionExtrasCharacter_MockAbility::Action_Primary_Pressed()
```

Выполняет присваивание bPrimaryPressed из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 591–594

```
593 Записывает в bPrimaryPressed значение true
```

<a id="sym-700101"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::Action_Primary_Released

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 596 · function

```
void ANetworkPredictionExtrasCharacter_MockAbility::Action_Primary_Released()
```

Выполняет присваивание bPrimaryPressed из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 596–599

```
598 Записывает в bPrimaryPressed значение false
```

<a id="sym-700102"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::Action_Secondary_Pressed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 601 · function

```
void ANetworkPredictionExtrasCharacter_MockAbility::Action_Secondary_Pressed()
```

Выполняет присваивание bSecondaryPressed из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 601–604

```
603 Записывает в bSecondaryPressed значение true
```

<a id="sym-700103"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::Action_Secondary_Released

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasCharacter.cpp, строка 606 · function

```
void ANetworkPredictionExtrasCharacter_MockAbility::Action_Secondary_Released()
```

Выполняет присваивание bSecondaryPressed из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 606–609

```
608 Записывает в bSecondaryPressed значение false
```

<a id="sym-700104"></a>

## ANetworkPredictionExtrasFlyingPawn::ANetworkPredictionExtrasFlyingPawn

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasFlyingPawn.cpp, строка 33 · function

```
ANetworkPredictionExtrasFlyingPawn::ANetworkPredictionExtrasFlyingPawn(const FObjectInitializer & ObjectInitializer)
```

AST · строки 33–39

```
35 Записывает в FlyingMovementComponent значение CreateDefaultSubobject<UFlyingMovementComponent>(Name_FlyingMovementComponent)
36 Вызывает ensure(FlyingMovementComponent)
38 Вызывает SetReplicateMovement(false)
```

<a id="sym-700105"></a>

## ANetworkPredictionExtrasFlyingPawn::BeginPlay

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasFlyingPawn.cpp, строка 41 · function

```
void ANetworkPredictionExtrasFlyingPawn::BeginPlay()
```

AST · строки 41–62

```
43 Вызывает Super::BeginPlay()
45 Если (UWorld* World = GetWorld())
47   Если (ensure(FlyingMovementComponent))
49     Вызывает FlyingMovementComponent->ProduceInputDelegate.BindUObject(this, &ANetworkPredictionExtrasFlyingPawn::ProduceInput)
53   Если (FlyingPawnCVars::BindAutomatically > 0)
55     Если (ULocalPlayer* LocalPlayer = World->GetFirstLocalPlayerFromController())
57       Вызывает LocalPlayer->Exec(World, TEXT("setbind Nine nms.Debug.LocallyControlledPawn"), *GLog)
58       Вызывает LocalPlayer->Exec(World, TEXT("setbind Zero nms.Debug.ToggleContinous"), *GLog)
```

<a id="sym-700106"></a>

## ANetworkPredictionExtrasFlyingPawn::GetNetConnection

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasFlyingPawn.cpp, строка 64 · function

```
UNetConnection * ANetworkPredictionExtrasFlyingPawn::GetNetConnection() const
```

AST · строки 64–92

```
66 Объявляет — UNetConnection* SuperNetConnection = Super::GetNetConnection();
67 Если (SuperNetConnection)
69   Возвращает SuperNetConnection
72 Если (bFakeAutonomousProxy)
74   Если (GetLocalRole() == ROLE_Authority)
76     Цикл — for (FConstPlayerControllerIterator Iterator = GetWorld()->GetPlayerControllerIterator(); Iterator; ++Iterator)
78       Объявляет — APlayerController* PC = Iterator->Get();
79       Если (PC->GetNetConnection() && PC->GetPawn())
81         Возвращает PC->GetNetConnection()
85   Если (GetLocalRole() == ROLE_AutonomousProxy && GetWorld()->GetFirstPlayerController() && GetWorld()->GetFirstPlayerController()->GetPawn())
87     Возвращает GetWorld()->GetFirstPlayerController()->GetNetConnection()
91 Возвращает nullptr
```

<a id="sym-700107"></a>

## ANetworkPredictionExtrasFlyingPawn::SetupPlayerInputComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasFlyingPawn.cpp, строка 94 · function

```
void ANetworkPredictionExtrasFlyingPawn::SetupPlayerInputComponent(UInputComponent * PlayerInputComponent)
```

AST · строки 94–140

```
101 Если (APlayerController* PC = Cast<APlayerController>(GetController()))
103   Если (PC->PlayerInput)
106     Вызывает PC->PlayerInput->AddAxisMapping(FInputAxisKeyMapping(TEXT("MoveRight"), EKeys::Gamepad_LeftX))
107     Вызывает PC->PlayerInput->AddAxisMapping(FInputAxisKeyMapping(TEXT("MoveForward"), EKeys::Gamepad_LeftY))
108     Вызывает PC->PlayerInput->AddAxisMapping(FInputAxisKeyMapping(TEXT("LookYaw"), EKeys::Gamepad_RightX))
109     Вызывает PC->PlayerInput->AddAxisMapping(FInputAxisKeyMapping(TEXT("LookPitch"), EKeys::Gamepad_RightY))
110     Вызывает PC->PlayerInput->AddAxisMapping(FInputAxisKeyMapping(TEXT("LeftTriggerAxis"), EKeys::Gamepad_LeftTriggerAxis))
111     Вызывает PC->PlayerInput->AddAxisMapping(FInputAxisKeyMapping(TEXT("RightTriggerAxis"), EKeys::Gamepad_RightTriggerAxis))
112     Вызывает PC->PlayerInput->AddActionMapping(FInputActionKeyMapping(TEXT("LeftShoulder"), EKeys::Gamepad_LeftShoulder))
113     Вызывает PC->PlayerInput->AddActionMapping(FInputActionKeyMapping(TEXT("RightShoulder"), EKeys::Gamepad_RightShoulder))
116     Вызывает PC->PlayerInput->AddAxisMapping(FInputAxisKeyMapping(TEXT("MoveRight"), EKeys::D, 1.f))
117     Вызывает PC->PlayerInput->AddAxisMapping(FInputAxisKeyMapping(TEXT("MoveRight"), EKeys::A, -1.f))
118     Вызывает PC->PlayerInput->AddAxisMapping(FInputAxisKeyMapping(TEXT("MoveForward"), EKeys::W, 1.f))
119     Вызывает PC->PlayerInput->AddAxisMapping(FInputAxisKeyMapping(TEXT("MoveForward"), EKeys::S, -1.f))
120     Вызывает PC->PlayerInput->AddAxisMapping(FInputAxisKeyMapping(TEXT("LeftTriggerAxis"), EKeys::C, 1.f))
121     Вызывает PC->PlayerInput->AddAxisMapping(FInputAxisKeyMapping(TEXT("RightTriggerAxis"), EKeys::LeftControl, 1.f))
124     Вызывает PC->PlayerInput->AddAxisMapping(FInputAxisKeyMapping(TEXT("LookYaw"), EKeys::MouseX))
125     Вызывает PC->PlayerInput->AddAxisMapping(FInputAxisKeyMapping(TEXT("LookPitch"), EKeys::MouseY))
129 Вызывает PlayerInputComponent->BindAxis(TEXT("MoveForward"), this, &ThisClass::InputAxis_MoveForward)
130 Вызывает PlayerInputComponent->BindAxis(TEXT("MoveRight"), this, &ThisClass::InputAxis_MoveRight)
131 Вызывает PlayerInputComponent->BindAxis(TEXT("LookYaw"), this, &ThisClass::InputAxis_LookYaw)
132 Вызывает PlayerInputComponent->BindAxis(TEXT("LookPitch"), this, &ThisClass::InputAxis_LookPitch)
133 Вызывает PlayerInputComponent->BindAxis(TEXT("RightTriggerAxis"), this, &ThisClass::InputAxis_MoveUp)
134 Вызывает PlayerInputComponent->BindAxis(TEXT("LeftTriggerAxis"), this, &ThisClass::InputAxis_MoveDown)
136 Вызывает PlayerInputComponent->BindAction(TEXT("LeftShoulder"), IE_Pressed, this, &ThisClass::Action_LeftShoulder_Pressed)
137 Вызывает PlayerInputComponent->BindAction(TEXT("LeftShoulder"), IE_Released, this, &ThisClass::Action_LeftShoulder_Released)
138 Вызывает PlayerInputComponent->BindAction(TEXT("RightShoulder"), IE_Pressed, this, &ThisClass::Action_RightShoulder_Pressed)
139 Вызывает PlayerInputComponent->BindAction(TEXT("RightShoulder"), IE_Released, this, &ThisClass::Action_RightShoulder_Released)
```

<a id="sym-700108"></a>

## ANetworkPredictionExtrasFlyingPawn::InputAxis_MoveForward

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasFlyingPawn.cpp, строка 142 · function

```
void ANetworkPredictionExtrasFlyingPawn::InputAxis_MoveForward(float Value)
```

AST · строки 142–145

```
144 Записывает в CachedMoveInput.X значение FMath::Clamp(Value, -1.0f, 1.0f)
```

<a id="sym-700109"></a>

## ANetworkPredictionExtrasFlyingPawn::InputAxis_MoveRight

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasFlyingPawn.cpp, строка 147 · function

```
void ANetworkPredictionExtrasFlyingPawn::InputAxis_MoveRight(float Value)
```

AST · строки 147–150

```
149 Записывает в CachedMoveInput.Y значение FMath::Clamp(Value, -1.0f, 1.0f)
```

<a id="sym-700110"></a>

## ANetworkPredictionExtrasFlyingPawn::InputAxis_LookYaw

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasFlyingPawn.cpp, строка 152 · function

```
void ANetworkPredictionExtrasFlyingPawn::InputAxis_LookYaw(float Value)
```

AST · строки 152–155

```
154 Записывает в CachedLookInput.X значение FMath::Clamp(Value, -1.0f, 1.0f)
```

<a id="sym-700111"></a>

## ANetworkPredictionExtrasFlyingPawn::InputAxis_LookPitch

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasFlyingPawn.cpp, строка 157 · function

```
void ANetworkPredictionExtrasFlyingPawn::InputAxis_LookPitch(float Value)
```

AST · строки 157–160

```
159 Записывает в CachedLookInput.Y значение FMath::Clamp(Value, -1.0f, 1.0f)
```

<a id="sym-700112"></a>

## ANetworkPredictionExtrasFlyingPawn::InputAxis_MoveUp

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasFlyingPawn.cpp, строка 162 · function

```
void ANetworkPredictionExtrasFlyingPawn::InputAxis_MoveUp(float Value)
```

AST · строки 162–165

```
164 Записывает в CachedMoveInput.Z значение FMath::Clamp(CachedMoveInput.Z + Value, -1.0, 1.0)
```

<a id="sym-700113"></a>

## ANetworkPredictionExtrasFlyingPawn::InputAxis_MoveDown

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasFlyingPawn.cpp, строка 167 · function

```
void ANetworkPredictionExtrasFlyingPawn::InputAxis_MoveDown(float Value)
```

AST · строки 167–170

```
169 Записывает в CachedMoveInput.Z значение FMath::Clamp(CachedMoveInput.Z - Value, -1.0, 1.0)
```

<a id="sym-700114"></a>

## ANetworkPredictionExtrasFlyingPawn::Tick

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasFlyingPawn.cpp, строка 172 · function

```
void ANetworkPredictionExtrasFlyingPawn::Tick(float DeltaSeconds)
```

AST · строки 172–186

```
174 Вызывает Super::Tick(DeltaSeconds)
177 Если (bFakeAutonomousProxy && GetLocalRole() == ROLE_Authority)
179   Если (GetRemoteRole() != ROLE_AutonomousProxy)
181     Вызывает SetAutonomousProxy(true)
```

<a id="sym-700115"></a>

## ANetworkPredictionExtrasFlyingPawn::PrintDebug

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasFlyingPawn.cpp, строка 188 · function

```
void ANetworkPredictionExtrasFlyingPawn::PrintDebug()
```

AST · строки 188–207

```
190 Вызывает UE_LOGF(LogNetworkPrediction, Warning, "======== ANetworkPredictionExtrasFlyingPawn::PrintDebug ========")
192 Объявляет — FSlowHeartBeatScope SuspendHeartBeat;
193 Объявляет — FDisableHitchDetectorScope SuspendGameThreadHitch;
195 Вызывает PrintScriptCallstack()
197 Объявляет — const SIZE_T StackTraceSize = 65535;
198 Объявляет — ANSICHAR* StackTrace = (ANSICHAR*)FMemory::SystemMalloc(StackTraceSize);
199 Если (StackTrace != nullptr)
201   Записывает в StackTrace[0] значение 0
203   Вызывает FPlatformStackWalk::StackWalkAndDump(StackTrace, StackTraceSize, 1)
204   Вызывает UE_LOGF(LogNetworkPrediction, Log, "Call Stack:\n%ls", ANSI_TO_TCHAR(StackTrace))
205   Вызывает FMemory::SystemFree(StackTrace)
```

<a id="sym-700116"></a>

## ANetworkPredictionExtrasFlyingPawn::GetMaxMoveSpeed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasFlyingPawn.cpp, строка 209 · function

```
float ANetworkPredictionExtrasFlyingPawn::GetMaxMoveSpeed() const
```

Возвращает результат FlyingMovementComponent->GetMaxMoveSpeed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает FlyingMovementComponent->GetMaxMoveSpeed()
```

<a id="sym-700117"></a>

## ANetworkPredictionExtrasFlyingPawn::SetMaxMoveSpeed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasFlyingPawn.cpp, строка 214 · function

```
void ANetworkPredictionExtrasFlyingPawn::SetMaxMoveSpeed(float NewMaxMoveSpeed)
```

Передаёт управление FlyingMovementComponent->SetMaxMoveSpeed с аргументами NewMaxMoveSpeed. Сам вызов записан как отдельная инструкция.

AST · строки 214–217

```
216 Вызывает FlyingMovementComponent->SetMaxMoveSpeed(NewMaxMoveSpeed)
```

<a id="sym-700118"></a>

## ANetworkPredictionExtrasFlyingPawn::AddMaxMoveSpeed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasFlyingPawn.cpp, строка 219 · function

```
void ANetworkPredictionExtrasFlyingPawn::AddMaxMoveSpeed(float AdditiveMaxMoveSpeed)
```

Передаёт управление FlyingMovementComponent->AddMaxMoveSpeed с аргументами AdditiveMaxMoveSpeed. Сам вызов записан как отдельная инструкция.

AST · строки 219–222

```
221 Вызывает FlyingMovementComponent->AddMaxMoveSpeed(AdditiveMaxMoveSpeed)
```

<a id="sym-700119"></a>

## ANetworkPredictionExtrasFlyingPawn::ProduceInput

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasFlyingPawn.cpp, строка 224 · function

```
void ANetworkPredictionExtrasFlyingPawn::ProduceInput(const int32 DeltaMS,FFlyingMovementInputCmd & Cmd)
```

AST · строки 224–415

```
238 Если (InputPreset == ENetworkPredictionExtrasFlyingInputPreset::Forward)
240   Записывает в Cmd.MovementInput значение FVector(1.f, 0.f, 0.f)
241   Записывает в Cmd.RotationInput значение FRotator::ZeroRotator
242   Завершает вызов без значения
245 Если (GetController() == nullptr)
247   Если (GetLocalRole() == ENetRole::ROLE_Authority && GetRemoteRole() == ENetRole::ROLE_SimulatedProxy)
250     Записывает в Cmd значение FFlyingMovementInputCmd()
253   Записывает в CachedMoveInput значение FVector3f::ZeroVector
254   Записывает в CachedLookInput значение FVector2D::ZeroVector
257   Завершает вызов без значения
260 Если (USpringArmComponent* SpringComp = FindComponentByClass<USpringArmComponent>())
263   Записывает в SpringComp->bUsePawnControlRotation значение true
267 Объявляет — static float LookRateYaw = 150.f;
268 Объявляет — static float LookRatePitch = 150.f;
270 Объявляет — static float ControllerLookRateYaw = 1.5f;
271 Объявляет — static float ControllerLookRatePitch = 1.5f;
274 Записывает в Cmd.MovementInput значение FVector::ZeroVector
275 Записывает в Cmd.RotationInput значение FRotator::ZeroRotator
277 Объявляет — const float DeltaTimeSeconds = (float)DeltaMS / 1000.f;
279 Выбор ветви — switch (FlyingPawnCVars::CameraStyle)
281   Ветка 0
284     Если (USpringArmComponent* SpringComp = FindComponentByClass<USpringArmComponent>())
287       Записывает в SpringComp->bUsePawnControlRotation значение false
290     Записывает в Cmd.RotationInput.Yaw значение CachedLookInput.X * LookRateYaw
291     Записывает в Cmd.RotationInput.Pitch значение CachedLookInput.Y * LookRatePitch
292     Записывает в Cmd.RotationInput.Roll значение 0
294     Записывает в Cmd.MovementInput значение (FVector)CachedMoveInput
295     Выходит из ближайшего цикла или switch — break;
297   Ветка 1
300     Объявляет — APlayerController* PC = Cast<APlayerController>(GetController());
301     Если (ensure(PC))
304       Вызывает PC->AddYawInput(CachedLookInput.X * ControllerLookRateYaw )
305       Вызывает PC->AddPitchInput(CachedLookInput.Y * ControllerLookRatePitch )
307       Объявляет — const float RotationMagMin = (1e-3f);
309       Объявляет — float RotationInputYaw = 0.f;
310       Если (CachedMoveInput.Size() >= RotationMagMin)
312         Объявляет — FVector DesiredMovementDir = PC->GetControlRotation().RotateVector((FVector)CachedMoveInput);
316         Объявляет — FVector DesiredMoveDir2D = FVector(DesiredMovementDir.X, DesiredMovementDir.Y, 0.f);
317         Вызывает DesiredMoveDir2D.Normalize()
319         Объявляет — const float DesiredYaw = DesiredMoveDir2D.Rotation().Yaw;
320         Объявляет — const float DeltaYaw = DesiredYaw - GetActorRotation().Yaw;
321         Записывает в Cmd.RotationInput.Yaw значение DeltaYaw / DeltaTimeSeconds
325       Записывает в Cmd.MovementInput значение FVector(FMath::Clamp<float>( CachedMoveInput.Size2D(), -1.f, 1.f ), 0.0f, CachedMoveInput.Z)
327     Выходит из ближайшего цикла или switch — break;
329   Ветка 2
332     Объявляет — APlayerController* PC = Cast<APlayerController>(GetController());
333     Если (ensure(PC))
336       Вызывает PC->AddYawInput(CachedLookInput.X * ControllerLookRateYaw )
337       Вызывает PC->AddPitchInput(CachedLookInput.Y * ControllerLookRatePitch )
340       Объявляет — const float RotationMagMin = (1e-3f);
341       Объявляет — const float MoveInputMag = CachedMoveInput.Size();
343       Объявляет — float RotationInputYaw = 0.f;
344       Объявляет — float RotationInputPitch = 0.f;
345       Объявляет — float RotationInputRoll = 0.f;
347       Если (MoveInputMag >= RotationMagMin)
349         Объявляет — FVector DesiredMovementDir = PC->GetControlRotation().RotateVector((FVector)CachedMoveInput);
351         Объявляет — const float DesiredYaw = DesiredMovementDir.Rotation().Yaw;
352         Объявляет — const float DeltaYaw = DesiredYaw - GetActorRotation().Yaw;
354         Объявляет — const float DesiredPitch = DesiredMovementDir.Rotation().Pitch;
355         Объявляет — const float DeltaPitch = DesiredPitch - GetActorRotation().Pitch;
357         Объявляет — const float DesiredRoll = DesiredMovementDir.Rotation().Roll;
358         Объявляет — const float DeltaRoll = DesiredRoll - GetActorRotation().Roll;
361         Записывает в RotationInputYaw значение DeltaYaw / DeltaTimeSeconds
362         Записывает в RotationInputPitch значение DeltaPitch / DeltaTimeSeconds
363         Записывает в RotationInputRoll значение DeltaRoll / DeltaTimeSeconds
367       Записывает в Cmd.RotationInput.Yaw значение RotationInputYaw
368       Записывает в Cmd.RotationInput.Pitch значение RotationInputPitch
369       Записывает в Cmd.RotationInput.Roll значение RotationInputRoll
371       Записывает в Cmd.MovementInput значение FVector(FMath::Clamp<float>( MoveInputMag, -1.f, 1.f ), 0.0f, 0.0f)
373     Выходит из ближайшего цикла или switch — break;
375   Ветка 3
378     Объявляет — APlayerController* PC = Cast<APlayerController>(GetController());
379     Если (ensure(PC))
382       Вызывает PC->AddYawInput(CachedLookInput.X * ControllerLookRateYaw )
385       Объявляет — const float RotationMagMin = (1e-3f);
386       Объявляет — const float MoveInputMag = CachedMoveInput.Size2D();
388       Объявляет — float RotationInputYaw = 0.f;
389       Если (MoveInputMag >= RotationMagMin)
391         Объявляет — FVector DesiredMovementDir = PC->GetControlRotation().RotateVector((FVector)CachedMoveInput);
393         Объявляет — const bool bIsUpsideDown = FVector::DotProduct(FVector(0.f, 0.f, 1.f), GetActorQuat().GetUpVector() ) < 0.f;
394         Если (bIsUpsideDown)
396           Обновляет DesiredMovementDir операцией *= с -1.f
399         Объявляет — const float DesiredYaw = DesiredMovementDir.Rotation().Yaw;
400         Объявляет — const float DeltaYaw = DesiredYaw - GetActorRotation().Yaw;
403         Записывает в RotationInputYaw значение DeltaYaw / DeltaTimeSeconds
406       Записывает в Cmd.RotationInput.Yaw значение RotationInputYaw
407       Записывает в Cmd.RotationInput.Pitch значение CachedLookInput.Y * LookRatePitch
408       Записывает в Cmd.RotationInput.Roll значение 0
410       Записывает в Cmd.MovementInput значение FVector(FMath::Clamp<float>( MoveInputMag, -1.f, 1.f ), 0.0f, CachedMoveInput.Z)
412     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-700120"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::ANetworkPredictionExtrasFlyingPawn_MockAbility

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasFlyingPawn.cpp, строка 419 · function

```
ANetworkPredictionExtrasFlyingPawn_MockAbility::ANetworkPredictionExtrasFlyingPawn_MockAbility(const FObjectInitializer & ObjectInitializer)
```

AST · строки 419–423

```
420 Инициализирует — : Super(ObjectInitializer.SetDefaultSubobjectClass<UMockFlyingAbilityComponent>(Name_FlyingMovementComponent))
421 Пустое тело функции.
```

<a id="sym-700121"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::GetMockFlyingAbilityComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasFlyingPawn.cpp, строка 425 · function

```
UMockFlyingAbilityComponent * ANetworkPredictionExtrasFlyingPawn_MockAbility::GetMockFlyingAbilityComponent()
```

AST · строки 425–428

```
427 Возвращает Cast<UMockFlyingAbilityComponent>(FlyingMovementComponent)
```

<a id="sym-700122"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::GetMockFlyingAbilityComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasFlyingPawn.cpp, строка 430 · function

```
const UMockFlyingAbilityComponent * ANetworkPredictionExtrasFlyingPawn_MockAbility::GetMockFlyingAbilityComponent() const
```

AST · строки 430–433

```
432 Возвращает Cast<UMockFlyingAbilityComponent>(FlyingMovementComponent)
```

<a id="sym-700123"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::ProduceInput

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasFlyingPawn.cpp, строка 435 · function

```
void ANetworkPredictionExtrasFlyingPawn_MockAbility::ProduceInput(const int32 SimTimeMS,FMockAbilityInputCmd & Cmd)
```

AST · строки 435–470

```
437 Вызывает Super::ProduceInput(SimTimeMS, Cmd)
439 Выбор ветви — switch(AbilityInputPreset)
441   Ветка ENetworkPredictionExtrasMockAbilityInputPreset::None
442     Записывает в Cmd.bSprintPressed значение bSprintPressed
443     Записывает в Cmd.bDashPressed значение bDashPressed
444     Записывает в Cmd.bBlinkPressed значение bBlinkPressed
445     Записывает в Cmd.bPrimaryPressed значение bPrimaryPressed
446     Записывает в Cmd.bSecondaryPressed значение bSecondaryPressed
447     Выходит из ближайшего цикла или switch — break;
448   Ветка ENetworkPredictionExtrasMockAbilityInputPreset::Sprint
449     Записывает в Cmd.bSprintPressed значение true
450     Записывает в Cmd.bDashPressed значение false
451     Записывает в Cmd.bBlinkPressed значение false
452     Записывает в Cmd.bPrimaryPressed значение false
453     Записывает в Cmd.bSecondaryPressed значение false
454     Выходит из ближайшего цикла или switch — break;
455   Ветка ENetworkPredictionExtrasMockAbilityInputPreset::Dash
456     Записывает в Cmd.bSprintPressed значение false
457     Записывает в Cmd.bDashPressed значение true
458     Записывает в Cmd.bBlinkPressed значение false
459     Записывает в Cmd.bPrimaryPressed значение false
460     Записывает в Cmd.bSecondaryPressed значение false
461     Выходит из ближайшего цикла или switch — break;
462   Ветка ENetworkPredictionExtrasMockAbilityInputPreset::Blink
463     Записывает в Cmd.bSprintPressed значение false
464     Записывает в Cmd.bDashPressed значение false
465     Записывает в Cmd.bBlinkPressed значение true
466     Записывает в Cmd.bPrimaryPressed значение false
467     Записывает в Cmd.bSecondaryPressed значение false
468     Выходит из ближайшего цикла или switch — break;
469 Операция — ;
```

<a id="sym-700124"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::BeginPlay

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasFlyingPawn.cpp, строка 472 · function

```
void ANetworkPredictionExtrasFlyingPawn_MockAbility::BeginPlay()
```

AST · строки 472–483

```
474 Вызывает Super::BeginPlay()
476 Если (UWorld* World = GetWorld())
478   Если (UMockFlyingAbilityComponent* FlyingAbilityComponent = GetMockFlyingAbilityComponent())
480     Вызывает FlyingAbilityComponent->ProduceInputDelegate.BindUObject(this, &ANetworkPredictionExtrasFlyingPawn_MockAbility::ProduceInput)
```

<a id="sym-700125"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::GetStamina

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasFlyingPawn.cpp, строка 485 · function

```
float ANetworkPredictionExtrasFlyingPawn_MockAbility::GetStamina() const
```

AST · строки 485–492

```
487 Если (const UMockFlyingAbilityComponent* FlyingAbilityComponent = GetMockFlyingAbilityComponent())
489   Возвращает FlyingAbilityComponent->GetStamina()
491 Возвращает 0.f
```

<a id="sym-700126"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::GetMaxStamina

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasFlyingPawn.cpp, строка 494 · function

```
float ANetworkPredictionExtrasFlyingPawn_MockAbility::GetMaxStamina() const
```

AST · строки 494–501

```
496 Если (const UMockFlyingAbilityComponent* FlyingAbilityComponent = GetMockFlyingAbilityComponent())
498   Возвращает FlyingAbilityComponent->GetMaxStamina()
500 Возвращает 0.f
```

<a id="sym-700127"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::SetupPlayerInputComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasFlyingPawn.cpp, строка 503 · function

```
void ANetworkPredictionExtrasFlyingPawn_MockAbility::SetupPlayerInputComponent(UInputComponent * PlayerInputComponent)
```

AST · строки 503–541

```
505 Вызывает Super::SetupPlayerInputComponent(PlayerInputComponent)
507 Если (APlayerController* PC = Cast<APlayerController>(GetController()))
509   Если (PC->PlayerInput)
512     Вызывает PC->PlayerInput->AddActionMapping(FInputActionKeyMapping(TEXT("Sprint"), EKeys::Gamepad_LeftThumbstick))
513     Вызывает PC->PlayerInput->AddActionMapping(FInputActionKeyMapping(TEXT("Dash"), EKeys::Gamepad_FaceButton_Left))
514     Вызывает PC->PlayerInput->AddActionMapping(FInputActionKeyMapping(TEXT("Blink"), EKeys::Gamepad_FaceButton_Top))
515     Вызывает PC->PlayerInput->AddActionMapping(FInputActionKeyMapping(TEXT("Primary"), EKeys::Gamepad_RightShoulder))
516     Вызывает PC->PlayerInput->AddActionMapping(FInputActionKeyMapping(TEXT("Secondary"), EKeys::Gamepad_LeftShoulder))
519     Вызывает PC->PlayerInput->AddActionMapping(FInputActionKeyMapping(TEXT("Sprint"), EKeys::LeftShift))
520     Вызывает PC->PlayerInput->AddActionMapping(FInputActionKeyMapping(TEXT("Dash"), EKeys::Q))
521     Вызывает PC->PlayerInput->AddActionMapping(FInputActionKeyMapping(TEXT("Blink"), EKeys::E))
522     Вызывает PC->PlayerInput->AddActionMapping(FInputActionKeyMapping(TEXT("Primary"), EKeys::LeftMouseButton))
523     Вызывает PC->PlayerInput->AddActionMapping(FInputActionKeyMapping(TEXT("Secondary"), EKeys::RightMouseButton))
527 Вызывает PlayerInputComponent->BindAction(TEXT("Sprint"), IE_Pressed, this, &ThisClass::Action_Sprint_Pressed)
528 Вызывает PlayerInputComponent->BindAction(TEXT("Sprint"), IE_Released, this, &ThisClass::Action_Sprint_Released)
530 Вызывает PlayerInputComponent->BindAction(TEXT("Dash"), IE_Pressed, this, &ThisClass::Action_Dash_Pressed)
531 Вызывает PlayerInputComponent->BindAction(TEXT("Dash"), IE_Released, this, &ThisClass::Action_Dash_Released)
533 Вызывает PlayerInputComponent->BindAction(TEXT("Blink"), IE_Pressed, this, &ThisClass::Action_Blink_Pressed)
534 Вызывает PlayerInputComponent->BindAction(TEXT("Blink"), IE_Released, this, &ThisClass::Action_Blink_Released)
536 Вызывает PlayerInputComponent->BindAction(TEXT("Primary"), IE_Pressed, this, &ThisClass::Action_Primary_Pressed)
537 Вызывает PlayerInputComponent->BindAction(TEXT("Primary"), IE_Released, this, &ThisClass::Action_Primary_Released)
539 Вызывает PlayerInputComponent->BindAction(TEXT("Secondary"), IE_Pressed, this, &ThisClass::Action_Secondary_Pressed)
540 Вызывает PlayerInputComponent->BindAction(TEXT("Secondary"), IE_Released, this, &ThisClass::Action_Secondary_Released)
```

<a id="sym-700128"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Sprint_Pressed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasFlyingPawn.cpp, строка 543 · function

```
void ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Sprint_Pressed()
```

Выполняет присваивание bSprintPressed из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 543–546

```
545 Записывает в bSprintPressed значение true
```

<a id="sym-700129"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Sprint_Released

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasFlyingPawn.cpp, строка 548 · function

```
void ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Sprint_Released()
```

Выполняет присваивание bSprintPressed из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 548–551

```
550 Записывает в bSprintPressed значение false
```

<a id="sym-700130"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Dash_Pressed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasFlyingPawn.cpp, строка 553 · function

```
void ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Dash_Pressed()
```

Выполняет присваивание bDashPressed из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 553–556

```
555 Записывает в bDashPressed значение true
```

<a id="sym-700131"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Dash_Released

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasFlyingPawn.cpp, строка 558 · function

```
void ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Dash_Released()
```

Выполняет присваивание bDashPressed из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 558–561

```
560 Записывает в bDashPressed значение false
```

<a id="sym-700132"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Blink_Pressed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasFlyingPawn.cpp, строка 563 · function

```
void ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Blink_Pressed()
```

Выполняет присваивание bBlinkPressed из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 563–566

```
565 Записывает в bBlinkPressed значение true
```

<a id="sym-700133"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Blink_Released

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasFlyingPawn.cpp, строка 568 · function

```
void ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Blink_Released()
```

Выполняет присваивание bBlinkPressed из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 568–571

```
570 Записывает в bBlinkPressed значение false
```

<a id="sym-700134"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Primary_Pressed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasFlyingPawn.cpp, строка 573 · function

```
void ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Primary_Pressed()
```

Выполняет присваивание bPrimaryPressed из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 573–576

```
575 Записывает в bPrimaryPressed значение true
```

<a id="sym-700135"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Primary_Released

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasFlyingPawn.cpp, строка 578 · function

```
void ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Primary_Released()
```

Выполняет присваивание bPrimaryPressed из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 578–581

```
580 Записывает в bPrimaryPressed значение false
```

<a id="sym-700136"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Secondary_Pressed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasFlyingPawn.cpp, строка 583 · function

```
void ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Secondary_Pressed()
```

Выполняет присваивание bSecondaryPressed из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 583–586

```
585 Записывает в bSecondaryPressed значение true
```

<a id="sym-700137"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Secondary_Released

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasFlyingPawn.cpp, строка 588 · function

```
void ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Secondary_Released()
```

Выполняет присваивание bSecondaryPressed из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 588–591

```
590 Записывает в bSecondaryPressed значение false
```

<a id="sym-700138"></a>

## ANetworkPredictionExtrasGameMode::ANetworkPredictionExtrasGameMode

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasGameMode.cpp, строка 6 · function

```
ANetworkPredictionExtrasGameMode::ANetworkPredictionExtrasGameMode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 6–10

```
7 Инициализирует — : Super(ObjectInitializer)
9 Записывает в GameStateClass значение ANetworkPredictionExtrasGameState::StaticClass()
```

<a id="sym-700139"></a>

## FNetworkPredictionExtrasModule::StartupModule

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasModule.cpp, строка 17 · prototype

```
void FNetworkPredictionExtrasModule::StartupModule()
```

[Разбор связанной реализации](symbols-0701.md#sym-700141)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-700140"></a>

## FNetworkPredictionExtrasModule::ShutdownModule

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasModule.cpp, строка 18 · prototype

```
void FNetworkPredictionExtrasModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0701.md#sym-700144)

<a id="sym-700141"></a>

## FNetworkPredictionExtrasModule::StartupModule

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasModule.cpp, строка 24 · function

```
void FNetworkPredictionExtrasModule::StartupModule()
```

AST · строки 24–38

```
26 Записывает в PostEngineInitHandle значение FCoreDelegates::GetOnPostEngineInit().AddLambda([]() { UMockRootMotionSourceClassMap::InitSingleton(); })
31 Ветка препроцессора — #if WITH_EDITOR
32   Записывает в PieHandle значение FEditorDelegates::PreBeginPIE.AddLambda([this](const bool bBegan) { UMockRootMotionSourceClassMap::BuildClassMap(); })
```

<a id="sym-700142"></a>

## FNetworkPredictionExtrasModule::StartupModule::__anon83b6417e0102

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasModule.cpp, строка 27 · function

```
FNetworkPredictionExtrasModule::StartupModule::__anon83b6417e0102()
```

Лямбда AST · строки 27–29

```
26 Захват лямбды — []
28 Вызывает UMockRootMotionSourceClassMap::InitSingleton()
```

<a id="sym-700143"></a>

## FNetworkPredictionExtrasModule::StartupModule::__anon83b6417e0202

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasModule.cpp, строка 33 · function

```
FNetworkPredictionExtrasModule::StartupModule::__anon83b6417e0202(const bool bBegan)
```

Лямбда AST · строки 33–35

```
32 Захват лямбды — [this]
34 Вызывает UMockRootMotionSourceClassMap::BuildClassMap()
```

<a id="sym-700144"></a>

## FNetworkPredictionExtrasModule::ShutdownModule

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Private/NetworkPredictionExtrasModule.cpp, строка 41 · function

```
void FNetworkPredictionExtrasModule::ShutdownModule()
```

AST · строки 41–50

```
43 Вызывает FCoreDelegates::GetOnPostEngineInit().Remove(PostEngineInitHandle)
44 Вызывает PostEngineInitHandle.Reset()
46 Ветка препроцессора — #if WITH_EDITOR
47   Вызывает FEditorDelegates::PreBeginPIE.Remove(PieHandle)
48   Вызывает PieHandle.Reset()
```

<a id="sym-700145"></a>

## UBaseMovementComponent::UBaseMovementComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/BaseMovementComponent.h, строка 21 · prototype

```
UBaseMovementComponent::UBaseMovementComponent()
```

[Разбор связанной реализации](symbols-0700.md#sym-699882)

<a id="sym-700146"></a>

## UBaseMovementComponent::InitializeComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/BaseMovementComponent.h, строка 23 · prototype

```
void UBaseMovementComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-0700.md#sym-699885)

<a id="sym-700147"></a>

## UBaseMovementComponent::OnRegister

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/BaseMovementComponent.h, строка 24 · prototype

```
void UBaseMovementComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0700.md#sym-699886)

<a id="sym-700148"></a>

## UBaseMovementComponent::RegisterComponentTickFunctions

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/BaseMovementComponent.h, строка 25 · prototype

```
void UBaseMovementComponent::RegisterComponentTickFunctions(bool bRegister)
```

[Разбор связанной реализации](symbols-0700.md#sym-699883)

<a id="sym-700149"></a>

## UBaseMovementComponent::OnBeginOverlap

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/BaseMovementComponent.h, строка 29 · function

```
void UBaseMovementComponent::OnBeginOverlap(UPrimitiveComponent * OverlappedComp,AActor * Other,UPrimitiveComponent * OtherComp,int32 OtherBodyIndex,bool bFromSweep,const FHitResult & SweepResult)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-700150"></a>

## UBaseMovementComponent::GetPhysicsPrimitiveComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/BaseMovementComponent.h, строка 32 · function

```
UPrimitiveComponent * UBaseMovementComponent::GetPhysicsPrimitiveComponent() const
```

AST · строки 32–32

```
32 Возвращает UpdatedPrimitive
```

<a id="sym-700151"></a>

## UBaseMovementComponent::SetUpdatedComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/BaseMovementComponent.h, строка 37 · prototype

```
void UBaseMovementComponent::SetUpdatedComponent(USceneComponent * NewUpdatedComponent)
```

[Разбор связанной реализации](symbols-0700.md#sym-699887)

Комментарий исходника

```
Basic "Update Component/Ticking"
```

<a id="sym-700152"></a>

## UBaseMovementComponent::UpdateTickRegistration

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/BaseMovementComponent.h, строка 38 · prototype

```
void UBaseMovementComponent::UpdateTickRegistration()
```

[Разбор связанной реализации](symbols-0700.md#sym-699884)

<a id="sym-700153"></a>

## UBaseMovementComponent::PhysicsVolumeChanged

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/BaseMovementComponent.h, строка 41 · prototype

```
void UBaseMovementComponent::PhysicsVolumeChanged(class APhysicsVolume * NewVolume)
```

[Разбор связанной реализации](symbols-0700.md#sym-699888)

<a id="sym-700154"></a>

## FBaseMovementSimulation::SafeMoveUpdatedComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/BaseMovementSimulation.h, строка 24 · prototype

```
bool FBaseMovementSimulation::SafeMoveUpdatedComponent(const FVector & Delta,const FQuat & NewRotation,bool bSweep,FHitResult & OutHit,ETeleportType Teleport) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699894)

<a id="sym-700155"></a>

## FBaseMovementSimulation::MoveUpdatedComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/BaseMovementSimulation.h, строка 25 · prototype

```
bool FBaseMovementSimulation::MoveUpdatedComponent(const FVector & Delta,const FQuat & NewRotation,bool bSweep,FHitResult * OutHit,ETeleportType Teleport) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699895)

<a id="sym-700156"></a>

## FBaseMovementSimulation::GetUpdateComponentTransform

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/BaseMovementSimulation.h, строка 26 · prototype

```
FTransform FBaseMovementSimulation::GetUpdateComponentTransform() const
```

[Разбор связанной реализации](symbols-0700.md#sym-699896)

<a id="sym-700157"></a>

## FBaseMovementSimulation::GetPenetrationAdjustment

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/BaseMovementSimulation.h, строка 28 · prototype

```
FVector FBaseMovementSimulation::GetPenetrationAdjustment(const FHitResult & Hit) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699890)

<a id="sym-700158"></a>

## FBaseMovementSimulation::OverlapTest

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/BaseMovementSimulation.h, строка 30 · prototype

```
bool FBaseMovementSimulation::OverlapTest(const FVector & Location,const FQuat & RotationQuat,const ECollisionChannel CollisionChannel,const FCollisionShape & CollisionShape,const AActor * IgnoreActor) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699891)

<a id="sym-700159"></a>

## FBaseMovementSimulation::InitCollisionParams

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/BaseMovementSimulation.h, строка 31 · prototype

```
void FBaseMovementSimulation::InitCollisionParams(FCollisionQueryParams & OutParams,FCollisionResponseParams & OutResponseParam) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699892)

<a id="sym-700160"></a>

## FBaseMovementSimulation::ResolvePenetration

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/BaseMovementSimulation.h, строка 32 · prototype

```
bool FBaseMovementSimulation::ResolvePenetration(const FVector & ProposedAdjustment,const FHitResult & Hit,const FQuat & NewRotationQuat) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699893)

<a id="sym-700161"></a>

## FBaseMovementSimulation::SetComponents

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/BaseMovementSimulation.h, строка 37 · function

```
void FBaseMovementSimulation::SetComponents(USceneComponent * InUpdatedComponent,UPrimitiveComponent * InPrimitiveComponent)
```

AST · строки 37–41

```
39 Записывает в UpdatedComponent значение InUpdatedComponent
40 Записывает в UpdatedPrimitive значение InPrimitiveComponent
```

<a id="sym-700162"></a>

## UCharacterMotionComponent::UCharacterMotionComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionComponent.h, строка 25 · prototype

```
UCharacterMotionComponent::UCharacterMotionComponent()
```

[Разбор связанной реализации](symbols-0700.md#sym-699903)

<a id="sym-700163"></a>

## UCharacterMotionComponent::TickComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionComponent.h, строка 27 · prototype

```
void UCharacterMotionComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0700.md#sym-699905)

<a id="sym-700164"></a>

## UCharacterMotionComponent::DECLARE_DELEGATE_TwoParams

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionComponent.h, строка 30 · prototype

```
UCharacterMotionComponent::DECLARE_DELEGATE_TwoParams(FProduceCharacterInput,const int32,FCharacterMotionInputCmd &)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (FProduceCharacterInput,const int32,FCharacterMotionInputCmd &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-700165"></a>

## UCharacterMotionComponent::OnBeginOverlap

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionComponent.h, строка 34 · prototype

```
void UCharacterMotionComponent::OnBeginOverlap(UPrimitiveComponent * OverlappedComp,AActor * Other,UPrimitiveComponent * OtherComp,int32 OtherBodyIndex,bool bFromSweep,const FHitResult & SweepResult)
```

[Разбор связанной реализации](symbols-0700.md#sym-699906)

Комментарий исходника

```
BeginOverlap has to be bound to a ufunction, so we have no choice but to bind here and forward into simulation code. Not ideal.
```

<a id="sym-700166"></a>

## UCharacterMotionComponent::ProduceInput

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionComponent.h, строка 41 · prototype

```
void UCharacterMotionComponent::ProduceInput(const int32 DeltaTimeMS,FCharacterMotionInputCmd * Cmd)
```

[Разбор связанной реализации](symbols-0700.md#sym-699907)

Комментарий исходника

```
Get latest local input prior to simulation step
```

<a id="sym-700167"></a>

## UCharacterMotionComponent::RestoreFrame

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionComponent.h, строка 44 · prototype

```
void UCharacterMotionComponent::RestoreFrame(const FCharacterMotionSyncState * SyncState,const FCharacterMotionAuxState * AuxState)
```

[Разбор связанной реализации](symbols-0700.md#sym-699908)

Комментарий исходника

```
Restore a previous frame prior to resimulating
```

<a id="sym-700168"></a>

## UCharacterMotionComponent::FinalizeFrame

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionComponent.h, строка 47 · prototype

```
void UCharacterMotionComponent::FinalizeFrame(const FCharacterMotionSyncState * SyncState,const FCharacterMotionAuxState * AuxState)
```

[Разбор связанной реализации](symbols-0700.md#sym-699909)

Комментарий исходника

```
Take output for simulation
```

<a id="sym-700169"></a>

## UCharacterMotionComponent::InitializeSimulationState

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionComponent.h, строка 50 · prototype

```
void UCharacterMotionComponent::InitializeSimulationState(FCharacterMotionSyncState * Sync,FCharacterMotionAuxState * Aux)
```

[Разбор связанной реализации](symbols-0700.md#sym-699910)

Комментарий исходника

```
Seed initial values based on component's state
```

<a id="sym-700170"></a>

## UCharacterMotionComponent::GetMaxMoveSpeed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionComponent.h, строка 52 · prototype

```
float UCharacterMotionComponent::GetMaxMoveSpeed() const
```

[Разбор связанной реализации](symbols-0700.md#sym-699912)

<a id="sym-700171"></a>

## UCharacterMotionComponent::SetMaxMoveSpeed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionComponent.h, строка 53 · prototype

```
void UCharacterMotionComponent::SetMaxMoveSpeed(float NewMaxMoveSpeed)
```

[Разбор связанной реализации](symbols-0700.md#sym-699913)

<a id="sym-700172"></a>

## UCharacterMotionComponent::AddMaxMoveSpeed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionComponent.h, строка 54 · prototype

```
void UCharacterMotionComponent::AddMaxMoveSpeed(float AdditiveMaxMoveSpeed)
```

[Разбор связанной реализации](symbols-0700.md#sym-699915)

<a id="sym-700173"></a>

## UCharacterMotionComponent::InitializeNetworkPredictionProxy

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionComponent.h, строка 59 · prototype

```
void UCharacterMotionComponent::InitializeNetworkPredictionProxy()
```

[Разбор связанной реализации](symbols-0700.md#sym-699904)

Комментарий исходника

```
Network Prediction
```

<a id="sym-700174"></a>

## UCharacterMotionComponent::InitCharacterMotionSimulation

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionComponent.h, строка 63 · prototype

```
void UCharacterMotionComponent::InitCharacterMotionSimulation(FCharacterMotionSimulation * Simulation)
```

[Разбор связанной реализации](symbols-0700.md#sym-699911)

<a id="sym-700175"></a>

## UCharacterMotionComponent::GetDefaultMaxSpeed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionComponent.h, строка 65 · prototype

```
float UCharacterMotionComponent::GetDefaultMaxSpeed()
```

[Разбор связанной реализации](symbols-0700.md#sym-699898)

<a id="sym-700176"></a>

## FCharacterMotionInputCmd::FCharacterMotionInputCmd

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 24 · function

```
FCharacterMotionInputCmd::FCharacterMotionInputCmd()
```

AST · строки 24–27

```
25 Инициализирует — : RotationInput(ForceInitToZero) , MovementInput(ForceInitToZero)
27 Пустое тело функции.
```

<a id="sym-700177"></a>

## FCharacterMotionInputCmd::NetSerialize

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 29 · function

```
void FCharacterMotionInputCmd::NetSerialize(const FNetSerializeParams & P)
```

AST · строки 29–33

```
31 Операция — P.Ar << RotationInput
32 Операция — P.Ar << MovementInput
```

<a id="sym-700178"></a>

## FCharacterMotionInputCmd::ToString

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 35 · function

```
void FCharacterMotionInputCmd::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 35–39

```
37 Вызывает Out.Appendf("MovementInput: X=%.2f Y=%.2f Z=%.2f\n", MovementInput.X, MovementInput.Y, MovementInput.Z)
38 Вызывает Out.Appendf("RotationInput: P=%.2f Y=%.2f R=%.2f\n", RotationInput.Pitch, RotationInput.Yaw, RotationInput.Roll)
```

<a id="sym-700179"></a>

## FFloorTestResult::FFloorTestResult

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 75 · function

```
FFloorTestResult::FFloorTestResult()
```

AST · строки 75–81

```
76 Инициализирует — : bBlockingHit(false) , bWalkableFloor(false) , FloorDist(0.f) , HitResult(1.f)
80 Пустое тело функции.
```

<a id="sym-700180"></a>

## FFloorTestResult::IsWalkableFloor

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 84 · function

```
bool FFloorTestResult::IsWalkableFloor() const
```

AST · строки 84–87

```
86 Возвращает bBlockingHit && bWalkableFloor
```

<a id="sym-700181"></a>

## FFloorTestResult::Clear

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 89 · function

```
void FFloorTestResult::Clear()
```

AST · строки 89–95

```
91 Записывает в bBlockingHit значение false
92 Записывает в bWalkableFloor значение false
93 Записывает в FloorDist значение 0.f
94 Вызывает HitResult.Reset(1.f, false)
```

<a id="sym-700182"></a>

## FFloorTestResult::GetDistanceToFloor

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 98 · function

```
float FFloorTestResult::GetDistanceToFloor() const
```

AST · строки 98–101

```
100 Возвращает FloorDist
```

<a id="sym-700183"></a>

## FFloorTestResult::SetFromSweep

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 103 · prototype

```
void FFloorTestResult::SetFromSweep(const FHitResult & InHit,const float InSweepFloorDist,const bool bIsWalkableFloor)
```

[Разбор связанной реализации](symbols-0700.md#sym-699920)

<a id="sym-700184"></a>

## FCharacterMotionSyncState::FCharacterMotionSyncState

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 116 · function

```
FCharacterMotionSyncState::FCharacterMotionSyncState()
```

AST · строки 116–121

```
117 Инициализирует — : MovementMode(ECharacterMovementMode::Walking) , Location(ForceInitToZero) , Velocity(ForceInitToZero) , Rotation(ForceInitToZero)
121 Пустое тело функции.
```

<a id="sym-700185"></a>

## FCharacterMotionSyncState::ShouldReconcile

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 123 · prototype

```
bool FCharacterMotionSyncState::ShouldReconcile(const FCharacterMotionSyncState & AuthorityState) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699919)

<a id="sym-700186"></a>

## FCharacterMotionSyncState::NetSerialize

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 125 · function

```
void FCharacterMotionSyncState::NetSerialize(const FNetSerializeParams & P)
```

AST · строки 125–131

```
127 Операция — P.Ar << MovementMode
128 Операция — P.Ar << Location
129 Операция — P.Ar << Velocity
130 Операция — P.Ar << Rotation
```

<a id="sym-700187"></a>

## FCharacterMotionSyncState::ToString

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 133 · function

```
void FCharacterMotionSyncState::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 133–139

```
135 Вызывает Out.Appendf("MovementMode: %u\n", uint32{EnumToUnderlyingType(MovementMode)})
136 Вызывает Out.Appendf("Loc: X=%.2f Y=%.2f Z=%.2f\n", Location.X, Location.Y, Location.Z)
137 Вызывает Out.Appendf("Vel: X=%.2f Y=%.2f Z=%.2f\n", Velocity.X, Velocity.Y, Velocity.Z)
138 Вызывает Out.Appendf("Rot: P=%.2f Y=%.2f R=%.2f\n", Rotation.Pitch, Rotation.Yaw, Rotation.Roll)
```

<a id="sym-700188"></a>

## FCharacterMotionSyncState::Interpolate

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 141 · function

```
void FCharacterMotionSyncState::Interpolate(const FCharacterMotionSyncState * From,const FCharacterMotionSyncState * To,float PCT)
```

AST · строки 141–156

```
143 Записывает в MovementMode значение To->MovementMode
145 Объявляет — static constexpr float TeleportThreshold = 1000.f * 1000.f;
146 Если (FVector::DistSquared(From->Location, To->Location) > TeleportThreshold)
148   Записывает в *this значение *To
150 Иначе
152   Записывает в Location значение FMath::Lerp(From->Location, To->Location, PCT)
153   Записывает в Velocity значение FMath::Lerp(From->Velocity, To->Velocity, PCT)
154   Записывает в Rotation значение FMath::Lerp(From->Rotation, To->Rotation, PCT)
```

<a id="sym-700189"></a>

## FCharacterMotionAuxState::ShouldReconcile

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 169 · prototype

```
bool FCharacterMotionAuxState::ShouldReconcile(const FCharacterMotionAuxState & AuthorityState) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699918)

<a id="sym-700190"></a>

## FCharacterMotionAuxState::NetSerialize

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 171 · function

```
void FCharacterMotionAuxState::NetSerialize(const FNetSerializeParams & P)
```

AST · строки 171–179

```
173 Операция — P.Ar << MaxSpeed
174 Операция — P.Ar << TurningBoost
175 Операция — P.Ar << Deceleration
176 Операция — P.Ar << Acceleration
177 Операция — P.Ar << WalkableFloorZ
178 Операция — P.Ar << FloorSweepDistance
```

<a id="sym-700191"></a>

## FCharacterMotionAuxState::ToString

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 181 · function

```
void FCharacterMotionAuxState::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 181–189

```
183 Вызывает Out.Appendf("MaxSpeed: %.2f\n", MaxSpeed)
184 Вызывает Out.Appendf("TurningBoost: %.2f\n", TurningBoost)
185 Вызывает Out.Appendf("Deceleration: %.2f\n", Deceleration)
186 Вызывает Out.Appendf("Acceleration: %.2f\n", Acceleration)
187 Вызывает Out.Appendf("WalkableFloorZ: %.3f\n", WalkableFloorZ)
188 Вызывает Out.Appendf("FloorSweepDistance: %.2f\n", FloorSweepDistance)
```

<a id="sym-700192"></a>

## FCharacterMotionAuxState::Interpolate

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 191 · function

```
void FCharacterMotionAuxState::Interpolate(const FCharacterMotionAuxState * From,const FCharacterMotionAuxState * To,float PCT)
```

AST · строки 191–201

```
195 Записывает в MaxSpeed значение FMath::Lerp(From->MaxSpeed, To->MaxSpeed, PCT)
196 Записывает в TurningBoost значение FMath::Lerp(From->TurningBoost, To->TurningBoost, PCT)
197 Записывает в Deceleration значение FMath::Lerp(From->Deceleration, To->Deceleration, PCT)
198 Записывает в Acceleration значение FMath::Lerp(From->Acceleration, To->Acceleration, PCT)
199 Записывает в WalkableFloorZ значение FMath::Lerp(From->WalkableFloorZ, To->WalkableFloorZ, PCT)
200 Записывает в FloorSweepDistance значение FMath::Lerp(From->FloorSweepDistance, To->FloorSweepDistance, PCT)
```

<a id="sym-700193"></a>

## FCharacterMotionSimulation::SimulationTick

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 211 · prototype

```
void FCharacterMotionSimulation::SimulationTick(const FNetSimTimeStep & TimeStep,const TNetSimInput<CharacterMotionStateTypes> & Input,const TNetSimOutput<CharacterMotionStateTypes> & Output)
```

[Разбор связанной реализации](symbols-0700.md#sym-699926)

Комментарий исходника

```
Main update function
```

<a id="sym-700194"></a>

## FCharacterMotionSimulation::OnBeginOverlap

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 214 · prototype

```
void FCharacterMotionSimulation::OnBeginOverlap(UPrimitiveComponent * OverlappedComp,AActor * Other,UPrimitiveComponent * OtherComp,int32 OtherBodyIndex,bool bFromSweep,const FHitResult & SweepResult)
```

[Разбор связанной реализации](symbols-0700.md#sym-699940)

Комментарий исходника

```
Callbacks
```

<a id="sym-700195"></a>

## FCharacterMotionSimulation::InvalidateCache

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 225 · prototype

```
void FCharacterMotionSimulation::InvalidateCache()
```

[Разбор связанной реализации](symbols-0700.md#sym-699925)

Комментарий исходника

```
Called at start of simulation to avoid using old cached values.
```

<a id="sym-700196"></a>

## FCharacterMotionSimulation::IsExceedingMaxSpeed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 227 · prototype

```
bool FCharacterMotionSimulation::IsExceedingMaxSpeed(const FVector & Velocity,float InMaxSpeed) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699921)

<a id="sym-700197"></a>

## FCharacterMotionSimulation::ComputeSlideVector

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 229 · prototype

```
FVector FCharacterMotionSimulation::ComputeSlideVector(const FVector & Delta,const float Time,const FVector & Normal,const FHitResult & Hit) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699922)

<a id="sym-700198"></a>

## FCharacterMotionSimulation::TwoWallAdjust

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 230 · prototype

```
void FCharacterMotionSimulation::TwoWallAdjust(FVector & OutDelta,const FHitResult & Hit,const FVector & OldHitNormal) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699923)

<a id="sym-700199"></a>

## FCharacterMotionSimulation::SlideAlongSurface

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 231 · prototype

```
float FCharacterMotionSimulation::SlideAlongSurface(const FVector & Delta,float Time,const FQuat Rotation,const FVector & Normal,FHitResult & Hit,bool bHandleImpact)
```

[Разбор связанной реализации](symbols-0700.md#sym-699924)

<a id="sym-700200"></a>

## FCharacterMotionSimulation::PerformMovement

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 235 · prototype

```
void FCharacterMotionSimulation::PerformMovement(float DeltaSeconds,const TNetSimInput<CharacterMotionStateTypes> & Input,const TNetSimOutput<CharacterMotionStateTypes> & Output,const FVector & LocalSpaceMovementInput)
```

[Разбор связанной реализации](symbols-0700.md#sym-699930)

<a id="sym-700201"></a>

## FCharacterMotionSimulation::Movement_Walking

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 237 · prototype

```
void FCharacterMotionSimulation::Movement_Walking(float DeltaSeconds,const TNetSimInput<CharacterMotionStateTypes> & Input,const TNetSimOutput<CharacterMotionStateTypes> & Output,const FVector & LocalSpaceMovementInput)
```

[Разбор связанной реализации](symbols-0700.md#sym-699931)

<a id="sym-700202"></a>

## FCharacterMotionSimulation::Movement_Falling

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 238 · prototype

```
void FCharacterMotionSimulation::Movement_Falling(float DeltaSeconds,const TNetSimInput<CharacterMotionStateTypes> & Input,const TNetSimOutput<CharacterMotionStateTypes> & Output,const FVector & LocalSpaceMovementInput)
```

[Разбор связанной реализации](symbols-0700.md#sym-699932)

<a id="sym-700203"></a>

## FCharacterMotionSimulation::SetMovementMode

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 240 · prototype

```
void FCharacterMotionSimulation::SetMovementMode(ECharacterMovementMode MovementMode,const TNetSimInput<CharacterMotionStateTypes> & Input,const TNetSimOutput<CharacterMotionStateTypes> & Output)
```

[Разбор связанной реализации](symbols-0700.md#sym-699933)

<a id="sym-700204"></a>

## FCharacterMotionSimulation::ComputeLocalRotation

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 242 · prototype

```
FRotator FCharacterMotionSimulation::ComputeLocalRotation(const FNetSimTimeStep & TimeStep,const TNetSimInput<CharacterMotionStateTypes> & Input,const TNetSimOutput<CharacterMotionStateTypes> & Output) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699927)

<a id="sym-700205"></a>

## FCharacterMotionSimulation::ComputeLocalInput

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 243 · prototype

```
FVector FCharacterMotionSimulation::ComputeLocalInput(const FNetSimTimeStep & TimeStep,const TNetSimInput<CharacterMotionStateTypes> & Input,const TNetSimOutput<CharacterMotionStateTypes> & Output) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699928)

<a id="sym-700206"></a>

## FCharacterMotionSimulation::ComputeVelocity

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 246 · prototype

```
FVector FCharacterMotionSimulation::ComputeVelocity(float DeltaSeconds,const FVector & InitialVelocity,const TNetSimInput<CharacterMotionStateTypes> & Input,const TNetSimOutput<CharacterMotionStateTypes> & Output,const FVector & LocalSpaceMovementInput) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699929)

Комментарий исходника

```
Computes a velocity based on InputVelocity and current state
```

<a id="sym-700207"></a>

## FCharacterMotionSimulation::ComputeGravity

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 247 · prototype

```
FVector FCharacterMotionSimulation::ComputeGravity(float DeltaSeconds,const TNetSimInput<CharacterMotionStateTypes> & Input,const TNetSimOutput<CharacterMotionStateTypes> & Output,const FVector & Delta) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699934)

<a id="sym-700208"></a>

## FCharacterMotionSimulation::FindFloor

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 249 · prototype

```
void FCharacterMotionSimulation::FindFloor(const TNetSimInput<CharacterMotionStateTypes> & Input,const TNetSimOutput<CharacterMotionStateTypes> & Output,const FVector & Location,FFloorTestResult & OutFloorResult) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699937)

<a id="sym-700209"></a>

## FCharacterMotionSimulation::ComputeFloorDist

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 250 · prototype

```
void FCharacterMotionSimulation::ComputeFloorDist(const TNetSimInput<CharacterMotionStateTypes> & Input,const TNetSimOutput<CharacterMotionStateTypes> & Output,const FVector & Location,FFloorTestResult & OutFloorResult,float SweepDistance) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699938)

<a id="sym-700210"></a>

## FCharacterMotionSimulation::FloorSweepTest

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 251 · prototype

```
bool FCharacterMotionSimulation::FloorSweepTest(FHitResult & OutHit,const FVector & Start,const FVector & End,ECollisionChannel TraceChannel,const struct FCollisionShape & CollisionShape,const struct FCollisionQueryParams & Params,const struct FCollisionResponseParams & ResponseParam) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699939)

<a id="sym-700211"></a>

## FCharacterMotionSimulation::IsWalkable

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 253 · prototype

```
bool FCharacterMotionSimulation::IsWalkable(const FHitResult & Hit,const TNetSimInput<CharacterMotionStateTypes> & Input,const TNetSimOutput<CharacterMotionStateTypes> & Output) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699935)

<a id="sym-700212"></a>

## FCharacterMotionSimulation::IsValidLandingSpot

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/CharacterMotionSimulation.h, строка 254 · prototype

```
bool FCharacterMotionSimulation::IsValidLandingSpot(const FVector & Location,const FHitResult & Hit,const TNetSimInput<CharacterMotionStateTypes> & Input,const TNetSimOutput<CharacterMotionStateTypes> & Output,const FVector & Delta) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699936)

<a id="sym-700213"></a>

## UFlyingMovementComponent::UFlyingMovementComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/FlyingMovementComponent.h, строка 26 · prototype

```
UFlyingMovementComponent::UFlyingMovementComponent()
```

[Разбор связанной реализации](symbols-0700.md#sym-699947)

<a id="sym-700214"></a>

## UFlyingMovementComponent::TickComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/FlyingMovementComponent.h, строка 28 · prototype

```
void UFlyingMovementComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0700.md#sym-699949)

<a id="sym-700215"></a>

## UFlyingMovementComponent::DECLARE_DELEGATE_TwoParams

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/FlyingMovementComponent.h, строка 31 · prototype

```
UFlyingMovementComponent::DECLARE_DELEGATE_TwoParams(FProduceFlyingInput,const int32,FFlyingMovementInputCmd &)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (FProduceFlyingInput,const int32,FFlyingMovementInputCmd &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-700216"></a>

## UFlyingMovementComponent::OnBeginOverlap

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/FlyingMovementComponent.h, строка 35 · prototype

```
void UFlyingMovementComponent::OnBeginOverlap(UPrimitiveComponent * OverlappedComp,AActor * Other,UPrimitiveComponent * OtherComp,int32 OtherBodyIndex,bool bFromSweep,const FHitResult & SweepResult)
```

[Разбор связанной реализации](symbols-0700.md#sym-699950)

Комментарий исходника

```
BeginOverlap has to be bound to a ufunction, so we have no choice but to bind here and forward into simulation code. Not ideal.
```

<a id="sym-700217"></a>

## UFlyingMovementComponent::ProduceInput

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/FlyingMovementComponent.h, строка 42 · prototype

```
void UFlyingMovementComponent::ProduceInput(const int32 DeltaTimeMS,FFlyingMovementInputCmd * Cmd)
```

[Разбор связанной реализации](symbols-0700.md#sym-699951)

Комментарий исходника

```
Get latest local input prior to simulation step
```

<a id="sym-700218"></a>

## UFlyingMovementComponent::RestoreFrame

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/FlyingMovementComponent.h, строка 45 · prototype

```
void UFlyingMovementComponent::RestoreFrame(const FFlyingMovementSyncState * SyncState,const FFlyingMovementAuxState * AuxState)
```

[Разбор связанной реализации](symbols-0700.md#sym-699952)

Комментарий исходника

```
Restore a previous frame prior to resimulating
```

<a id="sym-700219"></a>

## UFlyingMovementComponent::FinalizeFrame

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/FlyingMovementComponent.h, строка 48 · prototype

```
void UFlyingMovementComponent::FinalizeFrame(const FFlyingMovementSyncState * SyncState,const FFlyingMovementAuxState * AuxState)
```

[Разбор связанной реализации](symbols-0700.md#sym-699953)

Комментарий исходника

```
Take output for simulation
```

<a id="sym-700220"></a>

## UFlyingMovementComponent::InitializeSimulationState

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/FlyingMovementComponent.h, строка 51 · prototype

```
void UFlyingMovementComponent::InitializeSimulationState(FFlyingMovementSyncState * Sync,FFlyingMovementAuxState * Aux)
```

[Разбор связанной реализации](symbols-0700.md#sym-699954)

Комментарий исходника

```
Seed initial values based on component's state
```

<a id="sym-700221"></a>

## UFlyingMovementComponent::GetMaxMoveSpeed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/FlyingMovementComponent.h, строка 53 · prototype

```
float UFlyingMovementComponent::GetMaxMoveSpeed() const
```

[Разбор связанной реализации](symbols-0700.md#sym-699956)

<a id="sym-700222"></a>

## UFlyingMovementComponent::SetMaxMoveSpeed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/FlyingMovementComponent.h, строка 54 · prototype

```
void UFlyingMovementComponent::SetMaxMoveSpeed(float NewMaxMoveSpeed)
```

[Разбор связанной реализации](symbols-0700.md#sym-699957)

<a id="sym-700223"></a>

## UFlyingMovementComponent::AddMaxMoveSpeed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/FlyingMovementComponent.h, строка 55 · prototype

```
void UFlyingMovementComponent::AddMaxMoveSpeed(float AdditiveMaxMoveSpeed)
```

[Разбор связанной реализации](symbols-0700.md#sym-699959)

<a id="sym-700224"></a>

## UFlyingMovementComponent::InitializeNetworkPredictionProxy

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/FlyingMovementComponent.h, строка 60 · prototype

```
void UFlyingMovementComponent::InitializeNetworkPredictionProxy()
```

[Разбор связанной реализации](symbols-0700.md#sym-699948)

Комментарий исходника

```
Network Prediction
```

<a id="sym-700225"></a>

## UFlyingMovementComponent::InitFlyingMovementSimulation

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/FlyingMovementComponent.h, строка 64 · prototype

```
void UFlyingMovementComponent::InitFlyingMovementSimulation(FFlyingMovementSimulation * Simulation)
```

[Разбор связанной реализации](symbols-0700.md#sym-699955)

<a id="sym-700226"></a>

## UFlyingMovementComponent::GetDefaultMaxSpeed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/FlyingMovementComponent.h, строка 66 · prototype

```
float UFlyingMovementComponent::GetDefaultMaxSpeed()
```

[Разбор связанной реализации](symbols-0700.md#sym-699942)

<a id="sym-700227"></a>

## FFlyingMovementInputCmd::FFlyingMovementInputCmd

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/FlyingMovementSimulation.h, строка 23 · function

```
FFlyingMovementInputCmd::FFlyingMovementInputCmd()
```

AST · строки 23–26

```
24 Инициализирует — : RotationInput(ForceInitToZero) , MovementInput(ForceInitToZero)
26 Пустое тело функции.
```

<a id="sym-700228"></a>

## FFlyingMovementInputCmd::NetSerialize

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/FlyingMovementSimulation.h, строка 28 · function

```
void FFlyingMovementInputCmd::NetSerialize(const FNetSerializeParams & P)
```

AST · строки 28–32

```
30 Операция — P.Ar << RotationInput
31 Операция — P.Ar << MovementInput
```

<a id="sym-700229"></a>

## FFlyingMovementInputCmd::ToString

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/FlyingMovementSimulation.h, строка 34 · function

```
void FFlyingMovementInputCmd::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 34–38

```
36 Вызывает Out.Appendf("MovementInput: X=%.2f Y=%.2f Z=%.2f\n", MovementInput.X, MovementInput.Y, MovementInput.Z)
37 Вызывает Out.Appendf("RotationInput: P=%.2f Y=%.2f R=%.2f\n", RotationInput.Pitch, RotationInput.Yaw, RotationInput.Roll)
```

<a id="sym-700230"></a>

## FFlyingMovementSyncState::FFlyingMovementSyncState

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/FlyingMovementSimulation.h, строка 48 · function

```
FFlyingMovementSyncState::FFlyingMovementSyncState()
```

AST · строки 48–52

```
49 Инициализирует — : Location(ForceInitToZero) , Velocity(ForceInitToZero) , Rotation(ForceInitToZero)
52 Пустое тело функции.
```

<a id="sym-700231"></a>

## FFlyingMovementSyncState::ShouldReconcile

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/FlyingMovementSimulation.h, строка 54 · prototype

```
bool FFlyingMovementSyncState::ShouldReconcile(const FFlyingMovementSyncState & AuthorityState) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699963)

<a id="sym-700232"></a>

## FFlyingMovementSyncState::NetSerialize

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/FlyingMovementSimulation.h, строка 56 · function

```
void FFlyingMovementSyncState::NetSerialize(const FNetSerializeParams & P)
```

AST · строки 56–61

```
58 Операция — P.Ar << Location
59 Операция — P.Ar << Velocity
60 Операция — P.Ar << Rotation
```

<a id="sym-700233"></a>

## FFlyingMovementSyncState::ToString

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/FlyingMovementSimulation.h, строка 63 · function

```
void FFlyingMovementSyncState::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 63–68

```
65 Вызывает Out.Appendf("Loc: X=%.2f Y=%.2f Z=%.2f\n", Location.X, Location.Y, Location.Z)
66 Вызывает Out.Appendf("Vel: X=%.2f Y=%.2f Z=%.2f\n", Velocity.X, Velocity.Y, Velocity.Z)
67 Вызывает Out.Appendf("Rot: P=%.2f Y=%.2f R=%.2f\n", Rotation.Pitch, Rotation.Yaw, Rotation.Roll)
```

<a id="sym-700234"></a>

## FFlyingMovementSyncState::Interpolate

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/FlyingMovementSimulation.h, строка 70 · function

```
void FFlyingMovementSyncState::Interpolate(const FFlyingMovementSyncState * From,const FFlyingMovementSyncState * To,float PCT)
```

AST · строки 70–83

```
72 Объявляет — static constexpr float TeleportThreshold = 1000.f * 1000.f;
73 Если (FVector::DistSquared(From->Location, To->Location) > TeleportThreshold)
75   Записывает в *this значение *To
77 Иначе
79   Записывает в Location значение FMath::Lerp(From->Location, To->Location, PCT)
80   Записывает в Velocity значение FMath::Lerp(From->Velocity, To->Velocity, PCT)
81   Записывает в Rotation значение FMath::Lerp(From->Rotation, To->Rotation, PCT)
```

<a id="sym-700235"></a>

## FFlyingMovementAuxState::ShouldReconcile

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/FlyingMovementSimulation.h, строка 94 · prototype

```
bool FFlyingMovementAuxState::ShouldReconcile(const FFlyingMovementAuxState & AuthorityState) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699962)

<a id="sym-700236"></a>

## FFlyingMovementAuxState::NetSerialize

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/FlyingMovementSimulation.h, строка 96 · function

```
void FFlyingMovementAuxState::NetSerialize(const FNetSerializeParams & P)
```

AST · строки 96–102

```
98 Операция — P.Ar << MaxSpeed
99 Операция — P.Ar << TurningBoost
100 Операция — P.Ar << Deceleration
101 Операция — P.Ar << Acceleration
```

<a id="sym-700237"></a>

## FFlyingMovementAuxState::ToString

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/FlyingMovementSimulation.h, строка 104 · function

```
void FFlyingMovementAuxState::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 104–110

```
106 Вызывает Out.Appendf("MaxSpeed: %.2f\n", MaxSpeed)
107 Вызывает Out.Appendf("TurningBoost: %.2f\n", TurningBoost)
108 Вызывает Out.Appendf("Deceleration: %.2f\n", Deceleration)
109 Вызывает Out.Appendf("Acceleration: %.2f\n", Acceleration)
```

<a id="sym-700238"></a>

## FFlyingMovementAuxState::Interpolate

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/FlyingMovementSimulation.h, строка 112 · function

```
void FFlyingMovementAuxState::Interpolate(const FFlyingMovementAuxState * From,const FFlyingMovementAuxState * To,float PCT)
```

AST · строки 112–120

```
116 Записывает в MaxSpeed значение FMath::Lerp(From->MaxSpeed, To->MaxSpeed, PCT)
117 Записывает в TurningBoost значение FMath::Lerp(From->TurningBoost, To->TurningBoost, PCT)
118 Записывает в Deceleration значение FMath::Lerp(From->Deceleration, To->Deceleration, PCT)
119 Записывает в Acceleration значение FMath::Lerp(From->Acceleration, To->Acceleration, PCT)
```

<a id="sym-700239"></a>

## FFlyingMovementSimulation::SimulationTick

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/FlyingMovementSimulation.h, строка 130 · prototype

```
void FFlyingMovementSimulation::SimulationTick(const FNetSimTimeStep & TimeStep,const TNetSimInput<FlyingMovementStateTypes> & Input,const TNetSimOutput<FlyingMovementStateTypes> & Output)
```

[Разбор связанной реализации](symbols-0700.md#sym-699968)

Комментарий исходника

```
Main update function
```

<a id="sym-700240"></a>

## FFlyingMovementSimulation::OnBeginOverlap

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/FlyingMovementSimulation.h, строка 133 · prototype

```
void FFlyingMovementSimulation::OnBeginOverlap(UPrimitiveComponent * OverlappedComp,AActor * Other,UPrimitiveComponent * OtherComp,int32 OtherBodyIndex,bool bFromSweep,const FHitResult & SweepResult)
```

[Разбор связанной реализации](symbols-0700.md#sym-699969)

Комментарий исходника

```
Callbacks
```

<a id="sym-700241"></a>

## FFlyingMovementSimulation::SlideAlongSurface

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/FlyingMovementSimulation.h, строка 143 · prototype

```
float FFlyingMovementSimulation::SlideAlongSurface(const FVector & Delta,float Time,const FQuat Rotation,const FVector & Normal,FHitResult & Hit,bool bHandleImpact)
```

[Разбор связанной реализации](symbols-0700.md#sym-699967)

<a id="sym-700242"></a>

## FMockAbilityInputCmd::NetSerialize

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 54 · function

```
void FMockAbilityInputCmd::NetSerialize(const FNetSerializeParams & P)
```

AST · строки 54–63

```
56 Вызывает FFlyingMovementInputCmd::NetSerialize(P)
58 Операция — P.Ar << bSprintPressed
59 Операция — P.Ar << bDashPressed
60 Операция — P.Ar << bBlinkPressed
61 Операция — P.Ar << bPrimaryPressed
62 Операция — P.Ar << bSecondaryPressed
```

<a id="sym-700243"></a>

## FMockAbilityInputCmd::ToString

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 65 · function

```
void FMockAbilityInputCmd::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 65–73

```
67 Вызывает FFlyingMovementInputCmd::ToString(Out)
68 Вызывает Out.Appendf("bSprintPressed: %d\n", bSprintPressed)
69 Вызывает Out.Appendf("bDashPressed: %d\n", bDashPressed)
70 Вызывает Out.Appendf("bBlinkPressed: %d\n", bBlinkPressed)
71 Вызывает Out.Appendf("bPrimaryPressed: %d\n", bPrimaryPressed)
72 Вызывает Out.Appendf("bSecondaryPressed: %d\n", bSecondaryPressed)
```

<a id="sym-700244"></a>

## FMockAbilitySyncState::NetSerialize

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 80 · function

```
void FMockAbilitySyncState::NetSerialize(const FNetSerializeParams & P)
```

AST · строки 80–84

```
82 Вызывает FFlyingMovementSyncState::NetSerialize(P)
83 Операция — P.Ar << Stamina
```

<a id="sym-700245"></a>

## FMockAbilitySyncState::ToString

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 86 · function

```
void FMockAbilitySyncState::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 86–90

```
88 Вызывает FFlyingMovementSyncState::ToString(Out)
89 Вызывает Out.Appendf("Stamina: %.2f\n", Stamina)
```

<a id="sym-700246"></a>

## FMockAbilitySyncState::Interpolate

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 92 · function

```
void FMockAbilitySyncState::Interpolate(const FMockAbilitySyncState * From,const FMockAbilitySyncState * To,float PCT)
```

AST · строки 92–97

```
94 Вызывает FFlyingMovementSyncState::Interpolate(From, To, PCT)
96 Записывает в Stamina значение FMath::Lerp(From->Stamina, To->Stamina, PCT)
```

<a id="sym-700247"></a>

## FMockAbilitySyncState::ShouldReconcile

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 99 · prototype

```
bool FMockAbilitySyncState::ShouldReconcile(const FMockAbilitySyncState & AuthorityState) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699973)

<a id="sym-700248"></a>

## FMockAbilityAuxState::NetSerialize

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 111 · function

```
void FMockAbilityAuxState::NetSerialize(const FNetSerializeParams & P)
```

AST · строки 111–120

```
113 Вызывает FFlyingMovementAuxState::NetSerialize(P)
114 Операция — P.Ar << MaxStamina
115 Операция — P.Ar << StaminaRegenRate
116 Операция — P.Ar << DashTimeLeft
117 Операция — P.Ar << BlinkWarmupLeft
118 Операция — P.Ar << bIsSprinting
119 Операция — P.Ar << PrimaryCooldown
```

<a id="sym-700249"></a>

## FMockAbilityAuxState::ToString

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 122 · function

```
void FMockAbilityAuxState::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 122–131

```
124 Вызывает FFlyingMovementAuxState::ToString(Out)
125 Вызывает Out.Appendf("MaxStamina: %.2f\n", MaxStamina)
126 Вызывает Out.Appendf("StaminaRegenRate: %.2f\n", StaminaRegenRate)
127 Вызывает Out.Appendf("DashTimeLeft: %d\n", DashTimeLeft)
128 Вызывает Out.Appendf("BlinkWarmupLeft: %d\n", BlinkWarmupLeft)
129 Вызывает Out.Appendf("bIsSprinting: %d\n", bIsSprinting)
130 Вызывает Out.Appendf("PrimaryCooldown: %d\n", PrimaryCooldown)
```

<a id="sym-700250"></a>

## FMockAbilityAuxState::Interpolate

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 133 · function

```
void FMockAbilityAuxState::Interpolate(const FMockAbilityAuxState * From,const FMockAbilityAuxState * To,float PCT)
```

AST · строки 133–143

```
135 Вызывает FFlyingMovementAuxState::Interpolate(From, To, PCT)
137 Записывает в MaxStamina значение FMath::Lerp(From->MaxStamina, To->MaxStamina, PCT)
138 Записывает в StaminaRegenRate значение FMath::Lerp(From->StaminaRegenRate, To->StaminaRegenRate, PCT)
139 Записывает в DashTimeLeft значение FMath::Lerp(From->DashTimeLeft, To->DashTimeLeft, PCT)
140 Записывает в BlinkWarmupLeft значение FMath::Lerp(From->BlinkWarmupLeft, To->BlinkWarmupLeft, PCT)
141 Записывает в PrimaryCooldown значение FMath::Lerp(From->PrimaryCooldown, To->PrimaryCooldown, PCT)
142 Записывает в bIsSprinting значение From->bIsSprinting
```

<a id="sym-700251"></a>

## FMockAbilityAuxState::ShouldReconcile

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 145 · prototype

```
bool FMockAbilityAuxState::ShouldReconcile(const FMockAbilityAuxState & AuthorityState) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699974)

<a id="sym-700252"></a>

## FMockAbilityBlinkActivateCue::FMockAbilityBlinkActivateCue

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 155 · prototype

```
FMockAbilityBlinkActivateCue::FMockAbilityBlinkActivateCue()
```

Явное объявление · строки 155–155

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-700253"></a>

## FMockAbilityBlinkActivateCue::FMockAbilityBlinkActivateCue

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 156 · function

```
FMockAbilityBlinkActivateCue::FMockAbilityBlinkActivateCue(const FVector & InDestination,uint8 InRandomType)
```

AST · строки 156–157

```
157 Инициализирует — : Destination(InDestination), RandomType(InRandomType)
157 Пустое тело функции.
```

<a id="sym-700254"></a>

## FMockAbilityBlinkActivateCue::NETSIMCUE_BODY

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 159 · prototype

```
FMockAbilityBlinkActivateCue::NETSIMCUE_BODY()
```

[Одноимённые определения макроса](macros.md#macro-1581)

<a id="sym-700255"></a>

## FMockAbilityBlinkActivateCue::NetSerialize

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 166 · function

```
void FMockAbilityBlinkActivateCue::NetSerialize(FArchive & Ar)
```

AST · строки 166–171

```
168 Объявляет — bool b = false;
169 Вызывает Destination.NetSerialize(Ar, nullptr, b)
170 Операция — Ar << RandomType
```

<a id="sym-700256"></a>

## FMockAbilityBlinkActivateCue::NetIdentical

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 173 · function

```
bool FMockAbilityBlinkActivateCue::NetIdentical(const FMockAbilityBlinkActivateCue & Other) const
```

AST · строки 173–177

```
175 Объявляет — const float ErrorTolerance = 1.f;
176 Возвращает Destination.Equals(Other.Destination, ErrorTolerance) && RandomType == Other.RandomType
```

<a id="sym-700257"></a>

## FMockAbilityPhysicsGunFireCue::FMockAbilityPhysicsGunFireCue

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 184 · prototype

```
FMockAbilityPhysicsGunFireCue::FMockAbilityPhysicsGunFireCue()
```

Явное объявление · строки 184–184

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-700258"></a>

## FMockAbilityPhysicsGunFireCue::FMockAbilityPhysicsGunFireCue

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 185 · function

```
FMockAbilityPhysicsGunFireCue::FMockAbilityPhysicsGunFireCue(const FVector & InStart,const FVector & InEnd,bool bInHasCooldown,TArray<FVector_NetQuantize100> && InHitLocations)
```

AST · строки 185–186

```
186 Инициализирует — : Start(InStart), End(InEnd), bHasCooldown(bInHasCooldown), HitLocations(InHitLocations)
186 Пустое тело функции.
```

<a id="sym-700259"></a>

## FMockAbilityPhysicsGunFireCue::NETSIMCUE_BODY

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 188 · prototype

```
FMockAbilityPhysicsGunFireCue::NETSIMCUE_BODY()
```

[Одноимённые определения макроса](macros.md#macro-1581)

<a id="sym-700260"></a>

## FMockAbilityPhysicsGunFireCue::NetSerialize

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 198 · function

```
void FMockAbilityPhysicsGunFireCue::NetSerialize(FArchive & Ar)
```

AST · строки 198–228

```
200 Объявляет — static constexpr int32 MaxItems = 3;
202 Объявляет — bool b = false;
203 Вызывает Start.NetSerialize(Ar, nullptr, b)
204 Вызывает End.NetSerialize(Ar, nullptr, b)
205 Операция — Ar << bHasCooldown
207 Если (Ar.IsSaving())
209   Объявляет — uint8 Num = FMath::Min(MaxItems, HitLocations.Num());
210   Операция — Ar << Num
212   Цикл — for (int32 i=0; i < Num; ++i)
214     Вызывает HitLocations[i].NetSerialize(Ar, nullptr, b)
217 Иначе
219   Объявляет — uint8 Num = 0;
220   Операция — Ar << Num
221   Записывает в Num значение FMath::Min<uint8>(Num, MaxItems)
222   Вызывает HitLocations.SetNum(Num)
223   Цикл — for (int32 i=0; i < Num; ++i)
225     Вызывает HitLocations[i].NetSerialize(Ar, nullptr, b)
```

<a id="sym-700261"></a>

## FMockAbilityPhysicsGunFireCue::NetIdentical

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 230 · function

```
bool FMockAbilityPhysicsGunFireCue::NetIdentical(const FMockAbilityPhysicsGunFireCue & Other) const
```

AST · строки 230–234

```
232 Объявляет — const float ErrorTolerance = 1.f;
233 Возвращает Start.Equals(Other.Start, ErrorTolerance) && End.Equals(Other.End, ErrorTolerance)
```

<a id="sym-700262"></a>

## FMockAbilityBlinkCue::FMockAbilityBlinkCue

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 245 · function

```
FMockAbilityBlinkCue::FMockAbilityBlinkCue()
```

Передаёт управление UE_CLOGF с аргументами LOG_BLINK_CUE, LogNetworkPrediction, Warning, "  Default Constructor 0x%llX", this. Сам вызов записан как отдельная инструкция.

AST · строки 245–248

```
247 Вызывает UE_CLOGF(LOG_BLINK_CUE, LogNetworkPrediction, Warning, "  Default Constructor 0x%llX", this)
```

<a id="sym-700263"></a>

## FMockAbilityBlinkCue::FMockAbilityBlinkCue

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 250 · function

```
FMockAbilityBlinkCue::FMockAbilityBlinkCue(const FVector & Start,const FVector & Stop)
```

AST · строки 250–253

```
250 Инициализирует — : StartLocation(Start), StopLocation(Stop)
252 Вызывает UE_CLOGF(LOG_BLINK_CUE, LogNetworkPrediction, Warning, "  Custom Constructor 0x%llX", this)
```

<a id="sym-700264"></a>

## FMockAbilityBlinkCue::~FMockAbilityBlinkCue

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 255 · function

```
FMockAbilityBlinkCue::~FMockAbilityBlinkCue()
```

Передаёт управление UE_CLOGF с аргументами LOG_BLINK_CUE, LogNetworkPrediction, Warning, "  Destructor 0x%llX", this. Сам вызов записан как отдельная инструкция.

AST · строки 255–258

```
257 Вызывает UE_CLOGF(LOG_BLINK_CUE, LogNetworkPrediction, Warning, "  Destructor 0x%llX", this)
```

<a id="sym-700265"></a>

## FMockAbilityBlinkCue::FMockAbilityBlinkCue

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 260 · function

```
FMockAbilityBlinkCue::FMockAbilityBlinkCue(FMockAbilityBlinkCue && Other)
```

AST · строки 260–264

```
261 Инициализирует — : StartLocation(MoveTemp(Other.StartLocation)), StopLocation(Other.StopLocation)
263 Вызывает UE_CLOGF(LOG_BLINK_CUE, LogNetworkPrediction, Warning, "  Move Constructor 0x%llX (Other: 0x%llX)", this, &Other)
```

<a id="sym-700266"></a>

## FMockAbilityBlinkCue::operator =

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 266 · function

```
FMockAbilityBlinkCue & FMockAbilityBlinkCue::operator =(FMockAbilityBlinkCue && Other)
```

Границы Ctags · строки 266–272

```
268 Вызывает UE_CLOGF(LOG_BLINK_CUE, LogNetworkPrediction, Warning, "  Move assignment 0x%llX (Other: 0x%llX)", this, &Other)
269 Записывает в StartLocation значение MoveTemp(Other.StartLocation)
270 Записывает в StopLocation значение MoveTemp(Other.StopLocation)
271 Возвращает *this
```

<a id="sym-700267"></a>

## FMockAbilityBlinkCue::FMockAbilityBlinkCue

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 274 · prototype

```
FMockAbilityBlinkCue::FMockAbilityBlinkCue(const FMockAbilityBlinkCue & Other)
```

Явное объявление · строки 274–274

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-700268"></a>

## FMockAbilityBlinkCue::operator =

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 275 · prototype

```
FMockAbilityBlinkCue & FMockAbilityBlinkCue::operator =(const FMockAbilityBlinkCue & Other)
```

Явное объявление · строки 275–275

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-700269"></a>

## FMockAbilityBlinkCue::NETSIMCUE_BODY

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 277 · prototype

```
FMockAbilityBlinkCue::NETSIMCUE_BODY()
```

[Одноимённые определения макроса](macros.md#macro-1581)

<a id="sym-700270"></a>

## FMockAbilityBlinkCue::NetSerialize

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 284 · function

```
void FMockAbilityBlinkCue::NetSerialize(FArchive & Ar)
```

AST · строки 284–289

```
286 Объявляет — bool b = false;
287 Вызывает StartLocation.NetSerialize(Ar, nullptr, b)
288 Вызывает StopLocation.NetSerialize(Ar, nullptr, b)
```

<a id="sym-700271"></a>

## FMockAbilityBlinkCue::NetIdentical

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 292 · function

```
bool FMockAbilityBlinkCue::NetIdentical(const FMockAbilityBlinkCue & Other) const
```

AST · строки 292–296

```
294 Объявляет — const float ErrorTolerance = 1.f;
295 Возвращает StartLocation.Equals(Other.StartLocation, ErrorTolerance) && StopLocation.Equals(Other.StopLocation, ErrorTolerance)
```

<a id="sym-700272"></a>

## DECLARE_BLINKCUE_SUBTYPE

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 312 · prototype

```
DECLARE_BLINKCUE_SUBTYPE(FMockAbilityBlinkCue_Weak,NetSimCueTraits::Weak)
```

[Одноимённые определения макроса](macros.md#macro-242)

<a id="sym-700273"></a>

## DECLARE_BLINKCUE_SUBTYPE

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 313 · prototype

```
DECLARE_BLINKCUE_SUBTYPE(FMockAbilityBlinkCue_ReplicatedNonPredicted,NetSimCueTraits::ReplicatedNonPredicted)
```

[Одноимённые определения макроса](macros.md#macro-242)

<a id="sym-700274"></a>

## DECLARE_BLINKCUE_SUBTYPE

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 314 · prototype

```
DECLARE_BLINKCUE_SUBTYPE(FMockAbilityBlinkCue_ReplicatedXOrPredicted,NetSimCueTraits::ReplicatedXOrPredicted)
```

[Одноимённые определения макроса](macros.md#macro-242)

<a id="sym-700275"></a>

## DECLARE_BLINKCUE_SUBTYPE

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 315 · prototype

```
DECLARE_BLINKCUE_SUBTYPE(FMockAbilityBlinkCue_Strong,NetSimCueTraits::Strong)
```

[Одноимённые определения макроса](macros.md#macro-242)

<a id="sym-700276"></a>

## FMockAbilityCueSet::RegisterNetSimCueTypes

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 321 · function

```
void FMockAbilityCueSet::RegisterNetSimCueTypes(TDispatchTable & DispatchTable)
```

AST · строки 321–332

```
323 Вызывает DispatchTable.template RegisterType<FMockAbilityBlinkActivateCue>()
324 Вызывает DispatchTable.template RegisterType<FMockAbilityBlinkCue>()
325 Вызывает DispatchTable.template RegisterType<FMockAbilityPhysicsGunFireCue>()
328 Вызывает DispatchTable.template RegisterType<FMockAbilityBlinkCue_Weak>()
329 Вызывает DispatchTable.template RegisterType<FMockAbilityBlinkCue_ReplicatedNonPredicted>()
330 Вызывает DispatchTable.template RegisterType<FMockAbilityBlinkCue_ReplicatedXOrPredicted>()
331 Вызывает DispatchTable.template RegisterType<FMockAbilityBlinkCue_Strong>()
```

<a id="sym-700277"></a>

## FMockAbilitySimulation::SimulationTick

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 346 · prototype

```
void FMockAbilitySimulation::SimulationTick(const FNetSimTimeStep & TimeStep,const TNetSimInput<TMockAbilityBufferTypes> & Input,const TNetSimOutput<TMockAbilityBufferTypes> & Output)
```

[Разбор связанной реализации](symbols-0700.md#sym-699977)

Комментарий исходника

```
Main update function
```

<a id="sym-700278"></a>

## UMockFlyingAbilityComponent::UMockFlyingAbilityComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 360 · prototype

```
UMockFlyingAbilityComponent::UMockFlyingAbilityComponent()
```

[Разбор связанной реализации](symbols-0700.md#sym-699979)

<a id="sym-700279"></a>

## UMockFlyingAbilityComponent::DECLARE_DELEGATE_TwoParams

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 362 · prototype

```
UMockFlyingAbilityComponent::DECLARE_DELEGATE_TwoParams(FProduceMockAbilityInput,const int32,FMockAbilityInputCmd &)
```

Явное объявление · строки 362–362

```
Объявляет одноадресный делегат. Аргументы объявления — (FProduceMockAbilityInput,const int32,FMockAbilityInputCmd &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-700280"></a>

## UMockFlyingAbilityComponent::ProduceInput

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 365 · prototype

```
void UMockFlyingAbilityComponent::ProduceInput(const int32 SimTimeMS,FMockAbilityInputCmd * Cmd)
```

[Разбор связанной реализации](symbols-0700.md#sym-699983)

<a id="sym-700281"></a>

## UMockFlyingAbilityComponent::FinalizeFrame

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 366 · prototype

```
void UMockFlyingAbilityComponent::FinalizeFrame(const FMockAbilitySyncState * SyncState,const FMockAbilityAuxState * AuxState)
```

[Разбор связанной реализации](symbols-0700.md#sym-699984)

<a id="sym-700282"></a>

## UMockFlyingAbilityComponent::InitializeSimulationState

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 367 · prototype

```
void UMockFlyingAbilityComponent::InitializeSimulationState(FMockAbilitySyncState * SyncState,FMockAbilityAuxState * AuxState)
```

[Разбор связанной реализации](symbols-0700.md#sym-699982)

<a id="sym-700283"></a>

## UMockFlyingAbilityComponent::HandleCue

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 370 · prototype

```
void UMockFlyingAbilityComponent::HandleCue(const FMockAbilityBlinkActivateCue & BlinkCue,const FNetSimCueSystemParamemters & SystemParameters)
```

[Разбор связанной реализации](symbols-0700.md#sym-699988)

Комментарий исходника

```
NetSimCues
```

<a id="sym-700284"></a>

## UMockFlyingAbilityComponent::HandleCue

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 371 · prototype

```
void UMockFlyingAbilityComponent::HandleCue(const FMockAbilityBlinkCue & BlinkCue,const FNetSimCueSystemParamemters & SystemParameters)
```

[Разбор связанной реализации](symbols-0700.md#sym-699990)

<a id="sym-700285"></a>

## UMockFlyingAbilityComponent::HandleCue

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 372 · prototype

```
void UMockFlyingAbilityComponent::HandleCue(const FMockAbilityPhysicsGunFireCue & FireCue,const FNetSimCueSystemParamemters & SystemParameters)
```

[Разбор связанной реализации](symbols-0700.md#sym-699992)

<a id="sym-700286"></a>

## UMockFlyingAbilityComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 384 · prototype

```
UMockFlyingAbilityComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FMockAbilityNotifyStateChange,bool,bNewStateValue)
```

Явное объявление · строки 384–384

```
Объявляет многоадресный делегат. Аргументы объявления — (FMockAbilityNotifyStateChange,bool,bNewStateValue). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-700287"></a>

## UMockFlyingAbilityComponent::IsSprinting

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 400 · function

```
bool UMockFlyingAbilityComponent::IsSprinting() const
```

AST · строки 400–400

```
400 Возвращает bIsSprinting
```

<a id="sym-700288"></a>

## UMockFlyingAbilityComponent::IsDashing

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 404 · function

```
bool UMockFlyingAbilityComponent::IsDashing() const
```

AST · строки 404–404

```
404 Возвращает bIsDashing
```

<a id="sym-700289"></a>

## UMockFlyingAbilityComponent::IsBlinking

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 408 · function

```
bool UMockFlyingAbilityComponent::IsBlinking() const
```

AST · строки 408–408

```
408 Возвращает bIsBlinking
```

<a id="sym-700290"></a>

## UMockFlyingAbilityComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 411 · prototype

```
UMockFlyingAbilityComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FMockAbilityBlinkCueEvent,FVector,DestinationLocation,int32,RandomValue,float,ElapsedTimeSeconds)
```

Явное объявление · строки 411–411

```
Объявляет многоадресный делегат. Аргументы объявления — (FMockAbilityBlinkCueEvent,FVector,DestinationLocation,int32,RandomValue,float,ElapsedTimeSeconds). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-700291"></a>

## UMockFlyingAbilityComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 415 · prototype

```
UMockFlyingAbilityComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE(FMockAbilityBlinkCueRollback)
```

Явное объявление · строки 415–415

```
Объявляет многоадресный делегат. Аргументы объявления — (FMockAbilityBlinkCueRollback). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-700292"></a>

## UMockFlyingAbilityComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_FiveParams

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 419 · prototype

```
UMockFlyingAbilityComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_FiveParams(FMockAbilityPhysicsGunFireEvent,FVector,Start,FVector,End,bool,bHasCooldown,const TArray<FVector_NetQuantize100> &,HitLocations,float,ElapsedTimeSeconds)
```

Явное объявление · строки 419–419

```
Объявляет многоадресный делегат. Аргументы объявления — (FMockAbilityPhysicsGunFireEvent,FVector,Start,FVector,End,bool,bHasCooldown,const TArray<FVector_NetQuantize100> &,HitLocations,float,ElapsedTimeSeconds). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:89  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name, Param5Type Param5Name))
```

<a id="sym-700293"></a>

## UMockFlyingAbilityComponent::GetBlinkWarmupTimeSeconds

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 424 · prototype

```
float UMockFlyingAbilityComponent::GetBlinkWarmupTimeSeconds() const
```

[Разбор связанной реализации](symbols-0700.md#sym-699985)

<a id="sym-700294"></a>

## UMockFlyingAbilityComponent::GetStamina

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 427 · prototype

```
float UMockFlyingAbilityComponent::GetStamina() const
```

[Разбор связанной реализации](symbols-0700.md#sym-699986)

<a id="sym-700295"></a>

## UMockFlyingAbilityComponent::GetMaxStamina

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 430 · prototype

```
float UMockFlyingAbilityComponent::GetMaxStamina() const
```

[Разбор связанной реализации](symbols-0700.md#sym-699987)

<a id="sym-700296"></a>

## UMockFlyingAbilityComponent::InitializeNetworkPredictionProxy

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 435 · prototype

```
void UMockFlyingAbilityComponent::InitializeNetworkPredictionProxy()
```

[Разбор связанной реализации](symbols-0700.md#sym-699980)

Комментарий исходника

```
Network Prediction
```

<a id="sym-700297"></a>

## UMockFlyingAbilityComponent::InitMockAbilitySimulation

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockAbilitySimulation.h, строка 440 · prototype

```
void UMockFlyingAbilityComponent::InitMockAbilitySimulation(FMockAbilitySimulation * Simulation)
```

[Разбор связанной реализации](symbols-0700.md#sym-699981)

<a id="sym-700298"></a>

## FMockCharacterAbilityInputCmd::NetSerialize

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockCharacterAbilitySimulation.h, строка 28 · function

```
void FMockCharacterAbilityInputCmd::NetSerialize(const FNetSerializeParams & P)
```

AST · строки 28–38

```
30 Вызывает FCharacterMotionInputCmd::NetSerialize(P)
32 Операция — P.Ar << bSprintPressed
33 Операция — P.Ar << bDashPressed
34 Операция — P.Ar << bBlinkPressed
35 Операция — P.Ar << bJumpPressed
36 Операция — P.Ar << bPrimaryPressed
37 Операция — P.Ar << bSecondaryPressed
```

<a id="sym-700299"></a>

## FMockCharacterAbilityInputCmd::ToString

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockCharacterAbilitySimulation.h, строка 40 · function

```
void FMockCharacterAbilityInputCmd::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 40–49

```
42 Вызывает FCharacterMotionInputCmd::ToString(Out)
43 Вызывает Out.Appendf("bSprintPressed: %d\n", bSprintPressed)
44 Вызывает Out.Appendf("bDashPressed: %d\n", bDashPressed)
45 Вызывает Out.Appendf("bBlinkPressed: %d\n", bBlinkPressed)
46 Вызывает Out.Appendf("bJumpPressed: %d\n", bJumpPressed)
47 Вызывает Out.Appendf("bPrimaryPressed: %d\n", bPrimaryPressed)
48 Вызывает Out.Appendf("bSecondaryPressed: %d\n", bSecondaryPressed)
```

<a id="sym-700300"></a>

## FMockCharacterAbilitySyncState::NetSerialize

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockCharacterAbilitySimulation.h, строка 57 · function

```
void FMockCharacterAbilitySyncState::NetSerialize(const FNetSerializeParams & P)
```

AST · строки 57–61

```
59 Вызывает FCharacterMotionSyncState::NetSerialize(P)
60 Операция — P.Ar << Stamina
```

<a id="sym-700301"></a>

## FMockCharacterAbilitySyncState::ToString

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockCharacterAbilitySimulation.h, строка 63 · function

```
void FMockCharacterAbilitySyncState::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 63–67

```
65 Вызывает FCharacterMotionSyncState::ToString(Out)
66 Вызывает Out.Appendf("Stamina: %.2f\n", Stamina)
```

<a id="sym-700302"></a>

## FMockCharacterAbilitySyncState::Interpolate

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockCharacterAbilitySimulation.h, строка 69 · function

```
void FMockCharacterAbilitySyncState::Interpolate(const FMockCharacterAbilitySyncState * From,const FMockCharacterAbilitySyncState * To,float PCT)
```

AST · строки 69–74

```
71 Вызывает FCharacterMotionSyncState::Interpolate(From, To, PCT)
73 Записывает в Stamina значение FMath::Lerp(From->Stamina, To->Stamina, PCT)
```

<a id="sym-700303"></a>

## FMockCharacterAbilitySyncState::ShouldReconcile

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockCharacterAbilitySimulation.h, строка 76 · prototype

```
bool FMockCharacterAbilitySyncState::ShouldReconcile(const FMockCharacterAbilitySyncState & AuthorityState) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699997)

<a id="sym-700304"></a>

## FMockCharacterAbilityAuxState::NetSerialize

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockCharacterAbilitySimulation.h, строка 89 · function

```
void FMockCharacterAbilityAuxState::NetSerialize(const FNetSerializeParams & P)
```

AST · строки 89–99

```
91 Вызывает FCharacterMotionAuxState::NetSerialize(P)
92 Операция — P.Ar << MaxStamina
93 Операция — P.Ar << StaminaRegenRate
94 Операция — P.Ar << DashTimeLeft
95 Операция — P.Ar << BlinkWarmupLeft
96 Операция — P.Ar << bIsSprinting
97 Операция — P.Ar << bIsJumping
98 Операция — P.Ar << PrimaryCooldown
```

<a id="sym-700305"></a>

## FMockCharacterAbilityAuxState::ToString

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockCharacterAbilitySimulation.h, строка 101 · function

```
void FMockCharacterAbilityAuxState::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 101–111

```
103 Вызывает FCharacterMotionAuxState::ToString(Out)
104 Вызывает Out.Appendf("MaxStamina: %.2f\n", MaxStamina)
105 Вызывает Out.Appendf("StaminaRegenRate: %.2f\n", StaminaRegenRate)
106 Вызывает Out.Appendf("DashTimeLeft: %d\n", DashTimeLeft)
107 Вызывает Out.Appendf("BlinkWarmupLeft: %d\n", BlinkWarmupLeft)
108 Вызывает Out.Appendf("bIsSprinting: %d\n", bIsSprinting)
109 Вызывает Out.Appendf("bIsJumping: %d\n", bIsJumping)
110 Вызывает Out.Appendf("PrimaryCooldown: %d\n", PrimaryCooldown)
```

<a id="sym-700306"></a>

## FMockCharacterAbilityAuxState::Interpolate

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockCharacterAbilitySimulation.h, строка 113 · function

```
void FMockCharacterAbilityAuxState::Interpolate(const FMockCharacterAbilityAuxState * From,const FMockCharacterAbilityAuxState * To,float PCT)
```

AST · строки 113–124

```
115 Вызывает FCharacterMotionAuxState::Interpolate(From, To, PCT)
117 Записывает в MaxStamina значение FMath::Lerp(From->MaxStamina, To->MaxStamina, PCT)
118 Записывает в StaminaRegenRate значение FMath::Lerp(From->StaminaRegenRate, To->StaminaRegenRate, PCT)
119 Записывает в DashTimeLeft значение FMath::Lerp(From->DashTimeLeft, To->DashTimeLeft, PCT)
120 Записывает в BlinkWarmupLeft значение FMath::Lerp(From->BlinkWarmupLeft, To->BlinkWarmupLeft, PCT)
121 Записывает в PrimaryCooldown значение FMath::Lerp(From->PrimaryCooldown, To->PrimaryCooldown, PCT)
122 Записывает в bIsSprinting значение From->bIsSprinting
123 Записывает в bIsJumping значение From->bIsJumping
```

<a id="sym-700307"></a>

## FMockCharacterAbilityAuxState::ShouldReconcile

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockCharacterAbilitySimulation.h, строка 126 · prototype

```
bool FMockCharacterAbilityAuxState::ShouldReconcile(const FMockCharacterAbilityAuxState & AuthorityState) const
```

[Разбор связанной реализации](symbols-0700.md#sym-699998)

<a id="sym-700308"></a>

## FMockCharacterAbilitySimulation::SimulationTick

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockCharacterAbilitySimulation.h, строка 144 · prototype

```
void FMockCharacterAbilitySimulation::SimulationTick(const FNetSimTimeStep & TimeStep,const TNetSimInput<TMockCharacterAbilityBufferTypes> & Input,const TNetSimOutput<TMockCharacterAbilityBufferTypes> & Output)
```

[Разбор связанной реализации](symbols-0701.md#sym-700009)

Комментарий исходника

```
Main update function
```

<a id="sym-700309"></a>

## UMockCharacterAbilityComponent::UMockCharacterAbilityComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockCharacterAbilitySimulation.h, строка 161 · prototype

```
UMockCharacterAbilityComponent::UMockCharacterAbilityComponent()
```

[Разбор связанной реализации](symbols-0700.md#sym-700000)

<a id="sym-700310"></a>

## UMockCharacterAbilityComponent::DECLARE_DELEGATE_TwoParams

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockCharacterAbilitySimulation.h, строка 163 · prototype

```
UMockCharacterAbilityComponent::DECLARE_DELEGATE_TwoParams(FProduceMockCharacterAbilityInput,const int32,FMockCharacterAbilityInputCmd &)
```

Явное объявление · строки 163–163

```
Объявляет одноадресный делегат. Аргументы объявления — (FProduceMockCharacterAbilityInput,const int32,FMockCharacterAbilityInputCmd &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-700311"></a>

## UMockCharacterAbilityComponent::ProduceInput

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockCharacterAbilitySimulation.h, строка 166 · prototype

```
void UMockCharacterAbilityComponent::ProduceInput(const int32 SimTimeMS,FMockCharacterAbilityInputCmd * Cmd)
```

[Разбор связанной реализации](symbols-0701.md#sym-700004)

<a id="sym-700312"></a>

## UMockCharacterAbilityComponent::FinalizeFrame

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockCharacterAbilitySimulation.h, строка 167 · prototype

```
void UMockCharacterAbilityComponent::FinalizeFrame(const FMockCharacterAbilitySyncState * SyncState,const FMockCharacterAbilityAuxState * AuxState)
```

[Разбор связанной реализации](symbols-0701.md#sym-700005)

<a id="sym-700313"></a>

## UMockCharacterAbilityComponent::InitializeSimulationState

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockCharacterAbilitySimulation.h, строка 168 · prototype

```
void UMockCharacterAbilityComponent::InitializeSimulationState(FMockCharacterAbilitySyncState * SyncState,FMockCharacterAbilityAuxState * AuxState)
```

[Разбор связанной реализации](symbols-0701.md#sym-700003)

<a id="sym-700314"></a>

## UMockCharacterAbilityComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockCharacterAbilitySimulation.h, строка 187 · prototype

```
UMockCharacterAbilityComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FMockCharacterAbilityNotifyStateChange,bool,bNewStateValue)
```

Явное объявление · строки 187–187

```
Объявляет многоадресный делегат. Аргументы объявления — (FMockCharacterAbilityNotifyStateChange,bool,bNewStateValue). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-700315"></a>

## UMockCharacterAbilityComponent::IsSprinting

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockCharacterAbilitySimulation.h, строка 207 · function

```
bool UMockCharacterAbilityComponent::IsSprinting() const
```

AST · строки 207–207

```
207 Возвращает bIsSprinting
```

<a id="sym-700316"></a>

## UMockCharacterAbilityComponent::IsDashing

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockCharacterAbilitySimulation.h, строка 211 · function

```
bool UMockCharacterAbilityComponent::IsDashing() const
```

AST · строки 211–211

```
211 Возвращает bIsDashing
```

<a id="sym-700317"></a>

## UMockCharacterAbilityComponent::IsBlinking

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockCharacterAbilitySimulation.h, строка 215 · function

```
bool UMockCharacterAbilityComponent::IsBlinking() const
```

AST · строки 215–215

```
215 Возвращает bIsBlinking
```

<a id="sym-700318"></a>

## UMockCharacterAbilityComponent::IsJumping

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockCharacterAbilitySimulation.h, строка 219 · function

```
bool UMockCharacterAbilityComponent::IsJumping() const
```

AST · строки 219–219

```
219 Возвращает bIsJumping
```

<a id="sym-700319"></a>

## UMockCharacterAbilityComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockCharacterAbilitySimulation.h, строка 222 · prototype

```
UMockCharacterAbilityComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FMockCharacterAbilityBlinkCueEvent,FVector,DestinationLocation,int32,RandomValue,float,ElapsedTimeSeconds)
```

Явное объявление · строки 222–222

```
Объявляет многоадресный делегат. Аргументы объявления — (FMockCharacterAbilityBlinkCueEvent,FVector,DestinationLocation,int32,RandomValue,float,ElapsedTimeSeconds). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-700320"></a>

## UMockCharacterAbilityComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockCharacterAbilitySimulation.h, строка 226 · prototype

```
UMockCharacterAbilityComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE(FMockCharacterAbilityBlinkCueRollback)
```

Явное объявление · строки 226–226

```
Объявляет многоадресный делегат. Аргументы объявления — (FMockCharacterAbilityBlinkCueRollback). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-700321"></a>

## UMockCharacterAbilityComponent::GetBlinkWarmupTimeSeconds

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockCharacterAbilitySimulation.h, строка 231 · prototype

```
float UMockCharacterAbilityComponent::GetBlinkWarmupTimeSeconds() const
```

[Разбор связанной реализации](symbols-0701.md#sym-700006)

<a id="sym-700322"></a>

## UMockCharacterAbilityComponent::GetStamina

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockCharacterAbilitySimulation.h, строка 234 · prototype

```
float UMockCharacterAbilityComponent::GetStamina() const
```

[Разбор связанной реализации](symbols-0701.md#sym-700007)

<a id="sym-700323"></a>

## UMockCharacterAbilityComponent::GetMaxStamina

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockCharacterAbilitySimulation.h, строка 237 · prototype

```
float UMockCharacterAbilityComponent::GetMaxStamina() const
```

[Разбор связанной реализации](symbols-0701.md#sym-700008)

<a id="sym-700324"></a>

## UMockCharacterAbilityComponent::InitializeNetworkPredictionProxy

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockCharacterAbilitySimulation.h, строка 242 · prototype

```
void UMockCharacterAbilityComponent::InitializeNetworkPredictionProxy()
```

[Разбор связанной реализации](symbols-0701.md#sym-700001)

Комментарий исходника

```
Network Prediction
```

<a id="sym-700325"></a>

## UMockCharacterAbilityComponent::InitMockCharacterAbilitySimulation

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockCharacterAbilitySimulation.h, строка 247 · prototype

```
void UMockCharacterAbilityComponent::InitMockCharacterAbilitySimulation(FMockCharacterAbilitySimulation * Simulation)
```

[Разбор связанной реализации](symbols-0701.md#sym-700002)

<a id="sym-700326"></a>

## FMockInputCmd::NetSerialize

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockNetworkSimulation.h, строка 69 · function

```
void FMockInputCmd::NetSerialize(const FNetSerializeParams & P)
```

AST · строки 69–72

```
71 Операция — P.Ar << InputValue
```

<a id="sym-700327"></a>

## FMockInputCmd::ToString

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockNetworkSimulation.h, строка 74 · function

```
void FMockInputCmd::ToString(FAnsiStringBuilderBase & Out) const
```

Передаёт управление Out.Appendf с аргументами "InputValue: %.4f\n", InputValue. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает Out.Appendf("InputValue: %.4f\n", InputValue)
```

<a id="sym-700328"></a>

## FMockSyncState::NetSerialize

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockNetworkSimulation.h, строка 84 · function

```
void FMockSyncState::NetSerialize(const FNetSerializeParams & P)
```

AST · строки 84–87

```
86 Операция — P.Ar << Total
```

<a id="sym-700329"></a>

## FMockSyncState::ShouldReconcile

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockNetworkSimulation.h, строка 90 · function

```
bool FMockSyncState::ShouldReconcile(const FMockSyncState & AuthorityState) const
```

AST · строки 90–94

```
92 Вызывает UE_NP_TRACE_RECONCILE(FMath::Abs<float>(Total - AuthorityState.Total) > SMALL_NUMBER, "Total:")
93 Возвращает false
```

<a id="sym-700330"></a>

## FMockSyncState::ToString

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockNetworkSimulation.h, строка 96 · function

```
void FMockSyncState::ToString(FAnsiStringBuilderBase & Out) const
```

Передаёт управление Out.Appendf с аргументами "Total: %.4f\n", Total. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает Out.Appendf("Total: %.4f\n", Total)
```

<a id="sym-700331"></a>

## FMockSyncState::Interpolate

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockNetworkSimulation.h, строка 101 · function

```
void FMockSyncState::Interpolate(const FMockSyncState * From,const FMockSyncState * To,float PCT)
```

AST · строки 101–104

```
103 Записывает в Total значение FMath::Lerp(From->Total, To->Total, PCT)
```

<a id="sym-700332"></a>

## FMockAuxState::NetSerialize

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockNetworkSimulation.h, строка 112 · function

```
void FMockAuxState::NetSerialize(const FNetSerializeParams & P)
```

AST · строки 112–115

```
114 Операция — P.Ar << Multiplier
```

<a id="sym-700333"></a>

## FMockAuxState::ShouldReconcile

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockNetworkSimulation.h, строка 117 · function

```
bool FMockAuxState::ShouldReconcile(const FMockAuxState & Authority) const
```

AST · строки 117–121

```
119 Вызывает UE_NP_TRACE_RECONCILE(Multiplier != Authority.Multiplier, "Multiplier:")
120 Возвращает false
```

<a id="sym-700334"></a>

## FMockAuxState::ToString

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockNetworkSimulation.h, строка 123 · function

```
void FMockAuxState::ToString(FAnsiStringBuilderBase & Out) const
```

Передаёт управление Out.Appendf с аргументами "Multiplier: %.4f\n", Multiplier. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает Out.Appendf("Multiplier: %.4f\n", Multiplier)
```

<a id="sym-700335"></a>

## FMockAuxState::Interpolate

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockNetworkSimulation.h, строка 128 · function

```
void FMockAuxState::Interpolate(const FMockAuxState * From,const FMockAuxState * To,float PCT)
```

AST · строки 128–131

```
130 Записывает в Multiplier значение FMath::Lerp(From->Multiplier, To->Multiplier, PCT)
```

<a id="sym-700336"></a>

## FMockCue::FMockCue

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockNetworkSimulation.h, строка 141 · prototype

```
FMockCue::FMockCue()
```

Явное объявление · строки 141–141

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-700337"></a>

## FMockCue::FMockCue

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockNetworkSimulation.h, строка 142 · function

```
FMockCue::FMockCue(int32 InRand)
```

AST · строки 142–143

```
143 Инициализирует — : RandomData(InRand)
143 Пустое тело функции.
```

<a id="sym-700338"></a>

## FMockCue::NETSIMCUE_BODY

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockNetworkSimulation.h, строка 145 · prototype

```
FMockCue::NETSIMCUE_BODY()
```

[Одноимённые определения макроса](macros.md#macro-1581)

<a id="sym-700339"></a>

## FMockCueSet::RegisterNetSimCueTypes

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockNetworkSimulation.h, строка 153 · function

```
void FMockCueSet::RegisterNetSimCueTypes(TDispatchTable & DispatchTable)
```

AST · строки 153–156

```
155 Вызывает DispatchTable.template RegisterType<FMockCue>()
```

<a id="sym-700340"></a>

## FMockNetworkSimulation::SimulationTick

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockNetworkSimulation.h, строка 172 · prototype

```
void FMockNetworkSimulation::SimulationTick(const FNetSimTimeStep & TimeStep,const TNetSimInput<TMockNetworkSimulationBufferTypes> & Input,const TNetSimOutput<TMockNetworkSimulationBufferTypes> & Output)
```

[Разбор связанной реализации](symbols-0701.md#sym-700016)

Комментарий исходника

```
Main update function
```

<a id="sym-700341"></a>

## UMockNetworkSimulationComponent::UMockNetworkSimulationComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockNetworkSimulation.h, строка 186 · prototype

```
UMockNetworkSimulationComponent::UMockNetworkSimulationComponent()
```

[Разбор связанной реализации](symbols-0701.md#sym-700017)

<a id="sym-700342"></a>

## UMockNetworkSimulationComponent::TickComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockNetworkSimulation.h, строка 188 · prototype

```
void UMockNetworkSimulationComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0701.md#sym-700018)

<a id="sym-700343"></a>

## UMockNetworkSimulationComponent::InitializeNetworkPredictionProxy

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockNetworkSimulation.h, строка 190 · prototype

```
void UMockNetworkSimulationComponent::InitializeNetworkPredictionProxy()
```

[Разбор связанной реализации](symbols-0701.md#sym-700021)

<a id="sym-700344"></a>

## UMockNetworkSimulationComponent::InitializeSimulationState

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockNetworkSimulation.h, строка 193 · prototype

```
void UMockNetworkSimulationComponent::InitializeSimulationState(FMockSyncState * Sync,FMockAuxState * Aux)
```

[Разбор связанной реализации](symbols-0701.md#sym-700022)

Комментарий исходника

```
Seed initial values based on component's state
```

<a id="sym-700345"></a>

## UMockNetworkSimulationComponent::ProduceInput

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockNetworkSimulation.h, строка 196 · prototype

```
void UMockNetworkSimulationComponent::ProduceInput(const int32 DeltaTimeMS,FMockInputCmd * Cmd)
```

[Разбор связанной реализации](symbols-0701.md#sym-700023)

Комментарий исходника

```
Set latest input
```

<a id="sym-700346"></a>

## UMockNetworkSimulationComponent::FinalizeFrame

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockNetworkSimulation.h, строка 199 · prototype

```
void UMockNetworkSimulationComponent::FinalizeFrame(const FMockSyncState * Sync,const FMockAuxState * Aux)
```

[Разбор связанной реализации](symbols-0701.md#sym-700024)

Комментарий исходника

```
Take output of Sim and push to component
```

<a id="sym-700347"></a>

## UMockNetworkSimulationComponent::HandleCue

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockNetworkSimulation.h, строка 203 · prototype

```
void UMockNetworkSimulationComponent::HandleCue(const FMockCue & MockCue,const FNetSimCueSystemParamemters & SystemParameters)
```

[Разбор связанной реализации](symbols-0701.md#sym-700020)

<a id="sym-700348"></a>

## UMockRootMotionComponent::SetUpdatedComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionComponent.h, строка 43 · prototype

```
void UMockRootMotionComponent::SetUpdatedComponent(USceneComponent * NewUpdatedComponent)
```

[Разбор связанной реализации](symbols-0701.md#sym-700038)

<a id="sym-700349"></a>

## UMockRootMotionComponent::InitializeSimulationState

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionComponent.h, строка 45 · prototype

```
void UMockRootMotionComponent::InitializeSimulationState(FMockRootMotionSyncState * SyncState,FMockRootMotionAuxState * AuxState)
```

[Разбор связанной реализации](symbols-0701.md#sym-700041)

<a id="sym-700350"></a>

## UMockRootMotionComponent::ProduceInput

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionComponent.h, строка 46 · prototype

```
void UMockRootMotionComponent::ProduceInput(const int32 SimTimeMS,FMockRootMotionInputCmd * Cmd)
```

[Разбор связанной реализации](symbols-0701.md#sym-700042)

<a id="sym-700351"></a>

## UMockRootMotionComponent::RestoreFrame

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionComponent.h, строка 47 · prototype

```
void UMockRootMotionComponent::RestoreFrame(const FMockRootMotionSyncState * SyncState,const FMockRootMotionAuxState * AuxState)
```

[Разбор связанной реализации](symbols-0701.md#sym-700043)

<a id="sym-700352"></a>

## UMockRootMotionComponent::FinalizeFrame

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionComponent.h, строка 48 · prototype

```
void UMockRootMotionComponent::FinalizeFrame(const FMockRootMotionSyncState * SyncState,const FMockRootMotionAuxState * AuxState)
```

[Разбор связанной реализации](symbols-0701.md#sym-700044)

<a id="sym-700353"></a>

## UMockRootMotionComponent::CreateRootMotionSource

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionComponent.h, строка 53 · prototype

```
UMockRootMotionSource * UMockRootMotionComponent::CreateRootMotionSource(TSubclassOf<UMockRootMotionSource> Source)
```

[Разбор связанной реализации](symbols-0701.md#sym-700045)

<a id="sym-700354"></a>

## UMockRootMotionComponent::Input_PlayRootMotionSource

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionComponent.h, строка 56 · prototype

```
void UMockRootMotionComponent::Input_PlayRootMotionSource(UMockRootMotionSource * Source)
```

[Разбор связанной реализации](symbols-0701.md#sym-700047)

<a id="sym-700355"></a>

## UMockRootMotionComponent::Input_PlayRootMotionSourceByClass

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionComponent.h, строка 59 · prototype

```
void UMockRootMotionComponent::Input_PlayRootMotionSourceByClass(TSubclassOf<UMockRootMotionSource> Source)
```

[Разбор связанной реализации](symbols-0701.md#sym-700046)

<a id="sym-700356"></a>

## UMockRootMotionComponent::PlayRootMotionSource

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionComponent.h, строка 64 · prototype

```
void UMockRootMotionComponent::PlayRootMotionSource(UMockRootMotionSource * Source)
```

[Разбор связанной реализации](symbols-0701.md#sym-700049)

Комментарий исходника

```
Callable by authority. Plays "out of band" animation: e.g, directly sets the RootMotionSourceID on the sync state, rather than the pending InputCmd.
This is analogous to outside code teleporting the actor (outside of the core simulation function)
```

<a id="sym-700357"></a>

## UMockRootMotionComponent::PlayRootMotionSourceByClass

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionComponent.h, строка 67 · prototype

```
void UMockRootMotionComponent::PlayRootMotionSourceByClass(TSubclassOf<UMockRootMotionSource> Source)
```

[Разбор связанной реализации](symbols-0701.md#sym-700052)

<a id="sym-700358"></a>

## UMockRootMotionComponent::ResolveRootMotionSource

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionComponent.h, строка 70 · prototype

```
UMockRootMotionSource * UMockRootMotionComponent::ResolveRootMotionSource(int32 ID,const TArrayView<const uint8> & Data)
```

[Разбор связанной реализации](symbols-0701.md#sym-700053)

Комментарий исходника

```
Root Motion Object store
```

<a id="sym-700359"></a>

## UMockRootMotionComponent::StoreRootMotionSource

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionComponent.h, строка 71 · prototype

```
void UMockRootMotionComponent::StoreRootMotionSource(int32 ID,UMockRootMotionSource * Source)
```

[Разбор связанной реализации](symbols-0701.md#sym-700054)

<a id="sym-700360"></a>

## UMockRootMotionComponent::FindAndCacheAnimInstance

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionComponent.h, строка 75 · prototype

```
void UMockRootMotionComponent::FindAndCacheAnimInstance()
```

[Разбор связанной реализации](symbols-0701.md#sym-700039)

<a id="sym-700361"></a>

## UMockRootMotionComponent::InitializeNetworkPredictionProxy

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionComponent.h, строка 80 · prototype

```
void UMockRootMotionComponent::InitializeNetworkPredictionProxy()
```

[Разбор связанной реализации](symbols-0701.md#sym-700040)

<a id="sym-700362"></a>

## TMockRootMotionSourceProxy::Reset

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSimulation.h, строка 24 · function

```
void TMockRootMotionSourceProxy::Reset()
```

AST · строки 24–29

```
26 Записывает в ID значение InvalidValue
27 Записывает в StartMS значение 0
28 Вызывает Params.Reset()
```

<a id="sym-700363"></a>

## TMockRootMotionSourceProxy::IsValid

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSimulation.h, строка 31 · function

```
bool TMockRootMotionSourceProxy::IsValid() const
```

Результат определяет оператор < для левого операнда ID и правого операнда InvalidValue.

AST · строки 31–34

```
33 Возвращает ID < InvalidValue
```

<a id="sym-700364"></a>

## TMockRootMotionSourceProxy::NetSerialize

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSimulation.h, строка 37 · function

```
void TMockRootMotionSourceProxy::NetSerialize(const FNetSerializeParams & P)
```

AST · строки 37–57

```
39 Вызывает npCheckf(Params.Num() <= MaxSize, TEXT("Parameter size too big %d"), Params.Num())
41 Операция — P.Ar << ID
42 Операция — P.Ar << StartMS
44 Если (P.Ar.IsSaving())
46   Объявляет — uint8 Size = Params.Num();
47   Операция — P.Ar << Size
48   Вызывает P.Ar.Serialize(Params.GetData(), Params.Num())
50 Иначе
52   Объявляет — uint8 Size = 0;
53   Операция — P.Ar << Size
54   Вызывает Params.SetNumUninitialized(Size, EAllowShrinking::No)
55   Вызывает P.Ar.Serialize(Params.GetData(), Size)
```

<a id="sym-700365"></a>

## TMockRootMotionSourceProxy::GetParamBitReader

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSimulation.h, строка 59 · function

```
FBitReader TMockRootMotionSourceProxy::GetParamBitReader()
```

AST · строки 59–62

```
61 Возвращает FBitReader(Params.GetData(), Params.Num() << 3)
```

<a id="sym-700366"></a>

## TMockRootMotionSourceProxy::WriteSource

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSimulation.h, строка 65 · function

```
void TMockRootMotionSourceProxy::WriteSource(IdType InID,int32 InStartMS)
```

AST · строки 65–72

```
67 Вызывает npEnsureMsgf(InID < InvalidValue, TEXT("Invalid Value written: %d"), InID)
69 Записывает в ID значение InID
70 Записывает в StartMS значение InStartMS
71 Вызывает Params.Reset()
```

<a id="sym-700367"></a>

## TMockRootMotionSourceProxy::WriteParams

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSimulation.h, строка 75 · function

```
void TMockRootMotionSourceProxy::WriteParams(TFunctionRef<void (FBitWriter &)> WriteFunc)
```

AST · строки 75–85

```
77 Объявляет — static constexpr int64 MaxBits = (int64)MaxSize << 3;
78 Вызывает Params.Reset()
81 Объявляет — FBitWriter Writer(MaxBits, false);
82 Вызывает WriteFunc(Writer)
84 Записывает в Params значение *Writer.GetBuffer()
```

<a id="sym-700368"></a>

## TMockRootMotionSourceProxy::GetID

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSimulation.h, строка 87 · function

```
IdType TMockRootMotionSourceProxy::GetID() const
```

AST · строки 87–87

```
87 Возвращает ID
```

<a id="sym-700369"></a>

## TMockRootMotionSourceProxy::GetStartMS

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSimulation.h, строка 88 · function

```
int32 TMockRootMotionSourceProxy::GetStartMS() const
```

AST · строки 88–88

```
88 Возвращает StartMS
```

<a id="sym-700370"></a>

## TMockRootMotionSourceProxy::GetParamsDataView

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSimulation.h, строка 89 · function

```
TArrayView<const uint8> TMockRootMotionSourceProxy::GetParamsDataView() const
```

AST · строки 89–89

```
89 Возвращает TArrayView<const uint8>(Params)
```

<a id="sym-700371"></a>

## TMockRootMotionSourceProxy::ToString

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSimulation.h, строка 91 · function

```
void TMockRootMotionSourceProxy::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 91–96

```
93 Вызывает Out.Appendf("SourceID: %d\n", ID)
94 Вызывает Out.Appendf("StartMS: %d\n", StartMS)
95 Вызывает Out.Appendf("Params Size: %d\n", Params.Num())
```

<a id="sym-700372"></a>

## TMockRootMotionSourceProxy::operator ==

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSimulation.h, строка 98 · function

```
bool TMockRootMotionSourceProxy::operator ==(const TMockRootMotionSourceProxy<IdType,InlineSize,MaxSize> & Other) const
```

AST · строки 98–101

```
100 Возвращает Params.Num() == Other.Params.Num() && FMemory::Memcmp(Params.GetData(), Other.Params.GetData(), Params.Num()) == 0
```

<a id="sym-700373"></a>

## TMockRootMotionSourceProxy::operator !=

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSimulation.h, строка 103 · function

```
bool TMockRootMotionSourceProxy::operator !=(const TMockRootMotionSourceProxy<IdType,InlineSize,MaxSize> & Other) const
```

AST · строки 103–103

```
103 Возвращает !(*this == Other)
```

<a id="sym-700374"></a>

## FMockRootMotionInputCmd::NetSerialize

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSimulation.h, строка 139 · function

```
void FMockRootMotionInputCmd::NetSerialize(const FNetSerializeParams & P)
```

Передаёт управление PlaySource.NetSerialize с аргументами P. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает PlaySource.NetSerialize(P)
```

<a id="sym-700375"></a>

## FMockRootMotionInputCmd::ToString

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSimulation.h, строка 144 · function

```
void FMockRootMotionInputCmd::ToString(FAnsiStringBuilderBase & Out) const
```

Передаёт управление PlaySource.ToString с аргументами Out. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает PlaySource.ToString(Out)
```

<a id="sym-700376"></a>

## FMockRootMotionSyncState::NetSerialize

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSimulation.h, строка 158 · function

```
void FMockRootMotionSyncState::NetSerialize(const FNetSerializeParams & P)
```

AST · строки 158–162

```
160 Операция — P.Ar << Location
161 Операция — P.Ar << Rotation
```

<a id="sym-700377"></a>

## FMockRootMotionSyncState::ToString

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSimulation.h, строка 163 · function

```
void FMockRootMotionSyncState::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 163–167

```
165 Вызывает Out.Appendf("Loc: X=%.2f Y=%.2f Z=%.2f\n", Location.X, Location.Y, Location.Z)
166 Вызывает Out.Appendf("Rot: P=%.2f Y=%.2f R=%.2f\n", Rotation.Pitch, Rotation.Yaw, Rotation.Roll)
```

<a id="sym-700378"></a>

## FMockRootMotionSyncState::Interpolate

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSimulation.h, строка 169 · function

```
void FMockRootMotionSyncState::Interpolate(const FMockRootMotionSyncState * From,const FMockRootMotionSyncState * To,float PCT)
```

AST · строки 169–181

```
171 Объявляет — static constexpr float TeleportThreshold = 1000.f * 1000.f;
172 Если (FVector::DistSquared(From->Location, To->Location) > TeleportThreshold)
174   Записывает в *this значение *To
176 Иначе
178   Записывает в Location значение FMath::Lerp(From->Location, To->Location, PCT)
179   Записывает в Rotation значение FMath::Lerp(From->Rotation, To->Rotation, PCT)
```

<a id="sym-700379"></a>

## FMockRootMotionSyncState::ShouldReconcile

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSimulation.h, строка 183 · function

```
bool FMockRootMotionSyncState::ShouldReconcile(const FMockRootMotionSyncState & AuthorityState) const
```

AST · строки 183–188

```
185 Объявляет — const float TransformErrorTolerance = 1.f;
186 Вызывает UE_NP_TRACE_RECONCILE(!Location.Equals(AuthorityState.Location, TransformErrorTolerance), "Location:")
187 Возвращает false
```

<a id="sym-700380"></a>

## FMockRootMotionAuxState::NetSerialize

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSimulation.h, строка 198 · function

```
void FMockRootMotionAuxState::NetSerialize(const FNetSerializeParams & P)
```

AST · строки 198–202

```
200 Вызывает Source.NetSerialize(P)
201 Операция — P.Ar << EndTimeMS
```

<a id="sym-700381"></a>

## FMockRootMotionAuxState::ToString

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSimulation.h, строка 204 · function

```
void FMockRootMotionAuxState::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 204–208

```
206 Вызывает Source.ToString(Out)
207 Вызывает Out.Appendf("EndTimeMS: %d\n", EndTimeMS)
```

<a id="sym-700382"></a>

## FMockRootMotionAuxState::ShouldReconcile

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSimulation.h, строка 210 · function

```
bool FMockRootMotionAuxState::ShouldReconcile(const FMockRootMotionAuxState & AuthorityState) const
```

AST · строки 210–214

```
212 Вызывает UE_NP_TRACE_RECONCILE(this->Source != AuthorityState.Source, "EndTimeMS:")
213 Возвращает false
```

<a id="sym-700383"></a>

## FMockRootMotionAuxState::Interpolate

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSimulation.h, строка 216 · function

```
void FMockRootMotionAuxState::Interpolate(const FMockRootMotionAuxState * From,const FMockRootMotionAuxState * To,float PCT)
```

Выполняет присваивание this->Source из To->Source. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 216–219

```
218 Записывает в this->Source значение To->Source
```

<a id="sym-700384"></a>

## IMockRootMotionSourceMap::StepRootMotion

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSimulation.h, строка 228 · prototype

```
FTransform IMockRootMotionSourceMap::StepRootMotion(const FNetSimTimeStep & TimeStep,const FMockRootMotionSyncState * In,FMockRootMotionSyncState * Out,const FMockRootMotionAuxState * Aux)
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-700385"></a>

## IMockRootMotionSourceMap::FinalizePose

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSimulation.h, строка 233 · prototype

```
void IMockRootMotionSourceMap::FinalizePose(const FMockRootMotionSyncState * Sync,UAnimInstance * AnimInstance)
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-700386"></a>

## FMockRootMotionSimulation::SimulationTick

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSimulation.h, строка 246 · prototype

```
void FMockRootMotionSimulation::SimulationTick(const FNetSimTimeStep & TimeStep,const TNetSimInput<MockRootMotionStateTypes> & Input,const TNetSimOutput<MockRootMotionStateTypes> & Output)
```

[Разбор связанной реализации](symbols-0701.md#sym-700056)

Комментарий исходника

```
The main tick function
```

<a id="sym-700387"></a>

## FMockRootMotionSimulation::ResolveRootMotionSource

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSimulation.h, строка 251 · function

```
UMockRootMotionSource * FMockRootMotionSimulation::ResolveRootMotionSource(const ProxyType & Proxy)
```

AST · строки 251–254

```
253 Возвращает SourceStore->ResolveRootMotionSource(Proxy.GetID(), Proxy.GetParamsDataView())
```

<a id="sym-700388"></a>

## FMockRootMotionReturnValue::Stop

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSourceObject.h, строка 46 · function

```
void FMockRootMotionReturnValue::Stop()
```

Выполняет присваивание State из ESourceState::Stop. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–46

```
46 Записывает в State значение ESourceState::Stop
```

<a id="sym-700389"></a>

## FMockRootMotionReturnValue::Continue

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSourceObject.h, строка 47 · function

```
void FMockRootMotionReturnValue::Continue()
```

Выполняет присваивание State из ESourceState::Continue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–47

```
47 Записывает в State значение ESourceState::Continue
```

<a id="sym-700390"></a>

## UMockRootMotionSource::UMockRootMotionSource

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSourceObject.h, строка 57 · prototype

```
UMockRootMotionSource::UMockRootMotionSource()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-700391"></a>

## UMockRootMotionSource::~UMockRootMotionSource

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSourceObject.h, строка 58 · function

```
UMockRootMotionSource::~UMockRootMotionSource()
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-700392"></a>

## UMockRootMotionSource::Step

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSourceObject.h, строка 60 · function

```
FMockRootMotionReturnValue UMockRootMotionSource::Step(const FMockRootMotionStepParameters & Parameters)
```

Возвращает результат FMockRootMotionReturnValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает FMockRootMotionReturnValue()
```

<a id="sym-700393"></a>

## UMockRootMotionSource::FinalizePose

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSourceObject.h, строка 62 · function

```
void UMockRootMotionSource::FinalizePose(int32 ElapsedMS,UAnimInstance * AnimInstance) const
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-700394"></a>

## UMockRootMotionSource::IsValidRootMotionSource

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSourceObject.h, строка 67 · function

```
bool UMockRootMotionSource::IsValidRootMotionSource() const
```

AST · строки 67–70

```
69 Возвращает (HasAnyFlags(RF_ClassDefaultObject) && IsValidCDO()) || IsValidInstance()
```

<a id="sym-700395"></a>

## UMockRootMotionSource::IsValidCDO

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSourceObject.h, строка 75 · function

```
bool UMockRootMotionSource::IsValidCDO() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 75–75

```
75 Возвращает false
```

<a id="sym-700396"></a>

## UMockRootMotionSource::IsValidInstance

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSourceObject.h, строка 79 · function

```
bool UMockRootMotionSource::IsValidInstance() const
```

Возвращает результат IsValidCDO без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает IsValidCDO()
```

<a id="sym-700397"></a>

## UMockRootMotionSource::SerializePayloadParameters

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSourceObject.h, строка 81 · function

```
void UMockRootMotionSource::SerializePayloadParameters(FBitArchive & Ar)
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-700398"></a>

## UMockRootMotionSourceClassMap::BeginDestroy

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSourceObject.h, строка 92 · prototype

```
void UMockRootMotionSourceClassMap::BeginDestroy()
```

[Разбор связанной реализации](symbols-0701.md#sym-700057)

<a id="sym-700399"></a>

## UMockRootMotionSourceClassMap::InitSingleton

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSourceObject.h, строка 95 · prototype

```
void UMockRootMotionSourceClassMap::InitSingleton()
```

[Разбор связанной реализации](symbols-0701.md#sym-700058)

Комментарий исходника

```
Creates singleton instance
```

<a id="sym-700400"></a>

## UMockRootMotionSourceClassMap::BuildClassMap

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSourceObject.h, строка 98 · prototype

```
void UMockRootMotionSourceClassMap::BuildClassMap()
```

[Разбор связанной реализации](symbols-0701.md#sym-700060)

Комментарий исходника

```
Refreshes internal class structure: must be called when new classes are available/unloaded
```

<a id="sym-700401"></a>

## UMockRootMotionSourceClassMap::Get

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSourceObject.h, строка 101 · function

```
UMockRootMotionSourceClassMap * UMockRootMotionSourceClassMap::Get()
```

AST · строки 101–105

```
103 Вызывает npCheckSlow(Singleton)
104 Возвращает Singleton
```

<a id="sym-700402"></a>

## UMockRootMotionSourceClassMap::CopyToReplicatedManager

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSourceObject.h, строка 108 · prototype

```
void UMockRootMotionSourceClassMap::CopyToReplicatedManager(ANetworkPredictionReplicatedManager * Manager)
```

[Разбор связанной реализации](symbols-0701.md#sym-700063)

Комментарий исходника

```
Copy singleton's data into replicated manager
```

<a id="sym-700403"></a>

## UMockRootMotionSourceClassMap::BuildClassMap_Internal

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSourceObject.h, строка 112 · prototype

```
void UMockRootMotionSourceClassMap::BuildClassMap_Internal()
```

[Разбор связанной реализации](symbols-0701.md#sym-700061)

<a id="sym-700404"></a>

## UMockRootMotionSource_Montage::IsValidCDO

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSourceObject.h, строка 134 · function

```
bool UMockRootMotionSource_Montage::IsValidCDO() const
```

Результат определяет оператор != для левого операнда Montage и правого операнда nullptr.

AST · строки 134–134

```
134 Возвращает Montage != nullptr
```

<a id="sym-700405"></a>

## UMockRootMotionSource_Montage::SerializePayloadParameters

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSourceObject.h, строка 136 · function

```
void UMockRootMotionSource_Montage::SerializePayloadParameters(FBitArchive & Ar)
```

AST · строки 136–139

```
138 Операция — Ar << PlayRate
```

<a id="sym-700406"></a>

## UMockRootMotionSource_Montage::Step

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSourceObject.h, строка 152 · prototype

```
FMockRootMotionReturnValue UMockRootMotionSource_Montage::Step(const FMockRootMotionStepParameters & Parameters)
```

[Разбор связанной реализации](symbols-0701.md#sym-700064)

<a id="sym-700407"></a>

## UMockRootMotionSource_Montage::FinalizePose

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSourceObject.h, строка 154 · prototype

```
void UMockRootMotionSource_Montage::FinalizePose(int32 ElapsedMS,UAnimInstance * AnimInstance) const
```

[Разбор связанной реализации](symbols-0701.md#sym-700065)

<a id="sym-700408"></a>

## UMockRootMotionSource_Curve::IsValidCDO

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSourceObject.h, строка 163 · function

```
bool UMockRootMotionSource_Curve::IsValidCDO() const
```

Результат определяет оператор != для левого операнда Curve и правого операнда nullptr.

AST · строки 163–163

```
163 Возвращает Curve != nullptr
```

<a id="sym-700409"></a>

## UMockRootMotionSource_Curve::SerializePayloadParameters

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSourceObject.h, строка 165 · function

```
void UMockRootMotionSource_Curve::SerializePayloadParameters(FBitArchive & Ar)
```

AST · строки 165–168

```
167 Операция — Ar << PlayRate
```

<a id="sym-700410"></a>

## UMockRootMotionSource_Curve::Step

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSourceObject.h, строка 181 · prototype

```
FMockRootMotionReturnValue UMockRootMotionSource_Curve::Step(const FMockRootMotionStepParameters & Parameters)
```

[Разбор связанной реализации](symbols-0701.md#sym-700066)

<a id="sym-700411"></a>

## UMockRootMotionSource_MoveToLocation::IsValidCDO

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSourceObject.h, строка 190 · function

```
bool UMockRootMotionSource_MoveToLocation::IsValidCDO() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 190–190

```
190 Возвращает true
```

<a id="sym-700412"></a>

## UMockRootMotionSource_MoveToLocation::IsValidInstance

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSourceObject.h, строка 193 · function

```
bool UMockRootMotionSource_MoveToLocation::IsValidInstance() const
```

AST · строки 193–193

```
193 Возвращает bDestinationSet
```

<a id="sym-700413"></a>

## UMockRootMotionSource_MoveToLocation::Step

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSourceObject.h, строка 195 · prototype

```
FMockRootMotionReturnValue UMockRootMotionSource_MoveToLocation::Step(const FMockRootMotionStepParameters & Parameters)
```

[Разбор связанной реализации](symbols-0701.md#sym-700067)

<a id="sym-700414"></a>

## UMockRootMotionSource_MoveToLocation::SerializePayloadParameters

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSourceObject.h, строка 197 · function

```
void UMockRootMotionSource_MoveToLocation::SerializePayloadParameters(FBitArchive & Ar)
```

AST · строки 197–209

```
199 Если (Ar.IsSaving())
201   Вызывает npEnsure(bDestinationSet)
202   Операция — Ar << Destination
204 Иначе
206   Операция — Ar << Destination
207   Записывает в bDestinationSet значение true
```

<a id="sym-700415"></a>

## UMockRootMotionSource_MoveToLocation::SetDestination

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSourceObject.h, строка 212 · function

```
void UMockRootMotionSource_MoveToLocation::SetDestination(const FVector & InDestination)
```

AST · строки 212–212

```
212 Записывает в Destination значение InDestination
212 Записывает в bDestinationSet значение true
```

<a id="sym-700416"></a>

## IRootMotionSourceStore::ResolveRootMotionSource

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSourceStore.h, строка 13 · prototype

```
UMockRootMotionSource * IRootMotionSourceStore::ResolveRootMotionSource(int32 ID,const TArrayView<const uint8> & Data)
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-700417"></a>

## IRootMotionSourceStore::StoreRootMotionSource

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/MockRootMotionSourceStore.h, строка 14 · prototype

```
void IRootMotionSourceStore::StoreRootMotionSource(int32 ID,UMockRootMotionSource * Source)
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-700418"></a>

## ANetworkPredictionExtrasCharacter::ANetworkPredictionExtrasCharacter

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 53 · prototype

```
ANetworkPredictionExtrasCharacter::ANetworkPredictionExtrasCharacter(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0701.md#sym-700068)

<a id="sym-700419"></a>

## ANetworkPredictionExtrasCharacter::BeginPlay

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 55 · prototype

```
void ANetworkPredictionExtrasCharacter::BeginPlay()
```

[Разбор связанной реализации](symbols-0701.md#sym-700069)

<a id="sym-700420"></a>

## ANetworkPredictionExtrasCharacter::SetupPlayerInputComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 56 · prototype

```
void ANetworkPredictionExtrasCharacter::SetupPlayerInputComponent(UInputComponent * PlayerInputComponent)
```

[Разбор связанной реализации](symbols-0701.md#sym-700071)

<a id="sym-700421"></a>

## ANetworkPredictionExtrasCharacter::Tick

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 57 · prototype

```
void ANetworkPredictionExtrasCharacter::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0701.md#sym-700078)

<a id="sym-700422"></a>

## ANetworkPredictionExtrasCharacter::GetNetConnection

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 58 · prototype

```
UNetConnection * ANetworkPredictionExtrasCharacter::GetNetConnection() const
```

[Разбор связанной реализации](symbols-0701.md#sym-700070)

<a id="sym-700423"></a>

## ANetworkPredictionExtrasCharacter::PrintDebug

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 69 · prototype

```
void ANetworkPredictionExtrasCharacter::PrintDebug()
```

[Разбор связанной реализации](symbols-0701.md#sym-700079)

<a id="sym-700424"></a>

## ANetworkPredictionExtrasCharacter::GetMaxMoveSpeed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 72 · prototype

```
float ANetworkPredictionExtrasCharacter::GetMaxMoveSpeed() const
```

[Разбор связанной реализации](symbols-0701.md#sym-700080)

<a id="sym-700425"></a>

## ANetworkPredictionExtrasCharacter::SetMaxMoveSpeed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 75 · prototype

```
void ANetworkPredictionExtrasCharacter::SetMaxMoveSpeed(float NewMaxMoveSpeed)
```

[Разбор связанной реализации](symbols-0701.md#sym-700081)

<a id="sym-700426"></a>

## ANetworkPredictionExtrasCharacter::AddMaxMoveSpeed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 78 · prototype

```
void ANetworkPredictionExtrasCharacter::AddMaxMoveSpeed(float AdditiveMaxMoveSpeed)
```

[Разбор связанной реализации](symbols-0701.md#sym-700082)

<a id="sym-700427"></a>

## ANetworkPredictionExtrasCharacter::ProduceInput

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 82 · prototype

```
void ANetworkPredictionExtrasCharacter::ProduceInput(const int32 DeltaMS,FCharacterMotionInputCmd & Cmd)
```

[Разбор связанной реализации](symbols-0701.md#sym-700083)

<a id="sym-700428"></a>

## ANetworkPredictionExtrasCharacter::InputAxis_MoveForward

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 92 · prototype

```
void ANetworkPredictionExtrasCharacter::InputAxis_MoveForward(float Value)
```

[Разбор связанной реализации](symbols-0701.md#sym-700072)

<a id="sym-700429"></a>

## ANetworkPredictionExtrasCharacter::InputAxis_MoveRight

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 93 · prototype

```
void ANetworkPredictionExtrasCharacter::InputAxis_MoveRight(float Value)
```

[Разбор связанной реализации](symbols-0701.md#sym-700073)

<a id="sym-700430"></a>

## ANetworkPredictionExtrasCharacter::InputAxis_LookYaw

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 94 · prototype

```
void ANetworkPredictionExtrasCharacter::InputAxis_LookYaw(float Value)
```

[Разбор связанной реализации](symbols-0701.md#sym-700074)

<a id="sym-700431"></a>

## ANetworkPredictionExtrasCharacter::InputAxis_LookPitch

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 95 · prototype

```
void ANetworkPredictionExtrasCharacter::InputAxis_LookPitch(float Value)
```

[Разбор связанной реализации](symbols-0701.md#sym-700075)

<a id="sym-700432"></a>

## ANetworkPredictionExtrasCharacter::InputAxis_MoveUp

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 96 · prototype

```
void ANetworkPredictionExtrasCharacter::InputAxis_MoveUp(float Value)
```

[Разбор связанной реализации](symbols-0701.md#sym-700076)

<a id="sym-700433"></a>

## ANetworkPredictionExtrasCharacter::InputAxis_MoveDown

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 97 · prototype

```
void ANetworkPredictionExtrasCharacter::InputAxis_MoveDown(float Value)
```

[Разбор связанной реализации](symbols-0701.md#sym-700077)

<a id="sym-700434"></a>

## ANetworkPredictionExtrasCharacter::Action_LeftShoulder_Pressed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 99 · function

```
void ANetworkPredictionExtrasCharacter::Action_LeftShoulder_Pressed()
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-700435"></a>

## ANetworkPredictionExtrasCharacter::Action_LeftShoulder_Released

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 100 · function

```
void ANetworkPredictionExtrasCharacter::Action_LeftShoulder_Released()
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-700436"></a>

## ANetworkPredictionExtrasCharacter::Action_RightShoulder_Pressed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 101 · function

```
void ANetworkPredictionExtrasCharacter::Action_RightShoulder_Pressed()
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-700437"></a>

## ANetworkPredictionExtrasCharacter::Action_RightShoulder_Released

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 102 · function

```
void ANetworkPredictionExtrasCharacter::Action_RightShoulder_Released()
```

AST · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-700438"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::ANetworkPredictionExtrasCharacter_MockAbility

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 125 · prototype

```
ANetworkPredictionExtrasCharacter_MockAbility::ANetworkPredictionExtrasCharacter_MockAbility(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0701.md#sym-700084)

<a id="sym-700439"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::BeginPlay

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 126 · prototype

```
void ANetworkPredictionExtrasCharacter_MockAbility::BeginPlay()
```

[Разбор связанной реализации](symbols-0701.md#sym-700088)

<a id="sym-700440"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::SetupPlayerInputComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 127 · prototype

```
void ANetworkPredictionExtrasCharacter_MockAbility::SetupPlayerInputComponent(UInputComponent * PlayerInputComponent)
```

[Разбор связанной реализации](symbols-0701.md#sym-700091)

<a id="sym-700441"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::GetMockCharacterAbilityComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 131 · prototype

```
UMockCharacterAbilityComponent * ANetworkPredictionExtrasCharacter_MockAbility::GetMockCharacterAbilityComponent()
```

[Разбор связанной реализации](symbols-0701.md#sym-700085)

<a id="sym-700442"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::GetMockCharacterAbilityComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 133 · prototype

```
const UMockCharacterAbilityComponent * ANetworkPredictionExtrasCharacter_MockAbility::GetMockCharacterAbilityComponent() const
```

[Разбор связанной реализации](symbols-0701.md#sym-700086)

<a id="sym-700443"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::GetStamina

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 139 · prototype

```
float ANetworkPredictionExtrasCharacter_MockAbility::GetStamina() const
```

[Разбор связанной реализации](symbols-0701.md#sym-700089)

<a id="sym-700444"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::GetMaxStamina

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 142 · prototype

```
float ANetworkPredictionExtrasCharacter_MockAbility::GetMaxStamina() const
```

[Разбор связанной реализации](symbols-0701.md#sym-700090)

<a id="sym-700445"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::ProduceInput

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 146 · prototype

```
void ANetworkPredictionExtrasCharacter_MockAbility::ProduceInput(const int32 SimTimeMS,FMockCharacterAbilityInputCmd & Cmd)
```

[Разбор связанной реализации](symbols-0701.md#sym-700087)

<a id="sym-700446"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::Action_Sprint_Pressed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 148 · prototype

```
void ANetworkPredictionExtrasCharacter_MockAbility::Action_Sprint_Pressed()
```

[Разбор связанной реализации](symbols-0701.md#sym-700092)

<a id="sym-700447"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::Action_Sprint_Released

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 149 · prototype

```
void ANetworkPredictionExtrasCharacter_MockAbility::Action_Sprint_Released()
```

[Разбор связанной реализации](symbols-0701.md#sym-700093)

<a id="sym-700448"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::Action_Dash_Pressed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 150 · prototype

```
void ANetworkPredictionExtrasCharacter_MockAbility::Action_Dash_Pressed()
```

[Разбор связанной реализации](symbols-0701.md#sym-700094)

<a id="sym-700449"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::Action_Dash_Released

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 151 · prototype

```
void ANetworkPredictionExtrasCharacter_MockAbility::Action_Dash_Released()
```

[Разбор связанной реализации](symbols-0701.md#sym-700095)

<a id="sym-700450"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::Action_Blink_Pressed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 152 · prototype

```
void ANetworkPredictionExtrasCharacter_MockAbility::Action_Blink_Pressed()
```

[Разбор связанной реализации](symbols-0701.md#sym-700096)

<a id="sym-700451"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::Action_Blink_Released

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 153 · prototype

```
void ANetworkPredictionExtrasCharacter_MockAbility::Action_Blink_Released()
```

[Разбор связанной реализации](symbols-0701.md#sym-700097)

<a id="sym-700452"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::Action_Jump_Pressed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 154 · prototype

```
void ANetworkPredictionExtrasCharacter_MockAbility::Action_Jump_Pressed()
```

[Разбор связанной реализации](symbols-0701.md#sym-700098)

<a id="sym-700453"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::Action_Jump_Released

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 155 · prototype

```
void ANetworkPredictionExtrasCharacter_MockAbility::Action_Jump_Released()
```

[Разбор связанной реализации](symbols-0701.md#sym-700099)

<a id="sym-700454"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::Action_Primary_Pressed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 157 · prototype

```
void ANetworkPredictionExtrasCharacter_MockAbility::Action_Primary_Pressed()
```

[Разбор связанной реализации](symbols-0701.md#sym-700100)

<a id="sym-700455"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::Action_Primary_Released

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 158 · prototype

```
void ANetworkPredictionExtrasCharacter_MockAbility::Action_Primary_Released()
```

[Разбор связанной реализации](symbols-0701.md#sym-700101)

<a id="sym-700456"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::Action_Secondary_Pressed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 160 · prototype

```
void ANetworkPredictionExtrasCharacter_MockAbility::Action_Secondary_Pressed()
```

[Разбор связанной реализации](symbols-0701.md#sym-700102)

<a id="sym-700457"></a>

## ANetworkPredictionExtrasCharacter_MockAbility::Action_Secondary_Released

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasCharacter.h, строка 161 · prototype

```
void ANetworkPredictionExtrasCharacter_MockAbility::Action_Secondary_Released()
```

[Разбор связанной реализации](symbols-0701.md#sym-700103)

<a id="sym-700458"></a>

## ANetworkPredictionExtrasFlyingPawn::ANetworkPredictionExtrasFlyingPawn

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 53 · prototype

```
ANetworkPredictionExtrasFlyingPawn::ANetworkPredictionExtrasFlyingPawn(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0701.md#sym-700104)

<a id="sym-700459"></a>

## ANetworkPredictionExtrasFlyingPawn::BeginPlay

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 55 · prototype

```
void ANetworkPredictionExtrasFlyingPawn::BeginPlay()
```

[Разбор связанной реализации](symbols-0701.md#sym-700105)

<a id="sym-700460"></a>

## ANetworkPredictionExtrasFlyingPawn::SetupPlayerInputComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 56 · prototype

```
void ANetworkPredictionExtrasFlyingPawn::SetupPlayerInputComponent(UInputComponent * PlayerInputComponent)
```

[Разбор связанной реализации](symbols-0701.md#sym-700107)

<a id="sym-700461"></a>

## ANetworkPredictionExtrasFlyingPawn::Tick

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 57 · prototype

```
void ANetworkPredictionExtrasFlyingPawn::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0701.md#sym-700114)

<a id="sym-700462"></a>

## ANetworkPredictionExtrasFlyingPawn::GetNetConnection

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 58 · prototype

```
UNetConnection * ANetworkPredictionExtrasFlyingPawn::GetNetConnection() const
```

[Разбор связанной реализации](symbols-0701.md#sym-700106)

<a id="sym-700463"></a>

## ANetworkPredictionExtrasFlyingPawn::PrintDebug

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 69 · prototype

```
void ANetworkPredictionExtrasFlyingPawn::PrintDebug()
```

[Разбор связанной реализации](symbols-0701.md#sym-700115)

<a id="sym-700464"></a>

## ANetworkPredictionExtrasFlyingPawn::GetMaxMoveSpeed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 72 · prototype

```
float ANetworkPredictionExtrasFlyingPawn::GetMaxMoveSpeed() const
```

[Разбор связанной реализации](symbols-0701.md#sym-700116)

<a id="sym-700465"></a>

## ANetworkPredictionExtrasFlyingPawn::SetMaxMoveSpeed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 75 · prototype

```
void ANetworkPredictionExtrasFlyingPawn::SetMaxMoveSpeed(float NewMaxMoveSpeed)
```

[Разбор связанной реализации](symbols-0701.md#sym-700117)

<a id="sym-700466"></a>

## ANetworkPredictionExtrasFlyingPawn::AddMaxMoveSpeed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 78 · prototype

```
void ANetworkPredictionExtrasFlyingPawn::AddMaxMoveSpeed(float AdditiveMaxMoveSpeed)
```

[Разбор связанной реализации](symbols-0701.md#sym-700118)

<a id="sym-700467"></a>

## ANetworkPredictionExtrasFlyingPawn::ProduceInput

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 82 · prototype

```
void ANetworkPredictionExtrasFlyingPawn::ProduceInput(const int32 DeltaMS,FFlyingMovementInputCmd & Cmd)
```

[Разбор связанной реализации](symbols-0701.md#sym-700119)

<a id="sym-700468"></a>

## ANetworkPredictionExtrasFlyingPawn::InputAxis_MoveForward

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 92 · prototype

```
void ANetworkPredictionExtrasFlyingPawn::InputAxis_MoveForward(float Value)
```

[Разбор связанной реализации](symbols-0701.md#sym-700108)

<a id="sym-700469"></a>

## ANetworkPredictionExtrasFlyingPawn::InputAxis_MoveRight

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 93 · prototype

```
void ANetworkPredictionExtrasFlyingPawn::InputAxis_MoveRight(float Value)
```

[Разбор связанной реализации](symbols-0701.md#sym-700109)

<a id="sym-700470"></a>

## ANetworkPredictionExtrasFlyingPawn::InputAxis_LookYaw

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 94 · prototype

```
void ANetworkPredictionExtrasFlyingPawn::InputAxis_LookYaw(float Value)
```

[Разбор связанной реализации](symbols-0701.md#sym-700110)

<a id="sym-700471"></a>

## ANetworkPredictionExtrasFlyingPawn::InputAxis_LookPitch

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 95 · prototype

```
void ANetworkPredictionExtrasFlyingPawn::InputAxis_LookPitch(float Value)
```

[Разбор связанной реализации](symbols-0701.md#sym-700111)

<a id="sym-700472"></a>

## ANetworkPredictionExtrasFlyingPawn::InputAxis_MoveUp

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 96 · prototype

```
void ANetworkPredictionExtrasFlyingPawn::InputAxis_MoveUp(float Value)
```

[Разбор связанной реализации](symbols-0701.md#sym-700112)

<a id="sym-700473"></a>

## ANetworkPredictionExtrasFlyingPawn::InputAxis_MoveDown

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 97 · prototype

```
void ANetworkPredictionExtrasFlyingPawn::InputAxis_MoveDown(float Value)
```

[Разбор связанной реализации](symbols-0701.md#sym-700113)

<a id="sym-700474"></a>

## ANetworkPredictionExtrasFlyingPawn::Action_LeftShoulder_Pressed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 99 · function

```
void ANetworkPredictionExtrasFlyingPawn::Action_LeftShoulder_Pressed()
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-700475"></a>

## ANetworkPredictionExtrasFlyingPawn::Action_LeftShoulder_Released

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 100 · function

```
void ANetworkPredictionExtrasFlyingPawn::Action_LeftShoulder_Released()
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-700476"></a>

## ANetworkPredictionExtrasFlyingPawn::Action_RightShoulder_Pressed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 101 · function

```
void ANetworkPredictionExtrasFlyingPawn::Action_RightShoulder_Pressed()
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-700477"></a>

## ANetworkPredictionExtrasFlyingPawn::Action_RightShoulder_Released

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 102 · function

```
void ANetworkPredictionExtrasFlyingPawn::Action_RightShoulder_Released()
```

AST · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-700478"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::ANetworkPredictionExtrasFlyingPawn_MockAbility

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 124 · prototype

```
ANetworkPredictionExtrasFlyingPawn_MockAbility::ANetworkPredictionExtrasFlyingPawn_MockAbility(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0701.md#sym-700120)

<a id="sym-700479"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::BeginPlay

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 125 · prototype

```
void ANetworkPredictionExtrasFlyingPawn_MockAbility::BeginPlay()
```

[Разбор связанной реализации](symbols-0701.md#sym-700124)

<a id="sym-700480"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::SetupPlayerInputComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 126 · prototype

```
void ANetworkPredictionExtrasFlyingPawn_MockAbility::SetupPlayerInputComponent(UInputComponent * PlayerInputComponent)
```

[Разбор связанной реализации](symbols-0701.md#sym-700127)

<a id="sym-700481"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::GetMockFlyingAbilityComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 130 · prototype

```
UMockFlyingAbilityComponent * ANetworkPredictionExtrasFlyingPawn_MockAbility::GetMockFlyingAbilityComponent()
```

[Разбор связанной реализации](symbols-0701.md#sym-700121)

<a id="sym-700482"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::GetMockFlyingAbilityComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 132 · prototype

```
const UMockFlyingAbilityComponent * ANetworkPredictionExtrasFlyingPawn_MockAbility::GetMockFlyingAbilityComponent() const
```

[Разбор связанной реализации](symbols-0701.md#sym-700122)

<a id="sym-700483"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::GetStamina

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 138 · prototype

```
float ANetworkPredictionExtrasFlyingPawn_MockAbility::GetStamina() const
```

[Разбор связанной реализации](symbols-0701.md#sym-700125)

<a id="sym-700484"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::GetMaxStamina

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 141 · prototype

```
float ANetworkPredictionExtrasFlyingPawn_MockAbility::GetMaxStamina() const
```

[Разбор связанной реализации](symbols-0701.md#sym-700126)

<a id="sym-700485"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::ProduceInput

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 145 · prototype

```
void ANetworkPredictionExtrasFlyingPawn_MockAbility::ProduceInput(const int32 SimTimeMS,FMockAbilityInputCmd & Cmd)
```

[Разбор связанной реализации](symbols-0701.md#sym-700123)

<a id="sym-700486"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Sprint_Pressed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 147 · prototype

```
void ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Sprint_Pressed()
```

[Разбор связанной реализации](symbols-0701.md#sym-700128)

<a id="sym-700487"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Sprint_Released

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 148 · prototype

```
void ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Sprint_Released()
```

[Разбор связанной реализации](symbols-0701.md#sym-700129)

<a id="sym-700488"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Dash_Pressed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 149 · prototype

```
void ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Dash_Pressed()
```

[Разбор связанной реализации](symbols-0701.md#sym-700130)

<a id="sym-700489"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Dash_Released

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 150 · prototype

```
void ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Dash_Released()
```

[Разбор связанной реализации](symbols-0701.md#sym-700131)

<a id="sym-700490"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Blink_Pressed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 151 · prototype

```
void ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Blink_Pressed()
```

[Разбор связанной реализации](symbols-0701.md#sym-700132)

<a id="sym-700491"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Blink_Released

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 152 · prototype

```
void ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Blink_Released()
```

[Разбор связанной реализации](symbols-0701.md#sym-700133)

<a id="sym-700492"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Primary_Pressed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 154 · prototype

```
void ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Primary_Pressed()
```

[Разбор связанной реализации](symbols-0701.md#sym-700134)

<a id="sym-700493"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Primary_Released

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 155 · prototype

```
void ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Primary_Released()
```

[Разбор связанной реализации](symbols-0701.md#sym-700135)

<a id="sym-700494"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Secondary_Pressed

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 157 · prototype

```
void ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Secondary_Pressed()
```

[Разбор связанной реализации](symbols-0701.md#sym-700136)

<a id="sym-700495"></a>

## ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Secondary_Released

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasFlyingPawn.h, строка 158 · prototype

```
void ANetworkPredictionExtrasFlyingPawn_MockAbility::Action_Secondary_Released()
```

[Разбор связанной реализации](symbols-0701.md#sym-700137)

<a id="sym-700496"></a>

## ANetworkPredictionExtrasGameMode::ANetworkPredictionExtrasGameMode

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasGameMode.h, строка 16 · prototype

```
ANetworkPredictionExtrasGameMode::ANetworkPredictionExtrasGameMode(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0701.md#sym-700138)

<a id="sym-700497"></a>

## ANetworkPredictionExtrasGameMode::AllowCheats

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasGameMode.h, строка 18 · function

```
bool ANetworkPredictionExtrasGameMode::AllowCheats(APlayerController * P)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18–18

```
18 Возвращает true
```

<a id="sym-700498"></a>

## ANetworkPredictionExtrasGameState::ANetworkPredictionExtrasGameState

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasGameState.h, строка 16 · prototype

```
ANetworkPredictionExtrasGameState::ANetworkPredictionExtrasGameState()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-700499"></a>

## ANetworkPredictionExtrasGameState::BeginPlay

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasGameState.h, строка 18 · function

```
void ANetworkPredictionExtrasGameState::BeginPlay()
```

AST · строки 18–23

```
20 Вызывает Super::BeginPlay()
22 Вызывает GEngine->Exec(GetWorld(), TEXT("np2.DevMenu"))
```

<a id="sym-700500"></a>

## INetworkPredictionExtrasModule::Get

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasModule.h, строка 14 · function

```
INetworkPredictionExtrasModule & INetworkPredictionExtrasModule::Get()
```

Границы Ctags · строки 14–17

```
16 Возвращает FModuleManager::LoadModuleChecked< INetworkPredictionExtrasModule >( "NetworkPredictionExtras" )
```

<a id="sym-700501"></a>

## INetworkPredictionExtrasModule::IsAvailable

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/NetworkPredictionExtrasModule.h, строка 19 · function

```
bool INetworkPredictionExtrasModule::IsAvailable()
```

AST · строки 19–22

```
21 Возвращает FModuleManager::Get().IsModuleLoaded( "NetworkPredictionExtras" )
```

<a id="sym-700502"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogParametricMovement,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-700503"></a>

## FParametricMovementModelDef::NP_MODEL_BODY

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.cpp, строка 53 · prototype

```
FParametricMovementModelDef::NP_MODEL_BODY()
```

[Одноимённые определения макроса](macros.md#macro-1585)

<a id="sym-700504"></a>

## FParametricMovementModelDef::GetName

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.cpp, строка 59 · function

```
const TCHAR * FParametricMovementModelDef::GetName()
```

Возвращает результат TEXT с аргументами "Parametric". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает TEXT("Parametric")
```

<a id="sym-700505"></a>

## FParametricMovementModelDef::GetSortPriority

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.cpp, строка 60 · function

```
int32 FParametricMovementModelDef::GetSortPriority()
```

AST · строки 60–60

```
60 Возвращает (int32)ENetworkPredictionSortPriority::PreKinematicMovers + 5
```

<a id="sym-700506"></a>

## NP_MODEL_REGISTER

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.cpp, строка 63 · prototype

```
NP_MODEL_REGISTER(FParametricMovementModelDef)
```

[Одноимённые определения макроса](macros.md#macro-1586)

<a id="sym-700507"></a>

## FParametricAuxState::ShouldReconcile

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.cpp, строка 65 · function

```
bool FParametricAuxState::ShouldReconcile(const FParametricAuxState & AuthorityState) const
```

AST · строки 65–70

```
67 Объявляет — const float MultiplierDelta = FMath::Abs<float>(AuthorityState.Multiplier - Multiplier);
68 Вызывает UE_NP_TRACE_RECONCILE(MultiplierDelta > ParametricMoverCVars::ErrorTolerance, "Multiplier:")
69 Возвращает false
```

<a id="sym-700508"></a>

## FParametricSyncState::ShouldReconcile

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.cpp, строка 72 · function

```
bool FParametricSyncState::ShouldReconcile(const FParametricSyncState & AuthorityState) const
```

AST · строки 72–82

```
74 Объявляет — const float PositionDelta = FMath::Abs<float>(AuthorityState.Position - Position);
75 Объявляет — const float PlayRateDelta = FMath::Abs<float>(AuthorityState.PlayRate - PlayRate);
78 Вызывает UE_NP_TRACE_RECONCILE(PositionDelta > ParametricMoverCVars::ErrorTolerance, "PositionDelta:")
79 Вызывает UE_NP_TRACE_RECONCILE(PlayRateDelta > ParametricMoverCVars::ErrorTolerance, "PlayRateDelta:")
81 Возвращает false
```

<a id="sym-700509"></a>

## FParametricMovementSimulation::SimulationTick

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.cpp, строка 89 · function

```
void FParametricMovementSimulation::SimulationTick(const FNetSimTimeStep & TimeStep,const TNetSimInput<ParametricMovementBufferTypes> & Input,const TNetSimOutput<ParametricMovementBufferTypes> & Output)
```

AST · строки 89–125

```
91 Если (!npEnsure(Motion))
93   Завершает вызов без значения
96 Вызывает check(Motion != nullptr)
97 Объявляет — const float DeltaSeconds = (float)TimeStep.StepMS / 1000.f;
100 Объявляет — const float InputPlayRate = Input.Cmd->PlayRate.Get(Input.Sync->PlayRate);
101 Вызывает Motion->AdvanceParametricTime(Input.Sync->Position, InputPlayRate, Output.Sync->Position, Output.Sync->PlayRate, DeltaSeconds)
108 Объявляет — FTransform StartingTransform;
109 Вызывает Motion->MapTimeToTransform(Input.Sync->Position, StartingTransform)
111 Объявляет — FTransform NewTransform;
112 Вызывает Motion->MapTimeToTransform(Output.Sync->Position, NewTransform)
114 Объявляет — FHitResult Hit(1.f);
116 Объявляет — FVector Delta = NewTransform.GetLocation() - StartingTransform.GetLocation();
117 Вызывает MoveUpdatedComponent(Delta, NewTransform.GetRotation(), true, &Hit, ETeleportType::None)
119 Если (Hit.IsValidBlockingHit())
121   Объявляет — FTransform ActualTransform = GetUpdateComponentTransform();
122   Объявляет — FVector ActualDelta = NewTransform.GetLocation() - ActualTransform.GetLocation();
123   Вызывает UE_LOGF(LogParametricMovement, Warning, "Blocking hit occurred when trying to move parametric mover. ActualDelta: %ls", *ActualDelta.ToString())
```

<a id="sym-700510"></a>

## UParametricMovementComponent::UParametricMovementComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.cpp, строка 131 · function

```
UParametricMovementComponent::UParametricMovementComponent()
```

AST · строки 131–134

```
132 Пустое тело функции.
```

<a id="sym-700511"></a>

## UParametricMovementComponent::InitializeNetworkPredictionProxy

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.cpp, строка 136 · function

```
void UParametricMovementComponent::InitializeNetworkPredictionProxy()
```

AST · строки 136–147

```
138 Если (bDisableParametricMovementSimulation)
140   Завершает вызов без значения
143 Записывает в OwnedParametricMovementSimulation значение MakePimpl<FParametricMovementSimulation>()
144 Записывает в OwnedParametricMovementSimulation->Motion значение &ParametricMotion
146 Вызывает NetworkPredictionProxy.Init<FParametricMovementModelDef>(GetWorld(), GetReplicationProxies(), OwnedParametricMovementSimulation.Get(), this)
```

<a id="sym-700512"></a>

## UParametricMovementComponent::InitializeSimulationState

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.cpp, строка 149 · function

```
void UParametricMovementComponent::InitializeSimulationState(FParametricSyncState * SyncState,FParametricAuxState * AuxState)
```

AST · строки 149–151

```
150 Пустое тело функции.
```

<a id="sym-700513"></a>

## UParametricMovementComponent::BeginPlay

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.cpp, строка 153 · function

```
void UParametricMovementComponent::BeginPlay()
```

AST · строки 153–157

```
155 Вызывает Super::BeginPlay()
156 Записывает в ParametricMotion.CachedStartingTransform значение UpdatedComponent->GetComponentToWorld()
```

<a id="sym-700514"></a>

## UParametricMovementComponent::TickComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.cpp, строка 159 · function

```
void UParametricMovementComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 159–167

```
161 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
163 Если (bEnableForceNetUpdate)
165   Вызывает GetOwner()->ForceNetUpdate()
```

<a id="sym-700515"></a>

## UParametricMovementComponent::ProduceInput

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.cpp, строка 169 · function

```
void UParametricMovementComponent::ProduceInput(const int32 DeltaTimeMS,FParametricInputCmd * Cmd)
```

AST · строки 169–173

```
171 Записывает в Cmd->PlayRate значение PendingPlayRate
172 Вызывает PendingPlayRate.Reset()
```

<a id="sym-700516"></a>

## UParametricMovementComponent::RestoreFrame

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.cpp, строка 175 · function

```
void UParametricMovementComponent::RestoreFrame(const FParametricSyncState * SyncState,const FParametricAuxState * AuxState)
```

AST · строки 175–184

```
177 Объявляет — FTransform NewTransform;
178 Вызывает ParametricMotion.MapTimeToTransform(SyncState->Position, NewTransform)
180 Вызывает npEnsureSlow(NewTransform.ContainsNaN() == false)
182 Вызывает check(UpdatedComponent)
183 Вызывает UpdatedComponent->SetWorldTransform(NewTransform, false, nullptr, ETeleportType::TeleportPhysics)
```

<a id="sym-700517"></a>

## UParametricMovementComponent::FinalizeFrame

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.cpp, строка 186 · function

```
void UParametricMovementComponent::FinalizeFrame(const FParametricSyncState * SyncState,const FParametricAuxState * AuxState)
```

Передаёт управление RestoreFrame с аргументами SyncState, AuxState. Сам вызов записан как отдельная инструкция.

AST · строки 186–189

```
188 Вызывает RestoreFrame(SyncState, AuxState)
```

<a id="sym-700518"></a>

## UParametricMovementComponent::EnableInterpolationMode

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.cpp, строка 191 · function

```
void UParametricMovementComponent::EnableInterpolationMode(bool bValue)
```

Выполняет присваивание bEnableInterpolation из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 191–194

```
193 Записывает в bEnableInterpolation значение bValue
```

<a id="sym-700519"></a>

## FSimpleParametricMotion::MapTimeToTransform

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.cpp, строка 199 · function

```
void FSimpleParametricMotion::MapTimeToTransform(const float InPosition,FTransform & OutTransform) const
```

AST · строки 199–205

```
201 Объявляет — const FVector Delta = ParametricDelta * InPosition;
203 Записывает в OutTransform значение CachedStartingTransform
204 Вызывает OutTransform.AddToTranslation(Delta)
```

<a id="sym-700520"></a>

## FSimpleParametricMotion::AdvanceParametricTime

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.cpp, строка 207 · function

```
void FSimpleParametricMotion::AdvanceParametricTime(const float InPosition,const float InPlayRate,float & OutPosition,float & OutPlayRate,const float DeltaTimeSeconds) const
```

AST · строки 207–228

```
210 Записывает в OutPosition значение InPosition + (InPlayRate * DeltaTimeSeconds)
211 Записывает в OutPlayRate значение InPlayRate
213 Объявляет — const float DeltaMax = OutPosition - MaxTime;
214 Если (DeltaMax > SMALL_NUMBER)
216   Записывает в OutPosition значение MaxTime - DeltaMax
217   Обновляет OutPlayRate операцией *= с -1.f
219 Иначе
221   Объявляет — const float DeltaMin = OutPosition - MinTime;
222   Если (DeltaMin < SMALL_NUMBER)
224     Записывает в OutPosition значение MinTime - DeltaMin
225     Обновляет OutPlayRate операцией *= с -1.f
```

<a id="sym-700521"></a>

## FSimpleParametricMotion::MapTimeToTransform

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.h, строка 24 · prototype

```
void FSimpleParametricMotion::MapTimeToTransform(const float InPosition,FTransform & OutTransform) const
```

[Разбор связанной реализации](symbols-0701.md#sym-700519)

Комментарий исходника

```
Actually turn the given position into a transform. Again, should be static and not conditional on changing state outside of the network sim
```

<a id="sym-700522"></a>

## FSimpleParametricMotion::AdvanceParametricTime

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.h, строка 27 · prototype

```
void FSimpleParametricMotion::AdvanceParametricTime(const float InPosition,const float InPlayRate,float & OutPosition,float & OutPlayRate,const float DeltaTimeSeconds) const
```

[Разбор связанной реализации](symbols-0701.md#sym-700520)

Комментарий исходника

```
Advance parametric time. This is meant to do simple things like looping/reversing etc.
```

<a id="sym-700523"></a>

## FParametricInputCmd::NetSerialize

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.h, строка 51 · function

```
void FParametricInputCmd::NetSerialize(const FNetSerializeParams & P)
```

AST · строки 51–54

```
53 Операция — P.Ar << PlayRate
```

<a id="sym-700524"></a>

## FParametricInputCmd::ToString

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.h, строка 56 · function

```
void FParametricInputCmd::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 56–66

```
58 Если (PlayRate.IsSet())
60   Вызывает Out.Appendf("PlatRate: %.2f\n", PlayRate.GetValue())
62 Иначе
64   Вызывает Out.Appendf("PlayRate: Unset\n")
```

<a id="sym-700525"></a>

## FParametricSyncState::NetSerialize

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.h, строка 75 · function

```
void FParametricSyncState::NetSerialize(const FNetSerializeParams & P)
```

AST · строки 75–79

```
77 Операция — P.Ar << Position
78 Операция — P.Ar << PlayRate
```

<a id="sym-700526"></a>

## FParametricSyncState::ToString

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.h, строка 81 · function

```
void FParametricSyncState::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 81–85

```
83 Вызывает Out.Appendf("Pos: %.2f\n", Position)
84 Вызывает Out.Appendf("Rate: %.2f\n", PlayRate)
```

<a id="sym-700527"></a>

## FParametricSyncState::Interpolate

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.h, строка 87 · function

```
void FParametricSyncState::Interpolate(const FParametricSyncState * From,const FParametricSyncState * To,float PCT)
```

AST · строки 87–91

```
89 Записывает в Position значение FMath::Lerp(From->Position, To->Position, PCT)
90 Записывает в PlayRate значение FMath::Lerp(From->PlayRate, To->PlayRate, PCT)
```

<a id="sym-700528"></a>

## FParametricSyncState::ShouldReconcile

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.h, строка 93 · prototype

```
bool FParametricSyncState::ShouldReconcile(const FParametricSyncState & AuthorityState) const
```

[Разбор связанной реализации](symbols-0701.md#sym-700508)

<a id="sym-700529"></a>

## FParametricAuxState::NetSerialize

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.h, строка 101 · function

```
void FParametricAuxState::NetSerialize(const FNetSerializeParams & P)
```

AST · строки 101–104

```
103 Операция — P.Ar << Multiplier
```

<a id="sym-700530"></a>

## FParametricAuxState::ToString

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.h, строка 106 · function

```
void FParametricAuxState::ToString(FAnsiStringBuilderBase & Out) const
```

Передаёт управление Out.Appendf с аргументами "Multiplier: %.2f\n", Multiplier. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает Out.Appendf("Multiplier: %.2f\n", Multiplier)
```

<a id="sym-700531"></a>

## FParametricAuxState::Interpolate

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.h, строка 111 · function

```
void FParametricAuxState::Interpolate(const FParametricAuxState * From,const FParametricAuxState * To,float PCT)
```

AST · строки 111–114

```
113 Записывает в Multiplier значение FMath::Lerp(From->Multiplier, To->Multiplier, PCT)
```

<a id="sym-700532"></a>

## FParametricAuxState::ShouldReconcile

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.h, строка 116 · prototype

```
bool FParametricAuxState::ShouldReconcile(const FParametricAuxState & AuthorityState) const
```

[Разбор связанной реализации](symbols-0701.md#sym-700507)

<a id="sym-700533"></a>

## FParametricMovementSimulation::SimulationTick

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.h, строка 127 · prototype

```
void FParametricMovementSimulation::SimulationTick(const FNetSimTimeStep & TimeStep,const TNetSimInput<ParametricMovementBufferTypes> & Input,const TNetSimOutput<ParametricMovementBufferTypes> & Output)
```

[Разбор связанной реализации](symbols-0701.md#sym-700509)

<a id="sym-700534"></a>

## UParametricMovementComponent::UParametricMovementComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.h, строка 149 · prototype

```
UParametricMovementComponent::UParametricMovementComponent()
```

[Разбор связанной реализации](symbols-0701.md#sym-700510)

<a id="sym-700535"></a>

## UParametricMovementComponent::BeginPlay

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.h, строка 151 · prototype

```
void UParametricMovementComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0701.md#sym-700513)

<a id="sym-700536"></a>

## UParametricMovementComponent::TickComponent

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.h, строка 152 · prototype

```
void UParametricMovementComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0701.md#sym-700514)

<a id="sym-700537"></a>

## UParametricMovementComponent::InitializeSimulationState

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.h, строка 154 · prototype

```
void UParametricMovementComponent::InitializeSimulationState(FParametricSyncState * SyncState,FParametricAuxState * AuxState)
```

[Разбор связанной реализации](symbols-0701.md#sym-700512)

<a id="sym-700538"></a>

## UParametricMovementComponent::ProduceInput

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.h, строка 155 · prototype

```
void UParametricMovementComponent::ProduceInput(const int32 SimTimeMS,FParametricInputCmd * Cmd)
```

[Разбор связанной реализации](symbols-0701.md#sym-700515)

<a id="sym-700539"></a>

## UParametricMovementComponent::RestoreFrame

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.h, строка 156 · prototype

```
void UParametricMovementComponent::RestoreFrame(const FParametricSyncState * SyncState,const FParametricAuxState * AuxState)
```

[Разбор связанной реализации](symbols-0701.md#sym-700516)

<a id="sym-700540"></a>

## UParametricMovementComponent::FinalizeFrame

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.h, строка 157 · prototype

```
void UParametricMovementComponent::FinalizeFrame(const FParametricSyncState * SyncState,const FParametricAuxState * AuxState)
```

[Разбор связанной реализации](symbols-0701.md#sym-700517)

<a id="sym-700541"></a>

## UParametricMovementComponent::EnableInterpolationMode

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.h, строка 160 · prototype

```
void UParametricMovementComponent::EnableInterpolationMode(bool bValue)
```

[Разбор связанной реализации](symbols-0701.md#sym-700518)

<a id="sym-700542"></a>

## UParametricMovementComponent::InitializeNetworkPredictionProxy

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/ParametricMovement.h, строка 164 · prototype

```
void UParametricMovementComponent::InitializeNetworkPredictionProxy()
```

[Разбор связанной реализации](symbols-0701.md#sym-700511)

<a id="sym-700543"></a>

## operator <<

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/Springs.h, строка 9 · prototype

```
FArchive & operator <<(FArchive & Ar,FSpring & Spring)
```

[Разбор связанной реализации](symbols-0701.md#sym-700549)

<a id="sym-700544"></a>

## FSpring::FSpring

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/Springs.h, строка 18 · function

```
FSpring::FSpring()
```

AST · строки 18–27

```
19 Инициализирует — : LocalPosition(ForceInitToZero) , LocalDirection(ForceInitToZero) , TraceChannel(ECC_Visibility) , Stiffness(0.0f) , DampingStrength(0.0f) , RaycastLength(0.0f) , NaturalLength(0.0f) , PreviousLength(0.0f)
27 Пустое тело функции.
```

<a id="sym-700545"></a>

## FSpring::operator ==

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/Springs.h, строка 29 · function

```
bool FSpring::operator ==(const FSpring & Spring) const
```

AST · строки 29–39

```
31 Возвращает LocalPosition == Spring.LocalPosition && LocalDirection == Spring.LocalDirection && TraceChannel == Spring.TraceChannel && Stiffness == Spring.Stiffness && DampingStrength == Spring.DampingStrength && RaycastLength == Spring.RaycastLength && NaturalLength == Spring.NaturalLength
```

<a id="sym-700546"></a>

## FSpring::GetPreviousLength

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/Springs.h, строка 69 · function

```
float FSpring::GetPreviousLength() const
```

AST · строки 69–69

```
69 Возвращает PreviousLength
```

<a id="sym-700547"></a>

## FSpring::SetPreviousLength

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/Springs.h, строка 70 · function

```
void FSpring::SetPreviousLength(float InLength)
```

Выполняет присваивание PreviousLength из InLength. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–70

```
70 Записывает в PreviousLength значение InLength
```

<a id="sym-700548"></a>

## FSpring::ResetState

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/Springs.h, строка 71 · function

```
void FSpring::ResetState()
```

Передаёт управление SetPreviousLength с аргументами NaturalLength. Сам вызов записан как отдельная инструкция.

AST · строки 71–71

```
71 Вызывает SetPreviousLength(NaturalLength)
```

<a id="sym-700549"></a>

## operator <<

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/Public/Springs.h, строка 77 · function

```
FArchive & operator <<(FArchive & Ar,FSpring & Spring)
```

Границы Ctags · строки 77–88

```
79 Операция — Ar << Spring.LocalPosition
80 Операция — Ar << Spring.LocalDirection
81 Операция — Ar << Spring.TraceChannel
82 Операция — Ar << Spring.Stiffness
83 Операция — Ar << Spring.DampingStrength
84 Операция — Ar << Spring.RaycastLength
85 Операция — Ar << Spring.NaturalLength
87 Возвращает Ar
```

<a id="sym-700550"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Private/NetworkPredictionExtrasLatentLoadModule.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogNetworkPredictionExtrasLatentLoad,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-700551"></a>

## FNetworkPredictionExtrasLatentLoadModule::StartupModule

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Private/NetworkPredictionExtrasLatentLoadModule.cpp, строка 16 · prototype

```
void FNetworkPredictionExtrasLatentLoadModule::StartupModule()
```

[Разбор связанной реализации](symbols-0701.md#sym-700553)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-700552"></a>

## FNetworkPredictionExtrasLatentLoadModule::ShutdownModule

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Private/NetworkPredictionExtrasLatentLoadModule.cpp, строка 17 · prototype

```
void FNetworkPredictionExtrasLatentLoadModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0701.md#sym-700554)

<a id="sym-700553"></a>

## FNetworkPredictionExtrasLatentLoadModule::StartupModule

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Private/NetworkPredictionExtrasLatentLoadModule.cpp, строка 20 · function

```
void FNetworkPredictionExtrasLatentLoadModule::StartupModule()
```

Передаёт управление UE_LOGF с аргументами LogNetworkPredictionExtrasLatentLoad, Display, "STARTUP FNetworkPredictionExtrasLatentLoadModule". Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает UE_LOGF(LogNetworkPredictionExtrasLatentLoad, Display, "STARTUP FNetworkPredictionExtrasLatentLoadModule")
```

<a id="sym-700554"></a>

## FNetworkPredictionExtrasLatentLoadModule::ShutdownModule

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Private/NetworkPredictionExtrasLatentLoadModule.cpp, строка 26 · function

```
void FNetworkPredictionExtrasLatentLoadModule::ShutdownModule()
```

Передаёт управление UE_LOGF с аргументами LogNetworkPredictionExtrasLatentLoad, Display, "SHUTDOWN FNetworkPredictionExtrasLatentLoadModule". Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает UE_LOGF(LogNetworkPredictionExtrasLatentLoad, Display, "SHUTDOWN FNetworkPredictionExtrasLatentLoadModule")
```

<a id="sym-700555"></a>

## FLatentTestCue::FLatentTestCue

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Private/NetworkPredictionExtrasLatentLoadModule.cpp, строка 38 · prototype

```
FLatentTestCue::FLatentTestCue()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-700556"></a>

## FLatentTestCue::NETSIMCUE_BODY

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Private/NetworkPredictionExtrasLatentLoadModule.cpp, строка 40 · prototype

```
FLatentTestCue::NETSIMCUE_BODY()
```

[Одноимённые определения макроса](macros.md#macro-1581)

<a id="sym-700557"></a>

## FLatentTestCue::NetSerialize

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Private/NetworkPredictionExtrasLatentLoadModule.cpp, строка 46 · function

```
void FLatentTestCue::NetSerialize(FArchive & Ar)
```

AST · строки 46–48

```
47 Пустое тело функции.
```

<a id="sym-700558"></a>

## FLatentTestCue::NetIdentical

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Private/NetworkPredictionExtrasLatentLoadModule.cpp, строка 50 · function

```
bool FLatentTestCue::NetIdentical(const FLatentTestCue & Other) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–53

```
52 Возвращает true
```

<a id="sym-700559"></a>

## FLatentTestCue2::FLatentTestCue2

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Private/NetworkPredictionExtrasLatentLoadModule.cpp, строка 61 · prototype

```
FLatentTestCue2::FLatentTestCue2()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-700560"></a>

## FLatentTestCue2::NETSIMCUE_BODY

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Private/NetworkPredictionExtrasLatentLoadModule.cpp, строка 63 · prototype

```
FLatentTestCue2::NETSIMCUE_BODY()
```

[Одноимённые определения макроса](macros.md#macro-1581)

<a id="sym-700561"></a>

## FLatentTestCue2::NetSerialize

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Private/NetworkPredictionExtrasLatentLoadModule.cpp, строка 69 · function

```
void FLatentTestCue2::NetSerialize(FArchive & Ar)
```

AST · строки 69–71

```
70 Пустое тело функции.
```

<a id="sym-700562"></a>

## FLatentTestCue2::NetIdentical

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Private/NetworkPredictionExtrasLatentLoadModule.cpp, строка 73 · function

```
bool FLatentTestCue2::NetIdentical(const FLatentTestCue2 & Other) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 73–76

```
75 Возвращает true
```

<a id="sym-700563"></a>

## FLatentTestCueSet::RegisterNetSimCueTypes

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Private/NetworkPredictionExtrasLatentLoadModule.cpp, строка 85 · function

```
void FLatentTestCueSet::RegisterNetSimCueTypes(TDispatchTable & DispatchTable)
```

AST · строки 85–89

```
87 Вызывает DispatchTable.template RegisterType<FLatentTestCue>()
88 Вызывает DispatchTable.template RegisterType<FLatentTestCue2>()
```

<a id="sym-700564"></a>

## FLatentTestCueHandler::HandleCue

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Private/NetworkPredictionExtrasLatentLoadModule.cpp, строка 95 · function

```
void FLatentTestCueHandler::HandleCue(const FLatentTestCue & Cue,const FNetSimCueSystemParamemters & SystemParameters)
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-700565"></a>

## FLatentTestCueHandler::HandleCue

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Private/NetworkPredictionExtrasLatentLoadModule.cpp, строка 96 · function

```
void FLatentTestCueHandler::HandleCue(const FLatentTestCue2 & Cue,const FNetSimCueSystemParamemters & SystemParameters)
```

AST · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-700566"></a>

## NETSIMCUESET_REGISTER

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Private/NetworkPredictionExtrasLatentLoadModule.cpp, строка 99 · prototype

```
NETSIMCUESET_REGISTER(FLatentTestCueHandler,FLatentTestCueSet)
```

[Одноимённые определения макроса](macros.md#macro-1580)

<a id="sym-700567"></a>

## FLatentInputCmd::NetSerialize

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Private/NetworkPredictionExtrasLatentLoadModule.cpp, строка 107 · function

```
void FLatentInputCmd::NetSerialize(const FNetSerializeParams & P)
```

AST · строки 107–110

```
109 Операция — P.Ar << InputValue
```

<a id="sym-700568"></a>

## FLatentInputCmd::ToString

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Private/NetworkPredictionExtrasLatentLoadModule.cpp, строка 112 · function

```
void FLatentInputCmd::ToString(FAnsiStringBuilderBase & Out) const
```

Передаёт управление Out.Appendf с аргументами "InputValue: %.4f\n", InputValue. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает Out.Appendf("InputValue: %.4f\n", InputValue)
```

<a id="sym-700569"></a>

## FLatentSyncState::NetSerialize

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Private/NetworkPredictionExtrasLatentLoadModule.cpp, строка 121 · function

```
void FLatentSyncState::NetSerialize(const FNetSerializeParams & P)
```

AST · строки 121–124

```
123 Операция — P.Ar << Total
```

<a id="sym-700570"></a>

## FLatentSyncState::ShouldReconcile

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Private/NetworkPredictionExtrasLatentLoadModule.cpp, строка 127 · function

```
bool FLatentSyncState::ShouldReconcile(const FLatentSyncState & AuthorityState) const
```

AST · строки 127–131

```
129 Вызывает UE_NP_TRACE_RECONCILE(FMath::Abs<float>(Total - AuthorityState.Total) > SMALL_NUMBER, "Total:")
130 Возвращает false
```

<a id="sym-700571"></a>

## FLatentSyncState::ToString

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Private/NetworkPredictionExtrasLatentLoadModule.cpp, строка 133 · function

```
void FLatentSyncState::ToString(FAnsiStringBuilderBase & Out) const
```

Передаёт управление Out.Appendf с аргументами "Total: %.4f\n", Total. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает Out.Appendf("Total: %.4f\n", Total)
```

<a id="sym-700572"></a>

## FLatentSyncState::Interpolate

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Private/NetworkPredictionExtrasLatentLoadModule.cpp, строка 138 · function

```
void FLatentSyncState::Interpolate(const FLatentSyncState * From,const FLatentSyncState * To,float PCT)
```

AST · строки 138–141

```
140 Записывает в Total значение FMath::Lerp(From->Total, To->Total, PCT)
```

<a id="sym-700573"></a>

## FLatentAuxState::NetSerialize

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Private/NetworkPredictionExtrasLatentLoadModule.cpp, строка 147 · function

```
void FLatentAuxState::NetSerialize(const FNetSerializeParams & P)
```

AST · строки 147–150

```
149 Операция — P.Ar << Multiplier
```

<a id="sym-700574"></a>

## FLatentAuxState::ShouldReconcile

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Private/NetworkPredictionExtrasLatentLoadModule.cpp, строка 152 · function

```
bool FLatentAuxState::ShouldReconcile(const FLatentAuxState & Authority) const
```

AST · строки 152–156

```
154 Вызывает UE_NP_TRACE_RECONCILE(FMath::Abs<float>(Multiplier - Authority.Multiplier) > SMALL_NUMBER, "Multiplier:")
155 Возвращает false
```

<a id="sym-700575"></a>

## FLatentAuxState::ToString

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Private/NetworkPredictionExtrasLatentLoadModule.cpp, строка 158 · function

```
void FLatentAuxState::ToString(FAnsiStringBuilderBase & Out) const
```

Передаёт управление Out.Appendf с аргументами "Multiplier: %.4f\n", Multiplier. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает Out.Appendf("Multiplier: %.4f\n", Multiplier)
```

<a id="sym-700576"></a>

## FLatentAuxState::Interpolate

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Private/NetworkPredictionExtrasLatentLoadModule.cpp, строка 163 · function

```
void FLatentAuxState::Interpolate(const FLatentAuxState * From,const FLatentAuxState * To,float PCT)
```

AST · строки 163–166

```
165 Записывает в Multiplier значение FMath::Lerp(From->Multiplier, To->Multiplier, PCT)
```

<a id="sym-700577"></a>

## FLatentNetworkSimulation::SimulationTick

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Private/NetworkPredictionExtrasLatentLoadModule.cpp, строка 176 · function

```
void FLatentNetworkSimulation::SimulationTick(const FNetSimTimeStep & TimeStep,const TNetSimInput<TLatentNetworkSimulationBufferTypes> & Input,const TNetSimOutput<TLatentNetworkSimulationBufferTypes> & Output)
```

AST · строки 176–176

```
176 Пустое тело функции.
```

<a id="sym-700578"></a>

## FLatentSimDriver::InitializeSimulationState

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Private/NetworkPredictionExtrasLatentLoadModule.cpp, строка 182 · function

```
void FLatentSimDriver::InitializeSimulationState(FLatentSyncState * Sync,FLatentAuxState * Aux)
```

AST · строки 182–182

```
182 Пустое тело функции.
```

<a id="sym-700579"></a>

## FLatentSimDriver::ProduceInput

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Private/NetworkPredictionExtrasLatentLoadModule.cpp, строка 183 · function

```
void FLatentSimDriver::ProduceInput(const int32 DeltaTimeMS,FLatentInputCmd * Cmd)
```

AST · строки 183–183

```
183 Пустое тело функции.
```

<a id="sym-700580"></a>

## FLatentSimDriver::FinalizeFrame

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Private/NetworkPredictionExtrasLatentLoadModule.cpp, строка 184 · function

```
void FLatentSimDriver::FinalizeFrame(const FLatentSyncState * Sync,const FLatentAuxState * Aux)
```

AST · строки 184–184

```
184 Пустое тело функции.
```

<a id="sym-700581"></a>

## FLatentNetworkModelDef::NP_MODEL_BODY

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Private/NetworkPredictionExtrasLatentLoadModule.cpp, строка 191 · prototype

```
FLatentNetworkModelDef::NP_MODEL_BODY()
```

[Одноимённые определения макроса](macros.md#macro-1585)

<a id="sym-700582"></a>

## FLatentNetworkModelDef::GetName

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Private/NetworkPredictionExtrasLatentLoadModule.cpp, строка 197 · function

```
const TCHAR * FLatentNetworkModelDef::GetName()
```

Возвращает результат TEXT с аргументами "LatentNetSim". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает TEXT("LatentNetSim")
```

<a id="sym-700583"></a>

## NP_MODEL_REGISTER

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Private/NetworkPredictionExtrasLatentLoadModule.cpp, строка 200 · prototype

```
NP_MODEL_REGISTER(FLatentNetworkModelDef)
```

[Одноимённые определения макроса](macros.md#macro-1586)

<a id="sym-700584"></a>

## INetworkPredictionExtrasLatentLoadModule::Get

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Public/NetworkPredictionExtrasLatentLoadModule.h, строка 19 · function

```
INetworkPredictionExtrasLatentLoadModule & INetworkPredictionExtrasLatentLoadModule::Get()
```

Границы Ctags · строки 19–22

```
21 Возвращает FModuleManager::LoadModuleChecked<INetworkPredictionExtrasLatentLoadModule>( "NetworkPredictionExtrasLatentLoad" )
```

<a id="sym-700585"></a>

## INetworkPredictionExtrasLatentLoadModule::IsAvailable

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Public/NetworkPredictionExtrasLatentLoadModule.h, строка 24 · function

```
bool INetworkPredictionExtrasLatentLoadModule::IsAvailable()
```

AST · строки 24–27

```
26 Возвращает FModuleManager::Get().IsModuleLoaded( "NetworkPredictionExtrasLatentLoad" )
```

<a id="sym-700586"></a>

## UNetworkPredictionExtrasLatentLoadStubObject::UNetworkPredictionExtrasLatentLoadStubObject

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/Public/NetworkPredictionExtrasLatentLoadModule.h, строка 36 · function

```
UNetworkPredictionExtrasLatentLoadStubObject::UNetworkPredictionExtrasLatentLoadStubObject()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-700587"></a>

## FNetworkPredictionAnalyzer::FNetworkPredictionAnalyzer

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionAnalyzer.cpp, строка 22 · function

```
FNetworkPredictionAnalyzer::FNetworkPredictionAnalyzer(TraceServices::IAnalysisSession & InSession,FNetworkPredictionProvider & InNetworkPredictionProvider)
```

AST · строки 22–26

```
23 Инициализирует — : Session(InSession) , NetworkPredictionProvider(InNetworkPredictionProvider)
25 Пустое тело функции.
```

<a id="sym-700588"></a>

## FNetworkPredictionAnalyzer::OnAnalysisBegin

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionAnalyzer.cpp, строка 28 · function

```
void FNetworkPredictionAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 28–63

```
30 Объявляет — auto& Builder = Context.InterfaceBuilder;
32 Вызывает Builder.RouteEvent(RouteId_SimulationScope, "NetworkPrediction", "SimulationScope")
33 Вызывает Builder.RouteEvent(RouteId_SimulationCreated, "NetworkPrediction", "SimulationCreated")
34 Вызывает Builder.RouteEvent(RouteId_SimulationConfig, "NetworkPrediction", "SimulationConfig")
36 Вызывает Builder.RouteEvent(RouteId_WorldFrameStart, "NetworkPrediction", "WorldFrameStart")
37 Вызывает Builder.RouteEvent(RouteId_PieBegin, "NetworkPrediction", "PieBegin")
38 Вызывает Builder.RouteEvent(RouteId_Version, "NetworkPrediction", "Version")
39 Вызывает Builder.RouteEvent(RouteId_WorldPreInit, "NetworkPrediction", "WorldPreInit")
40 Вызывает Builder.RouteEvent(RouteId_SystemFault, "NetworkPrediction", "SystemFault")
42 Вызывает Builder.RouteEvent(RouteId_Tick, "NetworkPrediction", "Tick")
43 Вызывает Builder.RouteEvent(RouteId_SimTick, "NetworkPrediction", "SimTick")
44 Вызывает Builder.RouteEvent(RouteId_SimulationState, "NetworkPrediction", "SimState")
46 Вызывает Builder.RouteEvent(RouteId_NetRecv, "NetworkPrediction", "NetRecv")
47 Вызывает Builder.RouteEvent(RouteId_ShouldReconcile, "NetworkPrediction", "ShouldReconcile")
48 Вызывает Builder.RouteEvent(RouteId_Reconcile, "NetworkPrediction", "Reconcile")
49 Вызывает Builder.RouteEvent(RouteId_RollbackInject, "NetworkPrediction", "RollbackInject")
51 Вызывает Builder.RouteEvent(RouteId_PushInputFrame, "NetworkPrediction", "PushInputFrame")
52 Вызывает Builder.RouteEvent(RouteId_FixedTickOffset, "NetworkPrediction", "FixedTickOffset")
54 Вызывает Builder.RouteEvent(RouteId_ProduceInput, "NetworkPrediction", "ProduceInput")
55 Вызывает Builder.RouteEvent(RouteId_BufferedInput, "NetworkPrediction", "BufferedInput")
57 Вызывает Builder.RouteEvent(RouteId_OOBStateMod, "NetworkPrediction", "OOBStateMod")
59 Вызывает Builder.RouteEvent(RouteId_InputCmd, "NetworkPrediction", "InputCmd")
60 Вызывает Builder.RouteEvent(RouteId_SyncState, "NetworkPrediction", "SyncState")
61 Вызывает Builder.RouteEvent(RouteId_AuxState, "NetworkPrediction", "AuxState")
62 Вызывает Builder.RouteEvent(RouteId_PhysicsState, "NetworkPrediction", "PhysicsState")
```

<a id="sym-700589"></a>

## FNetworkPredictionAnalyzer::OnAnalysisEnd

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionAnalyzer.cpp, строка 65 · function

```
void FNetworkPredictionAnalyzer::OnAnalysisEnd()
```

AST · строки 65–67

```
66 Пустое тело функции.
```

<a id="sym-700590"></a>

## FNetworkPredictionAnalyzer::OnEvent

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionAnalyzer.cpp, строка 69 · function

```
bool FNetworkPredictionAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 69–348

```
71 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FNetworkPredictionAnalyzer"))
73 Объявляет — TraceServices::FAnalysisSessionEditScope _(Session);
74 Объявляет — const auto& EventData = Context.EventData;
76 Объявляет — auto ParseUserState = [&EventData, &Context, this](ENP_UserState Type) { FThreadState& ThreadState = GetThreadState(Context.ThreadInfo.GetId()); FString Value = TraceServices::FTraceAnalyzerUtils::LegacyAttachmentString<ANSICHAR>("Value", Context); NetworkPredictionProvider.WriteUserState(ThreadState.TraceID, ThreadState.PendingWriteFrame, this->EngineFrameNumber, Type, ThreadState.PendingUserStateSource, Session.StoreString(*Value)); };
84 Объявляет — bool bUnhandled = false;
85 Выбор ветви — switch (RouteId)
87   Ветка RouteId_SimulationScope
89     Объявляет — FThreadState& ThreadState = GetThreadState(Context.ThreadInfo.GetId());
90     Записывает в ThreadState.TraceID значение EventData.GetValue<int32>("TraceID")
91     Выходит из ближайшего цикла или switch — break;
94   Ветка RouteId_SimulationState
97     Объявляет — FThreadState& ThreadState = GetThreadState(Context.ThreadInfo.GetId());
99     Записывает в ThreadState.TraceID значение EventData.GetValue<int32>("TraceID")
100     Записывает в ThreadState.PendingWriteFrame значение ThreadState.TickOutputFrame
101     Записывает в ThreadState.PendingUserStateSource значение ENP_UserStateSource::SimTick
102     Выходит из ближайшего цикла или switch — break;
105   Ветка RouteId_SimulationCreated
107     Объявляет — FThreadState& ThreadState = GetThreadState(Context.ThreadInfo.GetId());
109     Записывает в ThreadState.TraceID значение EventData.GetValue<int32>("TraceID")
111     Объявляет — FSimulationData::FConst& ConstData = NetworkPredictionProvider.WriteSimulationCreated(ThreadState.TraceID);
112     Записывает в ConstData.DebugName значение TraceServices::FTraceAnalyzerUtils::LegacyAttachmentString<ANSICHAR>("DebugName", Context)
113     Записывает в ConstData.ID.SimID значение EventData.GetValue<uint32>("SimulationID")
114     Выходит из ближайшего цикла или switch — break;
117   Ветка RouteId_SimulationConfig
119     Объявляет — FThreadState& ThreadState = GetThreadState(Context.ThreadInfo.GetId());
120     Записывает в ThreadState.TraceID значение EventData.GetValue<int32>("TraceID")
122     Вызывает ensure(EngineFrameNumber > 0)
124     Вызывает NetworkPredictionProvider.WriteSimulationConfig(ThreadState.TraceID, EngineFrameNumber, (ENP_NetRole)EventData.GetValue<uint8>("NetRole"), (bool)EventData.GetValue<uint8>("bHasNetConnection"), (ENP_TickingPolicy)EventData.GetValue<uint8>("TickingPolicy"), (ENP_NetworkLOD)EventData.GetValue<uint8>("NetworkLOD"), EventData.GetValue<int32>("ServiceMask"))
131     Выходит из ближайшего цикла или switch — break;
134   Ветка RouteId_WorldFrameStart
136     Записывает в EngineFrameNumber значение EventData.GetValue<uint64>("EngineFrameNumber")
137     Записывает в DeltaTimeSeconds значение EventData.GetValue<float>("DeltaTimeSeconds")
138     Выходит из ближайшего цикла или switch — break;
141   Ветка RouteId_PieBegin
143     Записывает в EngineFrameNumber значение EventData.GetValue<uint64>("EngineFrameNumber")
144     Вызывает NetworkPredictionProvider.WritePIEStart()
145     Выходит из ближайшего цикла или switch — break;
148   Ветка RouteId_Version
150     Объявляет — const uint32 Version = EventData.GetValue<uint32>("Version");
151     Вызывает NetworkPredictionProvider.SetNetworkPredictionTraceVersion(Version)
152     Выходит из ближайшего цикла или switch — break;
155   Ветка RouteId_WorldPreInit
157     Записывает в EngineFrameNumber значение EventData.GetValue<uint64>("EngineFrameNumber")
158     Выходит из ближайшего цикла или switch — break;
161   Ветка RouteId_SystemFault
163     Вызывает ensure(EngineFrameNumber > 0)
165     Объявляет — FThreadState& ThreadState = GetThreadState(Context.ThreadInfo.GetId());
167     Объявляет — FString Message = TraceServices::FTraceAnalyzerUtils::LegacyAttachmentString<WIDECHAR>("Message", Context);
168     Объявляет — const TCHAR* StoredString = Session.StoreString(*Message);
169     Вызывает ensureMsgf(ThreadState.TraceID > 0, TEXT("Invalid TraceID when analyzing SystemFault: %s"), StoredString)
171     Вызывает NetworkPredictionProvider.WriteSystemFault( ThreadState.TraceID, EngineFrameNumber, StoredString)
175     Выходит из ближайшего цикла или switch — break;
178   Ветка RouteId_Tick
180     Объявляет — FThreadState& ThreadState = GetThreadState(Context.ThreadInfo.GetId());
182     Записывает в ThreadState.TickStartMS значение EventData.GetValue<int32>("StartMS")
183     Записывает в ThreadState.TickDeltaMS значение EventData.GetValue<int32>("DeltaMS")
184     Записывает в ThreadState.TickOutputFrame значение EventData.GetValue<int32>("OutputFrame")
185     Выходит из ближайшего цикла или switch — break;
188   Ветка RouteId_SimTick
190     Объявляет — FThreadState& ThreadState = GetThreadState(Context.ThreadInfo.GetId());
192     Записывает в ThreadState.TraceID значение EventData.GetValue<int32>("TraceID")
194     Объявляет — FSimulationData::FTick TickData;
195     Записывает в TickData.EngineFrame значение EngineFrameNumber
196     Записывает в TickData.StartMS значение ThreadState.TickStartMS
197     Записывает в TickData.EndMS значение ThreadState.TickStartMS + ThreadState.TickDeltaMS
198     Записывает в TickData.OutputFrame значение ThreadState.TickOutputFrame
199     Записывает в TickData.LocalOffsetFrame значение ThreadState.TickLocalOffsetFrame
201     Вызывает NetworkPredictionProvider.WriteSimulationTick(ThreadState.TraceID, MoveTemp(TickData))
203     Записывает в ThreadState.PendingWriteFrame значение ThreadState.TickOutputFrame
204     Записывает в ThreadState.PendingUserStateSource значение ENP_UserStateSource::SimTick
206     Вызывает ensure(ThreadState.PendingWriteFrame >= 0)
207     Выходит из ближайшего цикла или switch — break;
210   Ветка RouteId_InputCmd
212     Вызывает ParseUserState(ENP_UserState::Input)
213     Выходит из ближайшего цикла или switch — break;
215   Ветка RouteId_SyncState
217     Вызывает ParseUserState(ENP_UserState::Sync)
218     Выходит из ближайшего цикла или switch — break;
220   Ветка RouteId_AuxState
222     Вызывает ParseUserState(ENP_UserState::Aux)
223     Выходит из ближайшего цикла или switch — break;
226   Ветка RouteId_PhysicsState
228     Вызывает ParseUserState(ENP_UserState::Physics)
229     Выходит из ближайшего цикла или switch — break;
232   Ветка RouteId_NetRecv
234     Объявляет — FThreadState& ThreadState = GetThreadState(Context.ThreadInfo.GetId());
235     Вызывает ensure(EngineFrameNumber > 0)
236     Вызывает ensure(ThreadState.TraceID > 0)
238     Записывает в ThreadState.PendingUserStateSource значение ENP_UserStateSource::NetRecv
239     Записывает в ThreadState.PendingWriteFrame значение EventData.GetValue<int32>("Frame")
240     Вызывает ensure(ThreadState.PendingWriteFrame >= 0)
242     Объявляет — FSimulationData::FNetSerializeRecv NetRecv;
243     Записывает в NetRecv.EngineFrame значение EngineFrameNumber
244     Записывает в NetRecv.SimTimeMS значение EventData.GetValue<int32>("TimeMS")
245     Записывает в NetRecv.Frame значение ThreadState.PendingWriteFrame
247     Вызывает NetworkPredictionProvider.WriteNetRecv(ThreadState.TraceID, MoveTemp(NetRecv))
248     Выходит из ближайшего цикла или switch — break;
251   Ветка RouteId_ShouldReconcile
253     Объявляет — const FThreadState& ThreadState = GetThreadState(Context.ThreadInfo.GetId());
256     Объявляет — const int32 ReconcileTraceID = EventData.GetValue<int32>("TraceID");
257     Вызывает ensure(ThreadState.TraceID == ReconcileTraceID)
259     Вызывает NetworkPredictionProvider.WriteReconcile(ThreadState.TraceID, ThreadState.TickLocalOffsetFrame, ThreadState.bLocalOffsetFrameChanged)
260     Выходит из ближайшего цикла или switch — break;
263   Ветка RouteId_Reconcile
265     Объявляет — const FThreadState& ThreadState = GetThreadState(Context.ThreadInfo.GetId());
268     Вызывает ensure(ThreadState.TraceID > 0)
270     Объявляет — FString UserString = TraceServices::FTraceAnalyzerUtils::LegacyAttachmentString<ANSICHAR>("UserString", Context);
271     Вызывает NetworkPredictionProvider.WriteReconcileStr(ThreadState.TraceID, Session.StoreString(*UserString))
272     Выходит из ближайшего цикла или switch — break;
275   Ветка RouteId_RollbackInject
277     Объявляет — FThreadState& ThreadState = GetThreadState(Context.ThreadInfo.GetId());
281     Объявляет — const int32 RollbackInjectTraceID = EventData.GetValue<int32>("TraceID");
282     Записывает в ThreadState.TraceID значение RollbackInjectTraceID
283     Вызывает NetworkPredictionProvider.WriteNetCommit(RollbackInjectTraceID)
284     Выходит из ближайшего цикла или switch — break;
287   Ветка RouteId_PushInputFrame
289     Объявляет — FThreadState& ThreadState = GetThreadState(Context.ThreadInfo.GetId());
291     Записывает в ThreadState.PendingWriteFrame значение EventData.GetValue<int32>("Frame")
292     Вызывает ensure(ThreadState.PendingWriteFrame >= 0)
294     Выходит из ближайшего цикла или switch — break;
297   Ветка RouteId_FixedTickOffset
299     Объявляет — FThreadState& ThreadState = GetThreadState(Context.ThreadInfo.GetId());
301     Записывает в ThreadState.TickLocalOffsetFrame значение EventData.GetValue<int32>("Offset")
302     Записывает в ThreadState.bLocalOffsetFrameChanged значение EventData.GetValue<bool>("Changed")
303     Выходит из ближайшего цикла или switch — break;
306   Ветка RouteId_BufferedInput
308     Объявляет — const FThreadState& ThreadState = GetThreadState(Context.ThreadInfo.GetId());
310     Вызывает ensureMsgf(ThreadState.TraceID > 0, TEXT("Invalid TraceID when analyzing BufferedInput."))
311     Вызывает NetworkPredictionProvider.WriteBufferedInput(ThreadState.TraceID, EventData.GetValue<int32>("NumBufferedFrames"), EventData.GetValue<bool>("bFault"))
313     Выходит из ближайшего цикла или switch — break;
316   Ветка RouteId_ProduceInput
318     Объявляет — FThreadState& ThreadState = GetThreadState(Context.ThreadInfo.GetId());
319     Записывает в ThreadState.TraceID значение EventData.GetValue<int32>("TraceID")
320     Записывает в ThreadState.PendingUserStateSource значение ENP_UserStateSource::ProduceInput
321     Вызывает NetworkPredictionProvider.WriteProduceInput(ThreadState.TraceID)
322     Выходит из ближайшего цикла или switch — break;
325   Ветка RouteId_OOBStateMod
327     Объявляет — FThreadState& ThreadState = GetThreadState(Context.ThreadInfo.GetId());
329     Записывает в ThreadState.TraceID значение EventData.GetValue<int32>("TraceID")
330     Записывает в ThreadState.PendingWriteFrame значение EventData.GetValue<int32>("Frame")
331     Вызывает ensure(ThreadState.PendingWriteFrame >= 0)
333     Записывает в ThreadState.PendingUserStateSource значение ENP_UserStateSource::OOB
334     Вызывает NetworkPredictionProvider.WriteOOBStateMod(ThreadState.TraceID)
336     Объявляет — FString Source = TraceServices::FTraceAnalyzerUtils::LegacyAttachmentString<ANSICHAR>("Source", Context);
337     Вызывает NetworkPredictionProvider.WriteOOBStateModStr(ThreadState.TraceID, Session.StoreString(Source))
338     Выходит из ближайшего цикла или switch — break;
342 Если (!bUnhandled)
344   Вызывает NetworkPredictionProvider.IncrementDataCounter()
347 Возвращает true
```

<a id="sym-700591"></a>

## FNetworkPredictionAnalyzer::OnEvent::__anon7a6eaceb0102

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionAnalyzer.cpp, строка 77 · function

```
FNetworkPredictionAnalyzer::OnEvent::__anon7a6eaceb0102(ENP_UserState Type)
```

Лямбда AST · строки 77–82

```
76 Захват лямбды — [&EventData, &Context, this]
78 Объявляет — FThreadState& ThreadState = GetThreadState(Context.ThreadInfo.GetId());
80 Объявляет — FString Value = TraceServices::FTraceAnalyzerUtils::LegacyAttachmentString<ANSICHAR>("Value", Context);
81 Вызывает NetworkPredictionProvider.WriteUserState(ThreadState.TraceID, ThreadState.PendingWriteFrame, this->EngineFrameNumber, Type, ThreadState.PendingUserStateSource, Session.StoreString(*Value))
```

<a id="sym-700592"></a>

## FNetworkPredictionAnalyzer::GetThreadState

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionAnalyzer.cpp, строка 350 · function

```
FNetworkPredictionAnalyzer::FThreadState & FNetworkPredictionAnalyzer::GetThreadState(uint32 ThreadId)
```

Границы Ctags · строки 350–359

```
352 Объявляет — FThreadState* ThreadState = ThreadStatesMap.FindRef(ThreadId);
353 Если (!ThreadState)
355   Записывает в ThreadState значение new FThreadState()
356   Вызывает ThreadStatesMap.Add(ThreadId, ThreadState)
358 Возвращает *ThreadState
```

<a id="sym-700593"></a>

## FNetworkPredictionAnalyzer::FNetworkPredictionAnalyzer

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionAnalyzer.h, строка 23 · prototype

```
FNetworkPredictionAnalyzer::FNetworkPredictionAnalyzer(TraceServices::IAnalysisSession & InSession,FNetworkPredictionProvider & InNetworkPredictionProvider)
```

[Разбор связанной реализации](symbols-0701.md#sym-700587)

<a id="sym-700594"></a>

## FNetworkPredictionAnalyzer::OnAnalysisBegin

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionAnalyzer.h, строка 25 · prototype

```
void FNetworkPredictionAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0701.md#sym-700588)

<a id="sym-700595"></a>

## FNetworkPredictionAnalyzer::OnAnalysisEnd

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionAnalyzer.h, строка 26 · prototype

```
void FNetworkPredictionAnalyzer::OnAnalysisEnd()
```

[Разбор связанной реализации](symbols-0701.md#sym-700589)

<a id="sym-700596"></a>

## FNetworkPredictionAnalyzer::OnEvent

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionAnalyzer.h, строка 27 · prototype

```
bool FNetworkPredictionAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0701.md#sym-700590)

<a id="sym-700597"></a>

## FNetworkPredictionAnalyzer::GetThreadState

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionAnalyzer.h, строка 71 · prototype

```
FThreadState & FNetworkPredictionAnalyzer::GetThreadState(uint32 ThreadId)
```

[Разбор связанной реализации](symbols-0701.md#sym-700592)

<a id="sym-700598"></a>

## FNetworkPredictionInsightsModule::StartupModule

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionInsightsModule.cpp, строка 31 · function

```
void FNetworkPredictionInsightsModule::StartupModule()
```

AST · строки 31–130

```
33 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/NetworkPredictionInsights"))
35 Вызывает IModularFeatures::Get().RegisterModularFeature(TraceServices::ModuleFeatureName, &NetworkPredictionTraceModule)
37 Вызывает FNetworkPredictionInsightsManager::Initialize()
38 Объявляет — IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
40 Объявляет — bool bShouldStartNetworkTrace = false;
42 Объявляет — FString EnabledChannels;
43 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-trace="), EnabledChannels, false)
44 Вызывает UE::String::ParseTokens(EnabledChannels, TEXT(","), [&bShouldStartNetworkTrace](FStringView Token) { if (Token.Compare(TEXT("NetworkPrediction"), ESearchCase::IgnoreCase) == 0 || Token.Compare(TEXT("NP"), ESearchCase::IgnoreCase) == 0) { bShouldStartNetworkTrace = true; } })
55 Если (!GIsEditor)
57   Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(TEXT("NetworkPredictionInsights"), 0.0f, [&UnrealInsightsModule](float DeltaTime) { QUICK_SCOPE_CYCLE_COUNTER(STAT_FNetworkPredictionInsightsModule_Tick); auto SessionPtr = UnrealInsightsModule.GetAnalysisSession(); if (SessionPtr.IsValid()) { TraceServices::FAnalysisSessionReadScope SessionReadScope(*SessionPtr.Get()); if (const INetworkPredictionProvider* NetworkPredictionProvider = ReadNetworkPredictionProvider(*SessionPtr.Get())) { auto NetworkPredictionTraceVersion = NetworkPredictionProvider->GetNetworkPredictionTraceVersion(); if (NetworkPredictionTraceVersion > 0) { static bool HasSpawnedTab = false; if (!HasSpawnedTab && FGlobalTabmanager::Get()->HasTabSpawner(FNetworkPredictionInsightsModule::InsightsTabName)) { HasSpawnedTab = true; FGlobalTabmanager::Get()->TryInvokeTab(FNetworkPredictionInsightsModule::InsightsTabName); } } } } return true; })
85 Объявляет — FTabSpawnerEntry& TabSpawnerEntry = FGlobalTabmanager::Get()->RegisterNomadTabSpawner(FNetworkPredictionInsightsModule::InsightsTabName, FOnSpawnTab::CreateLambda([bShouldStartNetworkTrace](const FSpawnTabArgs& Args) { LLM_SCOPE_BYNAME(TEXT("Insights/NetworkPredictionInsights")); if (bShouldStartNetworkTrace) { StartNetworkTrace(); } const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab); TSharedRef<SNPWindow> Window = SNew(SNPWindow, DockTab, Args.GetOwnerWindow()); DockTab->SetContent(Window); return DockTab; })) .SetDisplayName(NSLOCTEXT("FNetworkPredictionInsightsModule", "NetworkPredictionTabTitle", "Network Prediction Insights")) .SetTooltipText(NSLOCTEXT("FNetworkPredictionInsightsModule", "FilteringTabTooltip", "Opens the Network Prediction Insights tab.")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "ProfilerCommand.StatsProfiler.Small"));
107 Вызывает TabSpawnerEntry.SetGroup(WorkspaceMenu::GetMenuStructure().GetToolsCategory())
111 Ветка препроцессора — #if WITH_EDITOR
112   Если (!IsRunningCommandlet() && bShouldStartNetworkTrace)
116     Записывает в StoreServiceHandle значение FCoreDelegates::OnFEngineLoopInitComplete.AddLambda([this] { LLM_SCOPE_BYNAME(TEXT("Insights/NetworkPredictionInsights")); IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights"); if (!UnrealInsightsModule.GetStoreClient()) { UE_LOGF(LogCore, Display, "NetworkPredictionInsights module auto-connecting to local trace server..."); UnrealInsightsModule.ConnectToStore(TEXT("127.0.0.1")); UnrealInsightsModule.CreateSessionViewer(false); } })
```

<a id="sym-700599"></a>

## FNetworkPredictionInsightsModule::StartupModule::__anon4a8f28d40102

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionInsightsModule.cpp, строка 44 · function

```
FNetworkPredictionInsightsModule::StartupModule::__anon4a8f28d40102(FStringView Token)
```

Лямбда AST · строки 44–49

```
44 Захват лямбды — [&bShouldStartNetworkTrace]
45 Если (Token.Compare(TEXT("NetworkPrediction"), ESearchCase::IgnoreCase) == 0 || Token.Compare(TEXT("NP"), ESearchCase::IgnoreCase) == 0)
47   Записывает в bShouldStartNetworkTrace значение true
```

<a id="sym-700600"></a>

## FNetworkPredictionInsightsModule::StartupModule::__anon4a8f28d40202

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionInsightsModule.cpp, строка 58 · function

```
FNetworkPredictionInsightsModule::StartupModule::__anon4a8f28d40202(float DeltaTime)
```

Лямбда AST · строки 58–81

```
57 Захват лямбды — [&UnrealInsightsModule]
59 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FNetworkPredictionInsightsModule_Tick)
60 Объявляет — auto SessionPtr = UnrealInsightsModule.GetAnalysisSession();
61 Если (SessionPtr.IsValid())
63   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*SessionPtr.Get());
64   Если (const INetworkPredictionProvider* NetworkPredictionProvider = ReadNetworkPredictionProvider(*SessionPtr.Get()))
66     Объявляет — auto NetworkPredictionTraceVersion = NetworkPredictionProvider->GetNetworkPredictionTraceVersion();
68     Если (NetworkPredictionTraceVersion > 0)
70       Объявляет — static bool HasSpawnedTab = false;
71       Если (!HasSpawnedTab && FGlobalTabmanager::Get()->HasTabSpawner(FNetworkPredictionInsightsModule::InsightsTabName))
73         Записывает в HasSpawnedTab значение true
74         Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FNetworkPredictionInsightsModule::InsightsTabName)
80 Возвращает true
```

<a id="sym-700601"></a>

## FNetworkPredictionInsightsModule::StartupModule::__anon4a8f28d40302

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionInsightsModule.cpp, строка 87 · function

```
FNetworkPredictionInsightsModule::StartupModule::__anon4a8f28d40302(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 87–101

```
86 Захват лямбды — [bShouldStartNetworkTrace]
88 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/NetworkPredictionInsights"))
90 Если (bShouldStartNetworkTrace)
92   Вызывает StartNetworkTrace()
95 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab);
98 Объявляет — TSharedRef<SNPWindow> Window = SNew(SNPWindow, DockTab, Args.GetOwnerWindow());
99 Вызывает DockTab->SetContent(Window)
100 Возвращает DockTab
```

<a id="sym-700602"></a>

## FNetworkPredictionInsightsModule::StartupModule::__anon4a8f28d40402

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionInsightsModule.cpp, строка 117 · function

```
FNetworkPredictionInsightsModule::StartupModule::__anon4a8f28d40402
```

Лямбда AST · строки 117–127

```
116 Захват лямбды — [this]
118 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/NetworkPredictionInsights"))
119 Объявляет — IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
121 Если (!UnrealInsightsModule.GetStoreClient())
123   Вызывает UE_LOGF(LogCore, Display, "NetworkPredictionInsights module auto-connecting to local trace server...")
124   Вызывает UnrealInsightsModule.ConnectToStore(TEXT("127.0.0.1"))
125   Вызывает UnrealInsightsModule.CreateSessionViewer(false)
```

<a id="sym-700603"></a>

## FNetworkPredictionInsightsModule::ShutdownModule

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionInsightsModule.cpp, строка 132 · function

```
void FNetworkPredictionInsightsModule::ShutdownModule()
```

AST · строки 132–144

```
134 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/NetworkPredictionInsights"))
136 Если (StoreServiceHandle.IsValid())
138   Вызывает FCoreDelegates::OnFEngineLoopInitComplete.Remove(StoreServiceHandle)
141 Вызывает FTSTicker::RemoveTicker(TickerHandle)
143 Вызывает IModularFeatures::Get().UnregisterModularFeature(TraceServices::ModuleFeatureName, &NetworkPredictionTraceModule)
```

<a id="sym-700604"></a>

## FNetworkPredictionInsightsModule::StartNetworkTrace

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionInsightsModule.cpp, строка 146 · function

```
void FNetworkPredictionInsightsModule::StartNetworkTrace()
```

AST · строки 146–159

```
148 Ветка препроцессора — #if WITH_EDITOR
149   Вызывает UE::Trace::ToggleChannel(TEXT("NetworkPredictionChannel"), true)
151   Объявляет — const bool bConnected = FTraceAuxiliary::Start( FTraceAuxiliary::EConnectionType::Network, TEXT("127.0.0.1"), nullptr);
156   Объявляет — IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
157   Вызывает UnrealInsightsModule.StartAnalysisForLastLiveSession()
```

<a id="sym-700605"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionInsightsModule.cpp, строка 161 · prototype

```
IMPLEMENT_MODULE(FNetworkPredictionInsightsModule,NetworkPredictionInsights)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-700606"></a>

## FNetworkPredictionInsightsModule::StartupModule

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionInsightsModule.h, строка 24 · prototype

```
void FNetworkPredictionInsightsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0701.md#sym-700598)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-700607"></a>

## FNetworkPredictionInsightsModule::ShutdownModule

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionInsightsModule.h, строка 25 · prototype

```
void FNetworkPredictionInsightsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0701.md#sym-700603)

<a id="sym-700608"></a>

## FNetworkPredictionInsightsModule::StartNetworkTrace

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionInsightsModule.h, строка 28 · prototype

```
void FNetworkPredictionInsightsModule::StartNetworkTrace()
```

[Разбор связанной реализации](symbols-0701.md#sym-700604)

<a id="sym-700609"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogNetworkPredictionTraceProvider,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-700610"></a>

## FNetworkPredictionProvider::FNetworkPredictionProvider

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.cpp, строка 11 · function

```
FNetworkPredictionProvider::FNetworkPredictionProvider(TraceServices::IAnalysisSession & InSession)
```

AST · строки 11–15

```
12 Инициализирует — : Session(InSession)
13 Пустое тело функции.
```

<a id="sym-700611"></a>

## FNetworkPredictionProvider::SetNetworkPredictionTraceVersion

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.cpp, строка 17 · function

```
void FNetworkPredictionProvider::SetNetworkPredictionTraceVersion(uint32 Version)
```

AST · строки 17–21

```
19 Вызывает Session.WriteAccessCheck()
20 Записывает в NetworkPredictionTraceVersion значение Version
```

<a id="sym-700612"></a>

## FNetworkPredictionProvider::WriteSimulationCreated

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.cpp, строка 25 · function

```
FSimulationData::FConst & FNetworkPredictionProvider::WriteSimulationCreated(int32 TraceID)
```

Границы Ctags · строки 25–30

```
27 Объявляет — FSimulationData::FConst& SimulationConstData = FindOrAdd(TraceID)->ConstData;
28 Записывает в SimulationConstData.ID.PIESession значение PIESessionCounter
29 Возвращает SimulationConstData
```

<a id="sym-700613"></a>

## FNetworkPredictionProvider::WriteSimulationTick

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.cpp, строка 32 · function

```
void FNetworkPredictionProvider::WriteSimulationTick(int32 TraceID,FSimulationData::FTick && InTick)
```

AST · строки 32–137

```
34 Объявляет — FSimulationData& SimulationData = FindChecked(TraceID).Get();
36 Вызывает SimulationData.Analysis.PendingCommitUserStates.Reset()
43 Если (SimulationData.Ticks.Num() > 0)
45   Цикл — for (auto It = SimulationData.Ticks.GetIterator(); It; ++It)
47     Объявляет — FSimulationData::FTick& Tick = const_cast<FSimulationData::FTick&>(*It);
48     Если (InTick.StartMS < Tick.EndMS && Tick.TrashedEngineFrame == 0)
50       Записывает в Tick.TrashedEngineFrame значение InTick.EngineFrame
56 Объявляет — FSimulationData::FTick& NewTick = SimulationData.Ticks.PushBack();
57 Записывает в NewTick значение MoveTemp(InTick)
59 Записывает в NewTick.NumBufferedInputCmds значение SimulationData.Analysis.NumBufferedInputCmds
60 Записывает в NewTick.bInputFault значение SimulationData.Analysis.bInputFault
61 Записывает в NewTick.ReconcileStr значение SimulationData.Analysis.PendingReconcileStr
62 Записывает в NewTick.bReconcileDueToOffsetChange значение SimulationData.Analysis.bLocalFrameOffsetChanged
63 Записывает в NewTick.LocalOffsetFrame значение SimulationData.Analysis.LocalFrameOffset
64 Записывает в SimulationData.Analysis.PendingReconcileStr значение nullptr
65 Записывает в SimulationData.Analysis.bLocalFrameOffsetChanged значение false
68 Если (NewTick.StartMS < SimulationData.Analysis.MaxTickSimTimeMS)
70   Записывает в NewTick.bRepredict значение true
72 Записывает в SimulationData.Analysis.MaxTickSimTimeMS значение FMath::Max(SimulationData.Analysis.MaxTickSimTimeMS, NewTick.EndMS)
78 Объявляет — TArray<FSimulationData::FNetSerializeRecv*> WorkingPendingNetSerializeRecv = MoveTemp(SimulationData.Analysis.PendingNetSerializeRecv);
79 Перебор — for (FSimulationData::FNetSerializeRecv* PendingRecv : WorkingPendingNetSerializeRecv)
81   Вызывает check(PendingRecv)
83   Объявляет — const FSimTime RecvSimTimeMS = PendingRecv->SimTimeMS;
85   Объявляет — const bool bIsAuthority = (SimulationData.SparseData.Read(PendingRecv->EngineFrame)->NetRole == ENP_NetRole::Authority);
88   Если (!bIsAuthority)
90     Если (PendingRecv->Status == ENetSerializeRecvStatus::Unknown)
92       Записывает в PendingRecv->Status значение ENetSerializeRecvStatus::Confirm
97   Если (NewTick.StartMS == RecvSimTimeMS)
99     Записывает в NewTick.StartNetRecv значение PendingRecv
100     Записывает в PendingRecv->NextTick значение &NewTick
103   Иначе
103     Если (NewTick.StartMS > RecvSimTimeMS)
107       Объявляет — auto FindNetRecvAHome = [&]() { for (auto It = SimulationData.Ticks.GetIteratorFromItem(SimulationData.Ticks.Num()-1); It; --It) { FSimulationData::FTick& PrevTick = const_cast<FSimulationData::FTick&>(*It); if (!PrevTick.StartNetRecv && PrevTick.StartMS == PendingRecv->SimTimeMS) { PrevTick.StartNetRecv = PendingRecv; PendingRecv->NextTick = &PrevTick; return true; } } return false; };
123       Если (!FindNetRecvAHome())
126         Если (PendingRecv->Status == ENetSerializeRecvStatus::Unknown)
128           Записывает в PendingRecv->Status значение ENetSerializeRecvStatus::Stale
132     Иначе
134       Вызывает SimulationData.Analysis.PendingNetSerializeRecv.Add(PendingRecv)
```

<a id="sym-700614"></a>

## FNetworkPredictionProvider::WriteSimulationTick::__anond1f5cdd00102

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.cpp, строка 108 · function

```
FNetworkPredictionProvider::WriteSimulationTick::__anond1f5cdd00102()
```

Лямбда AST · строки 108–121

```
107 Захват лямбды — [&]
109 Цикл — for (auto It = SimulationData.Ticks.GetIteratorFromItem(SimulationData.Ticks.Num()-1); It; --It)
111   Объявляет — FSimulationData::FTick& PrevTick = const_cast<FSimulationData::FTick&>(*It);
113   Если (!PrevTick.StartNetRecv && PrevTick.StartMS == PendingRecv->SimTimeMS)
115     Записывает в PrevTick.StartNetRecv значение PendingRecv
116     Записывает в PendingRecv->NextTick значение &PrevTick
117     Возвращает true
120 Возвращает false
```

<a id="sym-700615"></a>

## FNetworkPredictionProvider::WriteNetRecv

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.cpp, строка 139 · function

```
void FNetworkPredictionProvider::WriteNetRecv(int32 TraceID,FSimulationData::FNetSerializeRecv && InNetRecv)
```

AST · строки 139–203

```
141 Вызывает ensure(TraceID > 0)
142 Объявляет — FSimulationData& SimulationData = FindChecked(TraceID).Get();
143 Вызывает ensureMsgf(SimulationData.ConstData.ID.PIESession >= 0, TEXT("Invalid PIE Session: %d"), SimulationData.ConstData.ID.PIESession)
145 Вызывает SimulationData.Analysis.PendingCommitUserStates.Reset()
147 Объявляет — FSimulationData::FNetSerializeRecv &NewNetSerializeRecv = SimulationData.NetRecv.PushBack();
148 Записывает в NewNetSerializeRecv значение MoveTemp(InNetRecv)
150 Если (SimulationData.SparseData.Read(NewNetSerializeRecv.EngineFrame)->NetRole == ENP_NetRole::Authority)
153   Вызывает SimulationData.Analysis.PendingNetSerializeRecv.Add(&NewNetSerializeRecv)
155 Иначе
157   Если (SimulationData.Analysis.PendingNetSerializeRecv.Num() > 0)
159     Вызывает ensure(SimulationData.Analysis.PendingNetSerializeRecv.Num() == 1)
161     Если (SimulationData.Analysis.PendingNetSerializeRecv.Last()->Status == ENetSerializeRecvStatus::Unknown)
163       Записывает в SimulationData.Analysis.PendingNetSerializeRecv.Last()->Status значение ENetSerializeRecvStatus::Stale
165     Вызывает SimulationData.Analysis.PendingNetSerializeRecv.Reset()
167   Вызывает SimulationData.Analysis.PendingNetSerializeRecv.Add(&NewNetSerializeRecv)
169   Если (NewNetSerializeRecv.SimTimeMS > SimulationData.Analysis.MaxTickSimTimeMS)
171     Записывает в NewNetSerializeRecv.Status значение ENetSerializeRecvStatus::Jump
179 Если (SimulationData.Ticks.Num() > SimulationData.Analysis.NetRecvItemIdx)
181   Объявляет — bool bIncrementSavedIdx = true;
182   Цикл — for (auto It = SimulationData.Ticks.GetIteratorFromItem(SimulationData.Analysis.NetRecvItemIdx); It; ++It)
184     Объявляет — FSimulationData::FTick& Tick = const_cast<FSimulationData::FTick&>(*It);
185     Если (Tick.EndMS > NewNetSerializeRecv.SimTimeMS)
189       Записывает в bIncrementSavedIdx значение false
191     Иначе
191       Если (Tick.ConfirmedEngineFrame == 0)
194         Записывает в Tick.ConfirmedEngineFrame значение NewNetSerializeRecv.EngineFrame
197     Если (bIncrementSavedIdx)
199       Операция — SimulationData.Analysis.NetRecvItemIdx++
```

<a id="sym-700616"></a>

## FNetworkPredictionProvider::WriteNetCommit

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.cpp, строка 205 · function

```
void FNetworkPredictionProvider::WriteNetCommit(uint32 SimulationId)
```

AST · строки 205–242

```
207 Объявляет — FSimulationData& SimulationData = FindChecked(SimulationId).Get();
208 Вызывает ensureMsgf(SimulationData.ConstData.ID.PIESession >= 0, TEXT("Invalid PIE Session: %d"), SimulationData.ConstData.ID.PIESession)
211 Перебор — for (FSimulationData::FUserState* UserState : SimulationData.Analysis.PendingCommitUserStates)
213   Если (ensure(UserState->Source == ENP_UserStateSource::NetRecv))
215     Записывает в UserState->Source значение ENP_UserStateSource::NetRecvCommit
218 Вызывает SimulationData.Analysis.PendingCommitUserStates.Reset()
221 Перебор — for (FSimulationData::FNetSerializeRecv* PendingRecv : SimulationData.Analysis.PendingNetSerializeRecv)
223   Вызывает check(PendingRecv)
225   Объявляет — const FSimTime RecvSimTimeMS = PendingRecv->SimTimeMS;
226   Объявляет — const bool bIsAuthority = (SimulationData.SparseData.Read(PendingRecv->EngineFrame)->NetRole == ENP_NetRole::Authority);
228   Если (PendingRecv->Status == ENetSerializeRecvStatus::Unknown)
230     Если (bIsAuthority)
233       Записывает в PendingRecv->Status значение ENetSerializeRecvStatus::Confirm
235     Иначе
238       Записывает в PendingRecv->Status значение ENetSerializeRecvStatus::Rollback
```

<a id="sym-700617"></a>

## FNetworkPredictionProvider::WriteSystemFault

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.cpp, строка 244 · function

```
void FNetworkPredictionProvider::WriteSystemFault(uint32 SimulationId,uint64 EngineFrameNumber,const TCHAR * Fmt)
```

AST · строки 244–259

```
246 Объявляет — FSimulationData& SimulationData = FindChecked(SimulationId).Get();
247 Вызывает ensureMsgf(SimulationData.ConstData.ID.PIESession >= 0, TEXT("Invalid PIE Session: %d"), SimulationData.ConstData.ID.PIESession)
252 Перебор — for (FSimulationData::FNetSerializeRecv* PendingRecv : SimulationData.Analysis.PendingNetSerializeRecv)
254   Записывает в PendingRecv->Status значение ENetSerializeRecvStatus::Fault
255   Вызывает PendingRecv->SystemFaults.Add({Fmt})
258 Вызывает SimulationData.Analysis.PendingSystemFaults.Add({Fmt})
```

<a id="sym-700618"></a>

## FNetworkPredictionProvider::WriteOOBStateMod

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.cpp, строка 261 · function

```
void FNetworkPredictionProvider::WriteOOBStateMod(uint32 SimulationId)
```

AST · строки 261–268

```
264 Объявляет — FSimulationData& SimulationData = FindChecked(SimulationId).Get();
265 Вызывает ensureMsgf(SimulationData.ConstData.ID.PIESession >= 0, TEXT("Invalid PIE Session: %d"), SimulationData.ConstData.ID.PIESession)
267 Вызывает SimulationData.Analysis.PendingCommitUserStates.Reset()
```

<a id="sym-700619"></a>

## FNetworkPredictionProvider::WriteOOBStateModStr

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.cpp, строка 270 · function

```
void FNetworkPredictionProvider::WriteOOBStateModStr(uint32 SimulationId,const TCHAR * Fmt)
```

AST · строки 270–276

```
272 Объявляет — FSimulationData& SimulationData = FindChecked(SimulationId).Get();
273 Вызывает ensureMsgf(SimulationData.ConstData.ID.PIESession >= 0, TEXT("Invalid PIE Session: %d"), SimulationData.ConstData.ID.PIESession)
275 Записывает в SimulationData.Analysis.PendingOOBStr значение Fmt
```

<a id="sym-700620"></a>

## FNetworkPredictionProvider::WriteProduceInput

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.cpp, строка 278 · function

```
void FNetworkPredictionProvider::WriteProduceInput(uint32 SimulationId)
```

AST · строки 278–284

```
280 Объявляет — FSimulationData& SimulationData = FindChecked(SimulationId).Get();
281 Вызывает ensureMsgf(SimulationData.ConstData.ID.PIESession >= 0, TEXT("Invalid PIE Session: %d"), SimulationData.ConstData.ID.PIESession)
283 Вызывает SimulationData.Analysis.PendingCommitUserStates.Reset()
```

<a id="sym-700621"></a>

## FNetworkPredictionProvider::WriteBufferedInput

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.cpp, строка 286 · function

```
void FNetworkPredictionProvider::WriteBufferedInput(uint32 SimulationId,int32 NumBufferedInputCmds,bool bFault)
```

AST · строки 286–293

```
288 Объявляет — FSimulationData& SimulationData = FindChecked(SimulationId).Get();
289 Вызывает ensureMsgf(SimulationData.ConstData.ID.PIESession >= 0, TEXT("Invalid PIE Session: %d"), SimulationData.ConstData.ID.PIESession)
291 Записывает в SimulationData.Analysis.NumBufferedInputCmds значение NumBufferedInputCmds
292 Записывает в SimulationData.Analysis.bInputFault значение bFault
```

<a id="sym-700622"></a>

## FNetworkPredictionProvider::WriteSynthInput

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.cpp, строка 295 · function

```
void FNetworkPredictionProvider::WriteSynthInput(uint32 SimulationId)
```

AST · строки 295–304

```
297 Объявляет — FSimulationData& SimulationData = FindChecked(SimulationId).Get();
298 Вызывает ensureMsgf(SimulationData.ConstData.ID.PIESession >= 0, TEXT("Invalid PIE Session: %d"), SimulationData.ConstData.ID.PIESession)
300 Вызывает SimulationData.Analysis.PendingCommitUserStates.Reset()
303 Вызывает check(false)
```

<a id="sym-700623"></a>

## FNetworkPredictionProvider::WriteSimulationConfig

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.cpp, строка 306 · function

```
void FNetworkPredictionProvider::WriteSimulationConfig(int32 TraceID,uint64 EngineFrame,ENP_NetRole NetRole,bool bHasNetConnection,ENP_TickingPolicy TickingPolicy,ENP_NetworkLOD NetworkLOD,int32 ServiceMask)
```

AST · строки 306–319

```
308 Вызывает ensureMsgf(NetRole != ENP_NetRole::None, TEXT("NetRole was traced as None for Sim %d"), TraceID)
310 Объявляет — FSimulationData& SimulationData = FindChecked(TraceID).Get();
311 Вызывает ensureMsgf(SimulationData.ConstData.ID.PIESession >= 0, TEXT("Invalid PIE Session: %d"), SimulationData.ConstData.ID.PIESession)
313 Объявляет — auto& SparseData = SimulationData.SparseData.Write(EngineFrame);
314 Записывает в SparseData->NetRole значение NetRole
315 Записывает в SparseData->bHasNetConnection значение bHasNetConnection
316 Записывает в SparseData->TickingPolicy значение TickingPolicy
317 Записывает в SparseData->NetworkLOD значение NetworkLOD
318 Записывает в SparseData->ServiceMask значение ServiceMask
```

<a id="sym-700624"></a>

## FNetworkPredictionProvider::WriteUserState

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.cpp, строка 321 · function

```
void FNetworkPredictionProvider::WriteUserState(int32 TraceID,int32 Frame,uint64 EngineFrame,ENP_UserState Type,ENP_UserStateSource UserStateSource,const TCHAR * UserStr)
```

AST · строки 321–343

```
323 Вызывает ensure(Frame >= 0)
325 Объявляет — FSimulationData& SimulationData = FindChecked(TraceID).Get();
326 Вызывает ensureMsgf(SimulationData.ConstData.ID.PIESession >= 0, TEXT("Invalid PIE Session: %d"), SimulationData.ConstData.ID.PIESession)
328 Вызывает ensure(UserStateSource != ENP_UserStateSource::Unknown)
330 Объявляет — FSimulationData::FUserState& NewUserState = SimulationData.UserData.Store[(int32)Type].Push(Frame, EngineFrame);
331 Записывает в NewUserState.UserStr значение UserStr
332 Записывает в NewUserState.Source значение UserStateSource
334 Если (UserStateSource == ENP_UserStateSource::NetRecv)
336   Вызывает SimulationData.Analysis.PendingCommitUserStates.Add(&NewUserState)
338 Иначе
338   Если (UserStateSource == ENP_UserStateSource::OOB)
340     Записывает в NewUserState.OOBStr значение SimulationData.Analysis.PendingOOBStr
341     Записывает в SimulationData.Analysis.PendingOOBStr значение nullptr
```

<a id="sym-700625"></a>

## FNetworkPredictionProvider::WritePIEStart

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.cpp, строка 345 · function

```
void FNetworkPredictionProvider::WritePIEStart()
```

AST · строки 345–348

```
347 Операция — PIESessionCounter++
```

<a id="sym-700626"></a>

## FNetworkPredictionProvider::WriteReconcile

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.cpp, строка 350 · function

```
void FNetworkPredictionProvider::WriteReconcile(int32 TraceID,int32 LocalFrameOffset,bool bLocalOffsetFrameChanged)
```

AST · строки 350–363

```
352 Вызывает ensure(TraceID > 0)
353 Объявляет — FSimulationData& SimulationData = FindChecked(TraceID).Get();
354 Вызывает ensureMsgf(SimulationData.ConstData.ID.PIESession >= 0, TEXT("Invalid PIE Session: %d"), SimulationData.ConstData.ID.PIESession)
356 Записывает в SimulationData.Analysis.LocalFrameOffset значение LocalFrameOffset
357 Записывает в SimulationData.Analysis.bLocalFrameOffsetChanged значение bLocalOffsetFrameChanged
359 Если (SimulationData.Analysis.PendingReconcileStr == nullptr)
361   Вызывает UE_LOGF(LogNetworkPredictionTraceProvider, Warning, "NP Reconcile happened without traced string. Use UE_NP_TRACE_RECONCILE")
```

<a id="sym-700627"></a>

## FNetworkPredictionProvider::WriteReconcileStr

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.cpp, строка 365 · function

```
void FNetworkPredictionProvider::WriteReconcileStr(int32 TraceID,const TCHAR * UserStr)
```

AST · строки 365–374

```
367 Вызывает ensure(TraceID > 0)
369 Объявляет — FSimulationData& SimulationData = FindChecked(TraceID).Get();
370 Вызывает ensureMsgf(SimulationData.ConstData.ID.PIESession >= 0, TEXT("Invalid PIE Session: %d"), SimulationData.ConstData.ID.PIESession)
372 Вызывает ensure(SimulationData.Analysis.PendingReconcileStr == nullptr)
373 Записывает в SimulationData.Analysis.PendingReconcileStr значение UserStr
```

<a id="sym-700628"></a>

## FNetworkPredictionProvider::FindOrAdd

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.cpp, строка 376 · function

```
TSharedRef<FSimulationData> & FNetworkPredictionProvider::FindOrAdd(int32 TraceID)
```

Границы Ctags · строки 376–388

```
378 Перебор — for (TSharedRef<FSimulationData>& Data : ProviderData)
380   Если (Data->TraceID == TraceID)
382     Возвращает Data
386 Вызывает ProviderData.Add(MakeShareable(new FSimulationData(TraceID, Session.GetLinearAllocator())))
387 Возвращает ProviderData.Last()
```

<a id="sym-700629"></a>

## FNetworkPredictionProvider::FindChecked

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.cpp, строка 390 · function

```
TSharedRef<FSimulationData> & FNetworkPredictionProvider::FindChecked(int32 TraceID)
```

Границы Ctags · строки 390–402

```
392 Перебор — for (TSharedRef<FSimulationData>& Data : ProviderData)
394   Если (Data->TraceID == TraceID)
396     Возвращает Data
400 Вызывает checkf(false, TEXT("No matching simulation data found for TraceID: %d"), TraceID)
401 Возвращает ProviderData.Last()
```

<a id="sym-700630"></a>

## ReadNetworkPredictionProvider

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.cpp, строка 408 · function

```
const INetworkPredictionProvider * ReadNetworkPredictionProvider(const TraceServices::IAnalysisSession & Session)
```

AST · строки 408–412

```
410 Вызывает Session.ReadAccessCheck()
411 Возвращает Session.ReadProvider<INetworkPredictionProvider>(FNetworkPredictionProvider::ProviderName)
```

<a id="sym-700631"></a>

## LexToString

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.cpp, строка 414 · function

```
const TCHAR * LexToString(ENP_NetRole Role)
```

AST · строки 414–429

```
416 Выбор ветви — switch (Role)
418   Ветка ENP_NetRole::None
419     Возвращает TEXT("None")
420   Ветка ENP_NetRole::SimulatedProxy
421     Возвращает TEXT("Simulated")
422   Ветка ENP_NetRole::AutonomousProxy
423     Возвращает TEXT("Autonomous")
424   Ветка ENP_NetRole::Authority
425     Возвращает TEXT("Authority")
426   Ветка default
427     Возвращает TEXT("Unknown")
```

<a id="sym-700632"></a>

## LexToString

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.cpp, строка 431 · function

```
const TCHAR * LexToString(ENP_UserState State)
```

AST · строки 431–446

```
433 Выбор ветви — switch(State)
435   Ветка ENP_UserState::Input
436     Возвращает TEXT("Input")
437   Ветка ENP_UserState::Sync
438     Возвращает TEXT("Sync")
439   Ветка ENP_UserState::Aux
440     Возвращает TEXT("Aux")
441   Ветка ENP_UserState::Physics
442     Возвращает TEXT("Physics")
443   Ветка default
444     Возвращает TEXT("Unknown")
```

<a id="sym-700633"></a>

## LexToString

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.cpp, строка 447 · function

```
const TCHAR * LexToString(ENP_UserStateSource Source)
```

AST · строки 447–466

```
449 Выбор ветви — switch(Source)
451   Ветка ENP_UserStateSource::ProduceInput
452     Возвращает TEXT("ProduceInput")
453   Ветка ENP_UserStateSource::SynthInput
454     Возвращает TEXT("SynthInput")
455   Ветка ENP_UserStateSource::SimTick
456     Возвращает TEXT("SimTick")
457   Ветка ENP_UserStateSource::NetRecv
458     Возвращает TEXT("NetRecv (Uncommited)")
459   Ветка ENP_UserStateSource::NetRecvCommit
460     Возвращает TEXT("NetRecv Committed")
461   Ветка ENP_UserStateSource::OOB
462     Возвращает TEXT("OOB")
463   Ветка default
464     Возвращает TEXT("Unknown")
```

<a id="sym-700634"></a>

## LexToString

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.cpp, строка 468 · function

```
const TCHAR * LexToString(ENetSerializeRecvStatus Status)
```

AST · строки 468–489

```
470 Выбор ветви — switch(Status)
472   Ветка ENetSerializeRecvStatus::Unknown
473     Возвращает TEXT("Unknown")
474   Ветка ENetSerializeRecvStatus::Confirm
475     Возвращает TEXT("Confirm")
476   Ветка ENetSerializeRecvStatus::Rollback
477     Возвращает TEXT("Rollback")
478   Ветка ENetSerializeRecvStatus::Jump
479     Возвращает TEXT("Jump")
480   Ветка ENetSerializeRecvStatus::Fault
481     Возвращает TEXT("Fault")
482   Ветка ENetSerializeRecvStatus::Stale
483     Возвращает TEXT("Stale")
485   Ветка default
486     Вызывает ensure(false)
487     Возвращает TEXT("???")
```

<a id="sym-700635"></a>

## LexToString

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.cpp, строка 491 · function

```
const TCHAR * LexToString(ENP_TickingPolicy Policy)
```

AST · строки 491–503

```
493 Выбор ветви — switch(Policy)
495   Ветка ENP_TickingPolicy::Independent
496     Возвращает TEXT("Independent")
497   Ветка ENP_TickingPolicy::Fixed
498     Возвращает TEXT("Fixed")
499   Ветка default
500     Вызывает ensure(false)
501     Возвращает TEXT("???")
```

<a id="sym-700636"></a>

## FNetworkPredictionProvider::FNetworkPredictionProvider

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.h, строка 14 · prototype

```
FNetworkPredictionProvider::FNetworkPredictionProvider(TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0701.md#sym-700610)

<a id="sym-700637"></a>

## FNetworkPredictionProvider::GetNetworkPredictionTraceVersion

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.h, строка 17 · function

```
uint32 FNetworkPredictionProvider::GetNetworkPredictionTraceVersion() const
```

AST · строки 17–17

```
17 Возвращает NetworkPredictionTraceVersion
```

<a id="sym-700638"></a>

## FNetworkPredictionProvider::GetNetworkPredictionDataCounter

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.h, строка 18 · function

```
uint64 FNetworkPredictionProvider::GetNetworkPredictionDataCounter() const
```

AST · строки 18–18

```
18 Возвращает DataCounter
```

<a id="sym-700639"></a>

## FNetworkPredictionProvider::IncrementDataCounter

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.h, строка 22 · function

```
void FNetworkPredictionProvider::IncrementDataCounter()
```

AST · строки 22–22

```
22 Операция — DataCounter++
```

<a id="sym-700640"></a>

## FNetworkPredictionProvider::SetNetworkPredictionTraceVersion

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.h, строка 23 · prototype

```
void FNetworkPredictionProvider::SetNetworkPredictionTraceVersion(uint32 Version)
```

[Разбор связанной реализации](symbols-0701.md#sym-700611)

<a id="sym-700641"></a>

## FNetworkPredictionProvider::WriteSimulationCreated

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.h, строка 32 · prototype

```
FSimulationData::FConst & FNetworkPredictionProvider::WriteSimulationCreated(int32 TraceID)
```

[Разбор связанной реализации](symbols-0701.md#sym-700612)

<a id="sym-700642"></a>

## FNetworkPredictionProvider::WriteSimulationTick

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.h, строка 33 · prototype

```
void FNetworkPredictionProvider::WriteSimulationTick(int32 TraceID,FSimulationData::FTick && InTick)
```

[Разбор связанной реализации](symbols-0701.md#sym-700613)

<a id="sym-700643"></a>

## FNetworkPredictionProvider::WriteNetRecv

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.h, строка 34 · prototype

```
void FNetworkPredictionProvider::WriteNetRecv(int32 TraceID,FSimulationData::FNetSerializeRecv && InNetRecv)
```

[Разбор связанной реализации](symbols-0701.md#sym-700615)

<a id="sym-700644"></a>

## FNetworkPredictionProvider::WriteNetCommit

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.h, строка 35 · prototype

```
void FNetworkPredictionProvider::WriteNetCommit(uint32 SimulationId)
```

[Разбор связанной реализации](symbols-0701.md#sym-700616)

<a id="sym-700645"></a>

## FNetworkPredictionProvider::WriteSystemFault

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.h, строка 36 · prototype

```
void FNetworkPredictionProvider::WriteSystemFault(uint32 SimulationId,uint64 EngineFrameNumber,const TCHAR * Fmt)
```

[Разбор связанной реализации](symbols-0701.md#sym-700617)

<a id="sym-700646"></a>

## FNetworkPredictionProvider::WriteOOBStateMod

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.h, строка 37 · prototype

```
void FNetworkPredictionProvider::WriteOOBStateMod(uint32 SimulationId)
```

[Разбор связанной реализации](symbols-0701.md#sym-700618)

<a id="sym-700647"></a>

## FNetworkPredictionProvider::WriteOOBStateModStr

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.h, строка 38 · prototype

```
void FNetworkPredictionProvider::WriteOOBStateModStr(uint32 SimulationId,const TCHAR * Fmt)
```

[Разбор связанной реализации](symbols-0701.md#sym-700619)

<a id="sym-700648"></a>

## FNetworkPredictionProvider::WriteProduceInput

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.h, строка 39 · prototype

```
void FNetworkPredictionProvider::WriteProduceInput(uint32 SimulationId)
```

[Разбор связанной реализации](symbols-0701.md#sym-700620)

<a id="sym-700649"></a>

## FNetworkPredictionProvider::WriteBufferedInput

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.h, строка 40 · prototype

```
void FNetworkPredictionProvider::WriteBufferedInput(uint32 SimulationId,int32 NumBufferedInputCmds,bool bFault)
```

[Разбор связанной реализации](symbols-0701.md#sym-700621)

<a id="sym-700650"></a>

## FNetworkPredictionProvider::WriteSynthInput

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.h, строка 41 · prototype

```
void FNetworkPredictionProvider::WriteSynthInput(uint32 SimulationId)
```

[Разбор связанной реализации](symbols-0701.md#sym-700622)

<a id="sym-700651"></a>

## FNetworkPredictionProvider::WriteUserState

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.h, строка 42 · prototype

```
void FNetworkPredictionProvider::WriteUserState(int32 TraceID,int32 Frame,uint64 EngineFrame,ENP_UserState Type,ENP_UserStateSource UserStateSource,const TCHAR * UserStr)
```

[Разбор связанной реализации](symbols-0701.md#sym-700624)

<a id="sym-700652"></a>

## FNetworkPredictionProvider::WritePIEStart

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.h, строка 43 · prototype

```
void FNetworkPredictionProvider::WritePIEStart()
```

[Разбор связанной реализации](symbols-0701.md#sym-700625)

<a id="sym-700653"></a>

## FNetworkPredictionProvider::WriteReconcileStr

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.h, строка 44 · prototype

```
void FNetworkPredictionProvider::WriteReconcileStr(int32 TraceID,const TCHAR * UserStr)
```

[Разбор связанной реализации](symbols-0701.md#sym-700627)

<a id="sym-700654"></a>

## FNetworkPredictionProvider::WriteReconcile

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.h, строка 45 · prototype

```
void FNetworkPredictionProvider::WriteReconcile(int32 TraceID,int32 LocalFrameOffset,bool bLocalOffsetFrameChanged)
```

[Разбор связанной реализации](symbols-0701.md#sym-700626)

<a id="sym-700655"></a>

## FNetworkPredictionProvider::WriteSimulationConfig

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.h, строка 47 · prototype

```
void FNetworkPredictionProvider::WriteSimulationConfig(int32 TraceID,uint64 EngineFrame,ENP_NetRole NetRole,bool bHasNetConnection,ENP_TickingPolicy TickingPolicy,ENP_NetworkLOD NetworkLOD,int32 ServiceMask)
```

[Разбор связанной реализации](symbols-0701.md#sym-700623)

<a id="sym-700656"></a>

## FNetworkPredictionProvider::ReadSimulationData

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.h, строка 49 · function

```
TArrayView<const TSharedRef<FSimulationData>> FNetworkPredictionProvider::ReadSimulationData() const
```

AST · строки 49–52

```
51 Возвращает TArrayView<const TSharedRef<FSimulationData>>(ProviderData)
```

<a id="sym-700657"></a>

## FNetworkPredictionProvider::FindOrAdd

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.h, строка 56 · prototype

```
TSharedRef<FSimulationData> & FNetworkPredictionProvider::FindOrAdd(int32 TraceID)
```

[Разбор связанной реализации](symbols-0701.md#sym-700628)

<a id="sym-700658"></a>

## FNetworkPredictionProvider::FindChecked

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionProvider.h, строка 57 · prototype

```
TSharedRef<FSimulationData> & FNetworkPredictionProvider::FindChecked(int32 TraceID)
```

[Разбор связанной реализации](symbols-0701.md#sym-700629)

<a id="sym-700659"></a>

## FNetworkPredictionTraceModule::GetModuleInfo

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionTraceModule.cpp, строка 9 · function

```
void FNetworkPredictionTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

AST · строки 9–13

```
11 Записывает в OutModuleInfo.Name значение ModuleName
12 Записывает в OutModuleInfo.DisplayName значение TEXT("NetworkPrediction")
```

<a id="sym-700660"></a>

## FNetworkPredictionTraceModule::OnAnalysisBegin

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionTraceModule.cpp, строка 15 · function

```
void FNetworkPredictionTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & InSession)
```

AST · строки 15–21

```
17 Объявляет — TSharedPtr<FNetworkPredictionProvider> NetworkPredictionProvider = MakeShared<FNetworkPredictionProvider>(InSession);
18 Вызывает InSession.AddProvider(FNetworkPredictionProvider::ProviderName, NetworkPredictionProvider)
20 Вызывает InSession.AddAnalyzer(new FNetworkPredictionAnalyzer(InSession, *NetworkPredictionProvider))
```

<a id="sym-700661"></a>

## FNetworkPredictionTraceModule::GetLoggers

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionTraceModule.cpp, строка 23 · function

```
void FNetworkPredictionTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

AST · строки 23–26

```
25 Вызывает OutLoggers.Add(TEXT("NetworkPrediction"))
```

<a id="sym-700662"></a>

## FNetworkPredictionTraceModule::GenerateReports

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionTraceModule.cpp, строка 28 · function

```
void FNetworkPredictionTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

AST · строки 28–31

```
29 Пустое тело функции.
```

<a id="sym-700663"></a>

## FNetworkPredictionTraceModule::GetModuleInfo

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionTraceModule.h, строка 13 · prototype

```
void FNetworkPredictionTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0701.md#sym-700659)

Комментарий исходника

```
TraceServices::IModule interface
```

<a id="sym-700664"></a>

## FNetworkPredictionTraceModule::OnAnalysisBegin

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionTraceModule.h, строка 14 · prototype

```
void FNetworkPredictionTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0701.md#sym-700660)

<a id="sym-700665"></a>

## FNetworkPredictionTraceModule::GetLoggers

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionTraceModule.h, строка 15 · prototype

```
void FNetworkPredictionTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

[Разбор связанной реализации](symbols-0701.md#sym-700661)

<a id="sym-700666"></a>

## FNetworkPredictionTraceModule::GenerateReports

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionTraceModule.h, строка 16 · prototype

```
void FNetworkPredictionTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

[Разбор связанной реализации](symbols-0701.md#sym-700662)

<a id="sym-700667"></a>

## FNetworkPredictionTraceModule::GetCommandLineArgument

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/NetworkPredictionTraceModule.h, строка 17 · function

```
const TCHAR * FNetworkPredictionTraceModule::GetCommandLineArgument()
```

Возвращает результат TEXT с аргументами "objecttrace". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает TEXT("objecttrace")
```

<a id="sym-700668"></a>

## FNPAxisViewportDouble::SetSize

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.cpp, строка 11 · function

```
bool FNPAxisViewportDouble::SetSize(const float InSize)
```

AST · строки 11–20

```
13 Если (!FMath::IsNearlyEqual(Size, InSize, SLATE_UNITS_TOLERANCE))
15   Записывает в Size значение InSize
16   Вызывает OnSizeChanged()
17   Возвращает true
19 Возвращает false
```

<a id="sym-700669"></a>

## FNPAxisViewportDouble::SetScale

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.cpp, строка 24 · function

```
bool FNPAxisViewportDouble::SetScale(const double NewScale)
```

AST · строки 24–34

```
26 Объявляет — const double LocalNewScale = FMath::Clamp(NewScale, MinScale, MaxScale);
27 Если (LocalNewScale != Scale)
29   Записывает в Scale значение LocalNewScale
30   Вызывает OnScaleChanged()
31   Возвращает true
33 Возвращает false
```

<a id="sym-700670"></a>

## FNPAxisViewportDouble::ZoomWithFixedOffset

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.cpp, строка 38 · function

```
bool FNPAxisViewportDouble::ZoomWithFixedOffset(const double NewScale,const float Offset)
```

AST · строки 38–54

```
40 Объявляет — const double LocalNewScale = FMath::Clamp(NewScale, MinScale, MaxScale);
41 Если (LocalNewScale != Scale)
46   Записывает в Position значение (Position + Offset) * static_cast<float>(LocalNewScale / Scale) - Offset
47   Записывает в Scale значение LocalNewScale
49   Вызывает OnPositionChanged()
50   Вызывает OnScaleChanged()
51   Возвращает true
53 Возвращает false
```

<a id="sym-700671"></a>

## FNPAxisViewportDouble::RelativeZoomWithFixedOffset

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.cpp, строка 58 · function

```
bool FNPAxisViewportDouble::RelativeZoomWithFixedOffset(const float Delta,const float Offset)
```

AST · строки 58–74

```
60 Объявляет — constexpr double ZoomStep = 0.25f;
62 Объявляет — double NewScale;
64 Если (Delta > 0)
66   Записывает в NewScale значение Scale * FMath::Pow(1.0 + ZoomStep, static_cast<double>(Delta))
68 Иначе
70   Записывает в NewScale значение Scale * FMath::Pow(1.0 / (1.0 + ZoomStep), static_cast<double>(-Delta))
73 Возвращает ZoomWithFixedOffset(NewScale, Offset)
```

<a id="sym-700672"></a>

## FNPAxisViewportDouble::UpdatePosWithinLimits

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.cpp, строка 78 · function

```
bool FNPAxisViewportDouble::UpdatePosWithinLimits()
```

AST · строки 78–83

```
80 Объявляет — float MinPos, MaxPos;
81 Вызывает GetScrollLimits(MinPos, MaxPos)
82 Возвращает EnforceScrollLimits(MinPos, MaxPos, 0.5)
```

<a id="sym-700673"></a>

## FNPAxisViewportDouble::GetScrollLimits

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.cpp, строка 87 · function

```
void FNPAxisViewportDouble::GetScrollLimits(float & OutMinPos,float & OutMaxPos)
```

AST · строки 87–100

```
89 Если (MaxPosition - MinPosition < Size)
91   Записывает в OutMinPos значение MaxPosition - Size
92   Записывает в OutMaxPos значение MinPosition
94 Иначе
96   Объявляет — constexpr float ExtraSizeFactor = 0.15f;
97   Записывает в OutMinPos значение MinPosition - ExtraSizeFactor * Size
98   Записывает в OutMaxPos значение MaxPosition - (1.0f - ExtraSizeFactor) * Size
```

<a id="sym-700674"></a>

## FNPAxisViewportDouble::EnforceScrollLimits

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.cpp, строка 104 · function

```
bool FNPAxisViewportDouble::EnforceScrollLimits(const float InMinPos,const float InMaxPos,const float InterpolationFactor)
```

AST · строки 104–133

```
106 Объявляет — float Pos = Position;
108 Если (Pos < InMinPos)
110   Записывает в Pos значение InterpolationFactor * Pos + (1.0f - InterpolationFactor) * InMinPos
112   Если (FMath::IsNearlyEqual(Pos, InMinPos, 0.5f))
114     Записывает в Pos значение InMinPos
117 Иначе
117   Если (Pos > InMaxPos)
119     Записывает в Pos значение InterpolationFactor * Pos + (1.0f - InterpolationFactor) * InMaxPos
121     Если (FMath::IsNearlyEqual(Pos, InMaxPos, 0.5f))
123       Записывает в Pos значение InMaxPos
126     Если (Pos < InMinPos)
128       Записывает в Pos значение InMinPos
132 Возвращает ScrollAtPos(Pos)
```

<a id="sym-700675"></a>

## FNPAxisViewportDouble::OnUserScrolled

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.cpp, строка 137 · function

```
void FNPAxisViewportDouble::OnUserScrolled(TSharedPtr<SScrollBar> ScrollBar,float ScrollOffset)
```

AST · строки 137–147

```
139 Объявляет — const float SX = 1.0f / (MaxPosition - MinPosition);
140 Объявляет — const float ThumbSizeFraction = FMath::Clamp<float>(Size * SX, 0.0f, 1.0f);
141 Объявляет — const float OffsetFraction = FMath::Clamp<float>(ScrollOffset, 0.0f, 1.0f - ThumbSizeFraction);
143 Объявляет — const float Pos = MinPosition + OffsetFraction * (MaxPosition - MinPosition);
144 Вызывает ScrollAtPos(Pos)
146 Вызывает ScrollBar->SetState(OffsetFraction, ThumbSizeFraction)
```

<a id="sym-700676"></a>

## FNPAxisViewportDouble::UpdateScrollBar

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.cpp, строка 151 · function

```
void FNPAxisViewportDouble::UpdateScrollBar(TSharedPtr<SScrollBar> ScrollBar) const
```

AST · строки 151–159

```
153 Объявляет — const float SX = 1.0f / (MaxPosition - MinPosition);
154 Объявляет — const float ThumbSizeFraction = FMath::Clamp<float>(Size * SX, 0.0f, 1.0f);
155 Объявляет — const float ScrollOffset = (Position - MinPosition) * SX;
156 Объявляет — const float OffsetFraction = FMath::Clamp<float>(ScrollOffset, 0.0f, 1.0f - ThumbSizeFraction);
158 Вызывает ScrollBar->SetState(OffsetFraction, ThumbSizeFraction)
```

<a id="sym-700677"></a>

## FNPAxisViewportDouble::FNPAxisViewportDouble

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 19 · function

```
FNPAxisViewportDouble::FNPAxisViewportDouble()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает Reset()
```

<a id="sym-700678"></a>

## FNPAxisViewportDouble::Reset

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 24 · function

```
void FNPAxisViewportDouble::Reset()
```

AST · строки 24–38

```
26 Записывает в Size значение 0.0f
28 Записывает в MinValue значение 0.0
29 Записывает в MaxValue значение 0.0
31 Записывает в MinPosition значение 0.0f
32 Записывает в MaxPosition значение 0.0f
33 Записывает в Position значение 0.0f
35 Записывает в MinScale значение 0.01
36 Записывает в MaxScale значение 100.0
37 Записывает в Scale значение 1.0
```

<a id="sym-700679"></a>

## FNPAxisViewportDouble::ToDebugString

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 40 · function

```
FString FNPAxisViewportDouble::ToDebugString(const TCHAR * Sufix) const
```

AST · строки 40–43

```
42 Возвращает FString::Printf(TEXT("Scale%s: %g, Pos%s: %.2f"), Sufix, Scale, Sufix, Position)
```

<a id="sym-700680"></a>

## FNPAxisViewportDouble::GetSize

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 49 · function

```
float FNPAxisViewportDouble::GetSize() const
```

AST · строки 49–49

```
49 Возвращает Size
```

<a id="sym-700681"></a>

## FNPAxisViewportDouble::SetSize

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 50 · prototype

```
bool FNPAxisViewportDouble::SetSize(const float InSize)
```

[Разбор связанной реализации](symbols-0701.md#sym-700668)

<a id="sym-700682"></a>

## FNPAxisViewportDouble::GetMinValue

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 52 · function

```
int32 FNPAxisViewportDouble::GetMinValue() const
```

AST · строки 52–52

```
52 Возвращает MinValue
```

<a id="sym-700683"></a>

## FNPAxisViewportDouble::GetMaxValue

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 53 · function

```
int32 FNPAxisViewportDouble::GetMaxValue() const
```

AST · строки 53–53

```
53 Возвращает MaxValue
```

<a id="sym-700684"></a>

## FNPAxisViewportDouble::GetMinPos

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 55 · function

```
float FNPAxisViewportDouble::GetMinPos() const
```

AST · строки 55–55

```
55 Возвращает MinPosition
```

<a id="sym-700685"></a>

## FNPAxisViewportDouble::GetMaxPos

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 56 · function

```
float FNPAxisViewportDouble::GetMaxPos() const
```

AST · строки 56–56

```
56 Возвращает MaxPosition
```

<a id="sym-700686"></a>

## FNPAxisViewportDouble::GetPos

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 57 · function

```
float FNPAxisViewportDouble::GetPos() const
```

AST · строки 57–57

```
57 Возвращает Position
```

<a id="sym-700687"></a>

## FNPAxisViewportDouble::GetMinScale

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 59 · function

```
double FNPAxisViewportDouble::GetMinScale() const
```

AST · строки 59–59

```
59 Возвращает MinScale
```

<a id="sym-700688"></a>

## FNPAxisViewportDouble::GetMaxScale

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 60 · function

```
double FNPAxisViewportDouble::GetMaxScale() const
```

AST · строки 60–60

```
60 Возвращает MaxScale
```

<a id="sym-700689"></a>

## FNPAxisViewportDouble::GetScale

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 63 · function

```
double FNPAxisViewportDouble::GetScale() const
```

AST · строки 63–63

```
63 Возвращает Scale
```

<a id="sym-700690"></a>

## FNPAxisViewportDouble::SetMinMaxValueInterval

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 65 · function

```
void FNPAxisViewportDouble::SetMinMaxValueInterval(const double InMinValue,const double InMaxValue)
```

AST · строки 65–70

```
67 Записывает в MinValue значение InMinValue
68 Записывает в MaxValue значение InMaxValue
69 Вызывает UpdateMinMax()
```

<a id="sym-700691"></a>

## FNPAxisViewportDouble::GetValueAtPos

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 72 · function

```
double FNPAxisViewportDouble::GetValueAtPos(const float Pos) const
```

AST · строки 72–75

```
74 Возвращает static_cast<double>(Pos) / Scale
```

<a id="sym-700692"></a>

## FNPAxisViewportDouble::GetValueAtOffset

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 77 · function

```
double FNPAxisViewportDouble::GetValueAtOffset(const float Offset) const
```

AST · строки 77–80

```
79 Возвращает static_cast<double>(Position + Offset) / Scale
```

<a id="sym-700693"></a>

## FNPAxisViewportDouble::GetPosForValue

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 82 · function

```
float FNPAxisViewportDouble::GetPosForValue(const double Value) const
```

AST · строки 82–85

```
84 Возвращает static_cast<float>(Value * Scale)
```

<a id="sym-700694"></a>

## FNPAxisViewportDouble::GetOffsetForValue

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 87 · function

```
float FNPAxisViewportDouble::GetOffsetForValue(const double Value) const
```

AST · строки 87–90

```
89 Возвращает static_cast<float>(Value * Scale) - Position
```

<a id="sym-700695"></a>

## FNPAxisViewportDouble::GetRoundedOffsetForValue

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 92 · function

```
float FNPAxisViewportDouble::GetRoundedOffsetForValue(const double Value) const
```

AST · строки 92–95

```
94 Возвращает FMath::RoundToFloat(static_cast<float>(Value * Scale) - Position)
```

<a id="sym-700696"></a>

## FNPAxisViewportDouble::ScrollAtPos

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 97 · function

```
bool FNPAxisViewportDouble::ScrollAtPos(const float Pos)
```

AST · строки 97–106

```
99 Если (Position != Pos)
101   Записывает в Position значение Pos
102   Вызывает OnPositionChanged()
103   Возвращает true
105 Возвращает false
```

<a id="sym-700697"></a>

## FNPAxisViewportDouble::ScrollAtValue

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 108 · function

```
bool FNPAxisViewportDouble::ScrollAtValue(const double Value)
```

AST · строки 108–111

```
110 Возвращает ScrollAtPos(GetPosForValue(Value))
```

<a id="sym-700698"></a>

## FNPAxisViewportDouble::CenterOnValue

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 113 · function

```
bool FNPAxisViewportDouble::CenterOnValue(const double Value)
```

AST · строки 113–116

```
115 Возвращает ScrollAtPos(static_cast<float>(Value * Scale) - Size / 2.0f)
```

<a id="sym-700699"></a>

## FNPAxisViewportDouble::CenterOnValueInterval

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 118 · function

```
bool FNPAxisViewportDouble::CenterOnValueInterval(const double IntervalStartValue,const double IntervalEndValue)
```

AST · строки 118–129

```
120 Объявляет — const float IntervalSize = static_cast<float>(Scale * (IntervalEndValue- IntervalStartValue));
121 Если (IntervalSize > Size)
123   Возвращает ScrollAtValue(IntervalStartValue)
125 Иначе
127   Возвращает ScrollAtPos(static_cast<float>(IntervalStartValue * Scale) - (Size - IntervalSize) / 2.0f)
```

<a id="sym-700700"></a>

## FNPAxisViewportDouble::SetScaleLimits

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 131 · function

```
void FNPAxisViewportDouble::SetScaleLimits(const double InMinScale,const double InMaxScale)
```

AST · строки 131–135

```
133 Записывает в MinScale значение InMinScale
134 Записывает в MaxScale значение InMaxScale
```

<a id="sym-700701"></a>

## FNPAxisViewportDouble::SetScale

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 137 · prototype

```
bool FNPAxisViewportDouble::SetScale(const double NewScale)
```

[Разбор связанной реализации](symbols-0701.md#sym-700669)

<a id="sym-700702"></a>

## FNPAxisViewportDouble::ZoomWithFixedOffset

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 138 · prototype

```
bool FNPAxisViewportDouble::ZoomWithFixedOffset(const double NewScale,const float Offset)
```

[Разбор связанной реализации](symbols-0701.md#sym-700670)

<a id="sym-700703"></a>

## FNPAxisViewportDouble::RelativeZoomWithFixedOffset

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 139 · prototype

```
bool FNPAxisViewportDouble::RelativeZoomWithFixedOffset(const float Delta,const float Offset)
```

[Разбор связанной реализации](symbols-0701.md#sym-700671)

<a id="sym-700704"></a>

## FNPAxisViewportDouble::GetScrollLimits

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 141 · prototype

```
void FNPAxisViewportDouble::GetScrollLimits(float & OutMinPos,float & OutMaxPos)
```

[Разбор связанной реализации](symbols-0701.md#sym-700673)

<a id="sym-700705"></a>

## FNPAxisViewportDouble::EnforceScrollLimits

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 142 · prototype

```
bool FNPAxisViewportDouble::EnforceScrollLimits(const float InMinPos,const float InMaxPos,const float InterpolationFactor)
```

[Разбор связанной реализации](symbols-0701.md#sym-700674)

<a id="sym-700706"></a>

## FNPAxisViewportDouble::UpdatePosWithinLimits

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 143 · prototype

```
bool FNPAxisViewportDouble::UpdatePosWithinLimits()
```

[Разбор связанной реализации](symbols-0701.md#sym-700672)

<a id="sym-700707"></a>

## FNPAxisViewportDouble::OnUserScrolled

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 145 · prototype

```
void FNPAxisViewportDouble::OnUserScrolled(TSharedPtr<SScrollBar> ScrollBar,float ScrollOffset)
```

[Разбор связанной реализации](symbols-0701.md#sym-700675)

<a id="sym-700708"></a>

## FNPAxisViewportDouble::UpdateScrollBar

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 146 · prototype

```
void FNPAxisViewportDouble::UpdateScrollBar(TSharedPtr<SScrollBar> ScrollBar) const
```

[Разбор связанной реализации](symbols-0701.md#sym-700676)

<a id="sym-700709"></a>

## FNPAxisViewportDouble::OnSizeChanged

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 149 · function

```
void FNPAxisViewportDouble::OnSizeChanged()
```

AST · строки 149–151

```
150 Пустое тело функции.
```

<a id="sym-700710"></a>

## FNPAxisViewportDouble::OnPositionChanged

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 153 · function

```
void FNPAxisViewportDouble::OnPositionChanged()
```

AST · строки 153–155

```
154 Пустое тело функции.
```

<a id="sym-700711"></a>

## FNPAxisViewportDouble::OnScaleChanged

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 157 · function

```
void FNPAxisViewportDouble::OnScaleChanged()
```

Передаёт управление UpdateMinMax без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает UpdateMinMax()
```

<a id="sym-700712"></a>

## FNPAxisViewportDouble::UpdateMinMax

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportDouble.h, строка 162 · function

```
void FNPAxisViewportDouble::UpdateMinMax()
```

AST · строки 162–173

```
164 Записывает в MinPosition значение GetPosForValue(MinValue)
165 Записывает в MaxPosition значение GetPosForValue(MaxValue)
```

<a id="sym-700713"></a>

## FNPAxisViewportInt32::SetSize

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.cpp, строка 11 · function

```
bool FNPAxisViewportInt32::SetSize(const float InSize)
```

AST · строки 11–20

```
13 Если (!FMath::IsNearlyEqual(Size, InSize, SLATE_UNITS_TOLERANCE))
15   Записывает в Size значение InSize
16   Вызывает OnSizeChanged()
17   Возвращает true
19 Возвращает false
```

<a id="sym-700714"></a>

## FNPAxisViewportInt32::SetScale

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.cpp, строка 24 · function

```
bool FNPAxisViewportInt32::SetScale(const float InNewScale)
```

AST · строки 24–34

```
26 Объявляет — const float LocalNewScale = FMath::Clamp(InNewScale, MinScale, MaxScale);
27 Если (LocalNewScale != Scale)
29   Записывает в Scale значение LocalNewScale
30   Вызывает OnScaleChanged()
31   Возвращает true
33 Возвращает false
```

<a id="sym-700715"></a>

## FNPAxisViewportInt32::ZoomWithFixedOffset

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.cpp, строка 38 · function

```
bool FNPAxisViewportInt32::ZoomWithFixedOffset(const float NewScale,const float Offset)
```

AST · строки 38–54

```
40 Объявляет — const float LocalNewScale = FMath::Clamp(NewScale, MinScale, MaxScale);
41 Если (LocalNewScale != Scale)
46   Записывает в Position значение (Position + Offset) * (LocalNewScale / Scale) - Offset
47   Записывает в Scale значение LocalNewScale
49   Вызывает OnPositionChanged()
50   Вызывает OnScaleChanged()
51   Возвращает true
53 Возвращает false
```

<a id="sym-700716"></a>

## FNPAxisViewportInt32::RelativeZoomWithFixedOffset

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.cpp, строка 58 · function

```
bool FNPAxisViewportInt32::RelativeZoomWithFixedOffset(const float Delta,const float Offset)
```

AST · строки 58–100

```
60 Объявляет — constexpr float ZoomStep = 0.25f;
62 Объявляет — float NewScale;
64 Если (Delta > 0)
66   Записывает в NewScale значение Scale * FMath::Pow(1.0f + ZoomStep, Delta)
68 Иначе
70   Записывает в NewScale значение Scale * FMath::Pow(1.0f / (1.0f + ZoomStep), -Delta)
74 Если (NewScale < 1.0f)
77   Если (Delta > 0)
79     Записывает в NewScale значение 1.0f / FMath::FloorToFloat(1.0f / NewScale)
81   Иначе
83     Записывает в NewScale значение 1.0f / FMath::CeilToFloat(1.0f / NewScale)
86 Иначе
89   Если (Delta > 0)
91     Записывает в NewScale значение FMath::CeilToFloat(NewScale)
93   Иначе
95     Записывает в NewScale значение FMath::FloorToFloat(NewScale)
99 Возвращает ZoomWithFixedOffset(NewScale, Offset)
```

<a id="sym-700717"></a>

## FNPAxisViewportInt32::UpdatePosWithinLimits

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.cpp, строка 104 · function

```
bool FNPAxisViewportInt32::UpdatePosWithinLimits()
```

AST · строки 104–109

```
106 Объявляет — float MinPos, MaxPos;
107 Вызывает GetScrollLimits(MinPos, MaxPos)
108 Возвращает EnforceScrollLimits(MinPos, MaxPos, 0.5)
```

<a id="sym-700718"></a>

## FNPAxisViewportInt32::GetScrollLimits

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.cpp, строка 113 · function

```
void FNPAxisViewportInt32::GetScrollLimits(float & OutMinPos,float & OutMaxPos)
```

AST · строки 113–126

```
115 Если (MaxPosition - MinPosition < Size)
117   Записывает в OutMinPos значение MaxPosition - Size
118   Записывает в OutMaxPos значение MinPosition
120 Иначе
122   Объявляет — constexpr float ExtraSizeFactor = 0.15f;
123   Записывает в OutMinPos значение MinPosition - ExtraSizeFactor * Size
124   Записывает в OutMaxPos значение MaxPosition - (1.0f - ExtraSizeFactor) * Size
```

<a id="sym-700719"></a>

## FNPAxisViewportInt32::EnforceScrollLimits

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.cpp, строка 130 · function

```
bool FNPAxisViewportInt32::EnforceScrollLimits(const float InMinPos,const float InMaxPos,const float InterpolationFactor)
```

AST · строки 130–164

```
132 Объявляет — float Pos = Position;
134 Если (Pos < InMinPos)
136   Записывает в Pos значение InterpolationFactor * Pos + (1.0f - InterpolationFactor) * InMinPos
138   Если (FMath::IsNearlyEqual(Pos, InMinPos, 0.5f))
140     Записывает в Pos значение InMinPos
143 Иначе
143   Если (Pos > InMaxPos)
145     Записывает в Pos значение InterpolationFactor * Pos + (1.0f - InterpolationFactor) * InMaxPos
147     Если (FMath::IsNearlyEqual(Pos, InMaxPos, 0.5f))
149       Записывает в Pos значение InMaxPos
152     Если (Pos < InMinPos)
154       Записывает в Pos значение InMinPos
158 Если (Position != Pos)
160   Возвращает ScrollAtValue(GetValueAtPos(Pos))
163 Возвращает false
```

<a id="sym-700720"></a>

## FNPAxisViewportInt32::OnUserScrolled

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.cpp, строка 168 · function

```
void FNPAxisViewportInt32::OnUserScrolled(TSharedPtr<SScrollBar> ScrollBar,float ScrollOffset)
```

AST · строки 168–178

```
170 Объявляет — const float SX = 1.0f / (MaxPosition - MinPosition);
171 Объявляет — const float ThumbSizeFraction = FMath::Clamp<float>(Size * SX, 0.0f, 1.0f);
172 Объявляет — const float OffsetFraction = FMath::Clamp<float>(ScrollOffset, 0.0f, 1.0f - ThumbSizeFraction);
174 Объявляет — const float Pos = MinPosition + OffsetFraction * (MaxPosition - MinPosition);
175 Вызывает ScrollAtPos(Pos)
177 Вызывает ScrollBar->SetState(OffsetFraction, ThumbSizeFraction)
```

<a id="sym-700721"></a>

## FNPAxisViewportInt32::UpdateScrollBar

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.cpp, строка 182 · function

```
void FNPAxisViewportInt32::UpdateScrollBar(TSharedPtr<SScrollBar> ScrollBar) const
```

AST · строки 182–190

```
184 Объявляет — const float SX = 1.0f / (MaxPosition - MinPosition);
185 Объявляет — const float ThumbSizeFraction = FMath::Clamp<float>(Size * SX, 0.0f, 1.0f);
186 Объявляет — const float ScrollOffset = (Position - MinPosition) * SX;
187 Объявляет — const float OffsetFraction = FMath::Clamp<float>(ScrollOffset, 0.0f, 1.0f - ThumbSizeFraction);
189 Вызывает ScrollBar->SetState(OffsetFraction, ThumbSizeFraction)
```

<a id="sym-700722"></a>

## FNPAxisViewportInt32::FNPAxisViewportInt32

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 19 · function

```
FNPAxisViewportInt32::FNPAxisViewportInt32()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает Reset()
```

<a id="sym-700723"></a>

## FNPAxisViewportInt32::Reset

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 24 · function

```
void FNPAxisViewportInt32::Reset()
```

AST · строки 24–38

```
26 Записывает в Size значение 0.0f
28 Записывает в MinValue значение 0
29 Записывает в MaxValue значение 0
31 Записывает в MinPosition значение 0.0f
32 Записывает в MaxPosition значение 0.0f
33 Записывает в Position значение 0.0f
35 Записывает в MinScale значение 0.0001f
36 Записывает в MaxScale значение 16.0f
37 Записывает в Scale значение MaxScale
```

<a id="sym-700724"></a>

## FNPAxisViewportInt32::ToDebugString

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 40 · function

```
FString FNPAxisViewportInt32::ToDebugString(const TCHAR * Sufix,const TCHAR * Unit) const
```

AST · строки 40–52

```
42 Если (Scale >= 1.0f)
44   Возвращает FString::Printf(TEXT("Scale%s: %.3f (%d pixels/%s), Pos%s: %.2f"), Sufix, Scale, FMath::RoundToInt(Scale), Unit, Sufix, Position)
47 Иначе
49   Возвращает FString::Printf(TEXT("Scale%s: %.3f (%d %ss/pixel), Pos%s: %.2f"), Sufix, Scale, FMath::RoundToInt(1.0f / Scale), Unit, Sufix, Position)
```

<a id="sym-700725"></a>

## FNPAxisViewportInt32::GetSize

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 58 · function

```
float FNPAxisViewportInt32::GetSize() const
```

AST · строки 58–58

```
58 Возвращает Size
```

<a id="sym-700726"></a>

## FNPAxisViewportInt32::SetSize

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 59 · prototype

```
bool FNPAxisViewportInt32::SetSize(const float InSize)
```

[Разбор связанной реализации](symbols-0701.md#sym-700713)

<a id="sym-700727"></a>

## FNPAxisViewportInt32::GetMinValue

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 61 · function

```
int32 FNPAxisViewportInt32::GetMinValue() const
```

AST · строки 61–61

```
61 Возвращает MinValue
```

<a id="sym-700728"></a>

## FNPAxisViewportInt32::GetMaxValue

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 62 · function

```
int32 FNPAxisViewportInt32::GetMaxValue() const
```

AST · строки 62–62

```
62 Возвращает MaxValue
```

<a id="sym-700729"></a>

## FNPAxisViewportInt32::GetMinPos

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 64 · function

```
float FNPAxisViewportInt32::GetMinPos() const
```

AST · строки 64–64

```
64 Возвращает MinPosition
```

<a id="sym-700730"></a>

## FNPAxisViewportInt32::GetMaxPos

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 65 · function

```
float FNPAxisViewportInt32::GetMaxPos() const
```

AST · строки 65–65

```
65 Возвращает MaxPosition
```

<a id="sym-700731"></a>

## FNPAxisViewportInt32::GetPos

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 66 · function

```
float FNPAxisViewportInt32::GetPos() const
```

AST · строки 66–66

```
66 Возвращает Position
```

<a id="sym-700732"></a>

## FNPAxisViewportInt32::GetMinScale

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 68 · function

```
float FNPAxisViewportInt32::GetMinScale() const
```

AST · строки 68–68

```
68 Возвращает MinScale
```

<a id="sym-700733"></a>

## FNPAxisViewportInt32::GetMaxScale

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 69 · function

```
float FNPAxisViewportInt32::GetMaxScale() const
```

AST · строки 69–69

```
69 Возвращает MaxScale
```

<a id="sym-700734"></a>

## FNPAxisViewportInt32::GetScale

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 75 · function

```
float FNPAxisViewportInt32::GetScale() const
```

AST · строки 75–75

```
75 Возвращает Scale
```

<a id="sym-700735"></a>

## FNPAxisViewportInt32::GetSampleSize

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 78 · function

```
float FNPAxisViewportInt32::GetSampleSize() const
```

AST · строки 78–78

```
78 Возвращает FMath::Max(1.0f, FMath::RoundToFloat(Scale))
```

<a id="sym-700736"></a>

## FNPAxisViewportInt32::GetNumSamplesPerPixel

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 81 · function

```
int32 FNPAxisViewportInt32::GetNumSamplesPerPixel() const
```

AST · строки 81–81

```
81 Возвращает FMath::Max(1, FMath::RoundToInt(1.0f / Scale))
```

<a id="sym-700737"></a>

## FNPAxisViewportInt32::SetMinMaxInterval

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 83 · function

```
void FNPAxisViewportInt32::SetMinMaxInterval(const int32 InMinValue,const int32 InMaxValue)
```

AST · строки 83–88

```
85 Записывает в MinValue значение InMinValue
86 Записывает в MaxValue значение InMaxValue
87 Вызывает UpdateMinMax()
```

<a id="sym-700738"></a>

## FNPAxisViewportInt32::GetValueAtPos

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 90 · function

```
int32 FNPAxisViewportInt32::GetValueAtPos(const float Pos) const
```

Возвращает результат FMath::RoundToInt с аргументами Pos / Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает FMath::RoundToInt(Pos / Scale)
```

<a id="sym-700739"></a>

## FNPAxisViewportInt32::GetValueAtOffset

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 95 · function

```
int32 FNPAxisViewportInt32::GetValueAtOffset(const float Offset) const
```

AST · строки 95–98

```
97 Возвращает FMath::RoundToInt((Position + Offset) / Scale)
```

<a id="sym-700740"></a>

## FNPAxisViewportInt32::GetPosForValue

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 100 · function

```
float FNPAxisViewportInt32::GetPosForValue(const int32 Value) const
```

AST · строки 100–103

```
102 Возвращает static_cast<float>(Value) * Scale
```

<a id="sym-700741"></a>

## FNPAxisViewportInt32::GetOffsetForValue

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 105 · function

```
float FNPAxisViewportInt32::GetOffsetForValue(const int32 Value) const
```

AST · строки 105–108

```
107 Возвращает static_cast<float>(Value) * Scale - Position
```

<a id="sym-700742"></a>

## FNPAxisViewportInt32::GetRoundedOffsetForValue

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 110 · function

```
float FNPAxisViewportInt32::GetRoundedOffsetForValue(const int32 Value) const
```

AST · строки 110–113

```
112 Возвращает FMath::RoundToFloat(static_cast<float>(Value) * Scale - Position)
```

<a id="sym-700743"></a>

## FNPAxisViewportInt32::ScrollAtPos

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 115 · function

```
bool FNPAxisViewportInt32::ScrollAtPos(const float Pos)
```

AST · строки 115–124

```
117 Если (Position != Pos)
119   Записывает в Position значение Pos
120   Вызывает OnPositionChanged()
121   Возвращает true
123 Возвращает false
```

<a id="sym-700744"></a>

## FNPAxisViewportInt32::ScrollAtValue

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 126 · function

```
bool FNPAxisViewportInt32::ScrollAtValue(const int32 Value)
```

AST · строки 126–129

```
128 Возвращает ScrollAtPos(GetPosForValue(Value))
```

<a id="sym-700745"></a>

## FNPAxisViewportInt32::CenterOnValue

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 131 · function

```
bool FNPAxisViewportInt32::CenterOnValue(const int32 Value)
```

AST · строки 131–134

```
133 Возвращает ScrollAtPos(static_cast<float>(Value) * Scale - Size / 2.0f)
```

<a id="sym-700746"></a>

## FNPAxisViewportInt32::CenterOnValueInterval

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 136 · function

```
bool FNPAxisViewportInt32::CenterOnValueInterval(const int32 IntervalStartValue,const int32 IntervalEndValue)
```

AST · строки 136–147

```
138 Объявляет — const float IntervalSize = Scale * static_cast<float>(IntervalEndValue - IntervalStartValue);
139 Если (IntervalSize > Size)
141   Возвращает ScrollAtValue(IntervalStartValue)
143 Иначе
145   Возвращает ScrollAtPos(static_cast<float>(IntervalStartValue) * Scale - (Size - IntervalSize) / 2.0f)
```

<a id="sym-700747"></a>

## FNPAxisViewportInt32::SetScaleLimits

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 149 · function

```
void FNPAxisViewportInt32::SetScaleLimits(const float InMinScale,const float InMaxScale)
```

AST · строки 149–153

```
151 Записывает в MinScale значение InMinScale
152 Записывает в MaxScale значение InMaxScale
```

<a id="sym-700748"></a>

## FNPAxisViewportInt32::SetScale

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 155 · prototype

```
bool FNPAxisViewportInt32::SetScale(const float NewScale)
```

[Разбор связанной реализации](symbols-0701.md#sym-700714)

<a id="sym-700749"></a>

## FNPAxisViewportInt32::ZoomWithFixedOffset

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 156 · prototype

```
bool FNPAxisViewportInt32::ZoomWithFixedOffset(const float NewScale,const float Offset)
```

[Разбор связанной реализации](symbols-0701.md#sym-700715)

<a id="sym-700750"></a>

## FNPAxisViewportInt32::RelativeZoomWithFixedOffset

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 157 · prototype

```
bool FNPAxisViewportInt32::RelativeZoomWithFixedOffset(const float Delta,const float Offset)
```

[Разбор связанной реализации](symbols-0701.md#sym-700716)

<a id="sym-700751"></a>

## FNPAxisViewportInt32::GetScrollLimits

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 159 · prototype

```
void FNPAxisViewportInt32::GetScrollLimits(float & OutMinPos,float & OutMaxPos)
```

[Разбор связанной реализации](symbols-0701.md#sym-700718)

<a id="sym-700752"></a>

## FNPAxisViewportInt32::EnforceScrollLimits

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 160 · prototype

```
bool FNPAxisViewportInt32::EnforceScrollLimits(const float InMinPos,const float InMaxPos,const float InterpolationFactor)
```

[Разбор связанной реализации](symbols-0701.md#sym-700719)

<a id="sym-700753"></a>

## FNPAxisViewportInt32::UpdatePosWithinLimits

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 161 · prototype

```
bool FNPAxisViewportInt32::UpdatePosWithinLimits()
```

[Разбор связанной реализации](symbols-0701.md#sym-700717)

<a id="sym-700754"></a>

## FNPAxisViewportInt32::OnUserScrolled

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 163 · prototype

```
void FNPAxisViewportInt32::OnUserScrolled(TSharedPtr<SScrollBar> ScrollBar,float ScrollOffset)
```

[Разбор связанной реализации](symbols-0701.md#sym-700720)

<a id="sym-700755"></a>

## FNPAxisViewportInt32::UpdateScrollBar

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 164 · prototype

```
void FNPAxisViewportInt32::UpdateScrollBar(TSharedPtr<SScrollBar> ScrollBar) const
```

[Разбор связанной реализации](symbols-0701.md#sym-700721)

<a id="sym-700756"></a>

## FNPAxisViewportInt32::OnSizeChanged

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 167 · function

```
void FNPAxisViewportInt32::OnSizeChanged()
```

AST · строки 167–169

```
168 Пустое тело функции.
```

<a id="sym-700757"></a>

## FNPAxisViewportInt32::OnPositionChanged

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 171 · function

```
void FNPAxisViewportInt32::OnPositionChanged()
```

AST · строки 171–173

```
172 Пустое тело функции.
```

<a id="sym-700758"></a>

## FNPAxisViewportInt32::OnScaleChanged

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 175 · function

```
void FNPAxisViewportInt32::OnScaleChanged()
```

Передаёт управление UpdateMinMax без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает UpdateMinMax()
```

<a id="sym-700759"></a>

## FNPAxisViewportInt32::UpdateMinMax

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NPAxisViewportInt32.h, строка 180 · function

```
void FNPAxisViewportInt32::UpdateMinMax()
```

AST · строки 180–191

```
182 Записывает в MinPosition значение GetPosForValue(MinValue)
183 Записывает в MaxPosition значение GetPosForValue(MaxValue)
```

<a id="sym-700760"></a>

## FNetworkPredictionDrawHelpers::DrawBackground

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionDrawHelpers.cpp, строка 9 · function

```
void FNetworkPredictionDrawHelpers::DrawBackground(const FDrawContext & DrawContext,const FSlateBrush * BackgroundAreaBrush,const FLinearColor & ValidAreaColor,const FLinearColor & InvalidAreaColor,const FLinearColor & EdgeColor,const float X0,const float X1,const float X2,const float X3,const float XP,const float Y,const float H,float & OutValidAreaX,float & OutValidAreaW)
```

AST · строки 9–88

```
31 Объявляет — const FLinearColor RightValidArea = ValidAreaColor * 1.1f;
33 Если (X1 >= X3 || X2 <= X0)
35   Записывает в OutValidAreaX значение X0
36   Записывает в OutValidAreaW значение X3 - X0
39   Вызывает DrawContext.DrawBox(X0, Y, X3 - X0, H, BackgroundAreaBrush, InvalidAreaColor)
41 Иначе
43   Если (X1 > X0)
46     Вызывает DrawContext.DrawBox(X0, Y, X1 - X0, H, BackgroundAreaBrush, InvalidAreaColor)
49   Если (X2 < X3)
52     Вызывает DrawContext.DrawBox(X2 + 1.0f, Y, X3 - X2 - 1.0f, H, BackgroundAreaBrush, InvalidAreaColor)
55     Вызывает DrawContext.DrawBox(X2, Y, 1.0f, H, BackgroundAreaBrush, EdgeColor)
58   Объявляет — float ValidAreaX = FMath::Max(X1, X0);
59   Объявляет — float ValidAreaW = FMath::Min(X2, X3) - ValidAreaX;
61   Если (X1 >= X0)
64     Вызывает DrawContext.DrawBox(X1, Y, 1.0f, H, BackgroundAreaBrush, EdgeColor)
67     Обновляет ValidAreaX операцией += с 1.0f
68     Обновляет ValidAreaW операцией -= с 1.0f
71   Если (ValidAreaW > 0.0f)
74     Объявляет — const float LeftValidW = XP - ValidAreaX;
75     Объявляет — const float RightValidW = ValidAreaW - LeftValidW;
77     Вызывает DrawContext.DrawBox(ValidAreaX, Y, LeftValidW, H, BackgroundAreaBrush, ValidAreaColor)
79     Вызывает DrawContext.DrawBox(XP, Y, 1.0f, H, BackgroundAreaBrush, EdgeColor)
80     Вызывает DrawContext.DrawBox(XP+1, Y, RightValidW, H, BackgroundAreaBrush, RightValidArea)
83   Записывает в OutValidAreaX значение ValidAreaX
84   Записывает в OutValidAreaW значение ValidAreaW
87 Операция — DrawContext.LayerId++
```

<a id="sym-700761"></a>

## FNetworkPredictionDrawHelpers::DrawBackground

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionDrawHelpers.cpp, строка 91 · function

```
void FNetworkPredictionDrawHelpers::DrawBackground(const FDrawContext & DrawContext,const FSlateBrush * BackgroundAreaBrush,const float X0,const float X1,const float X2,const float X3,const float X4,const float Y,const float H)
```

AST · строки 91–107

```
101 Объявляет — const FLinearColor ValidAreaColor(0.07f, 0.07f, 0.07f, 1.0f);
102 Объявляет — const FLinearColor InvalidAreaColor(0.1f, 0.07f, 0.07f, 1.0f);
103 Объявляет — const FLinearColor EdgeColor(0.05f, 0.05f, 0.05f, 1.0f);
105 Объявляет — float ValidAreaX, ValidAreaW;
106 Вызывает FNetworkPredictionDrawHelpers::DrawBackground(DrawContext, BackgroundAreaBrush, ValidAreaColor, InvalidAreaColor, EdgeColor, X0, X1, X2, X3, X4, Y, H, ValidAreaX, ValidAreaW)
```

<a id="sym-700762"></a>

## FNetworkPredictionDrawHelpers::DrawFutureBackground

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionDrawHelpers.cpp, строка 110 · function

```
void FNetworkPredictionDrawHelpers::DrawFutureBackground(const FDrawContext & DrawContext,const FSlateBrush * BackgroundAreaBrush,const FLinearColor & Color,const float X0,const float X1,const float Y,const float H)
```

AST · строки 110–120

```
118 Вызывает DrawContext.DrawBox(X0, Y, X1 - X0, H, BackgroundAreaBrush, Color)
119 Операция — DrawContext.LayerId++
```

<a id="sym-700763"></a>

## FNetworkPredictionDrawHelpers::DrawBackground

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionDrawHelpers.h, строка 23 · prototype

```
void FNetworkPredictionDrawHelpers::DrawBackground(const FDrawContext & DrawContext,const FSlateBrush * BackgroundAreaBrush,const FLinearColor & ValidAreaColor,const FLinearColor & InvalidAreaColor,const FLinearColor & EdgeColor,const float X0,const float X1,const float X2,const float X3,const float X4,const float Y,const float H,float & OutValidAreaX,float & OutValidAreaW)
```

[Разбор связанной реализации](symbols-0701.md#sym-700760)

Комментарий исходника

```
Draw background.
X1-X2 specifies the valid area. X0-X1 and X2-X3 specifies the invalid areas.

 X0    X1    X2     X3
 ++++++|*****|++++++
 ++++++|*****|++++++
 ++++++|*****|++++++
```

<a id="sym-700764"></a>

## FNetworkPredictionDrawHelpers::DrawBackground

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionDrawHelpers.h, строка 38 · prototype

```
void FNetworkPredictionDrawHelpers::DrawBackground(const FDrawContext & DrawContext,const FSlateBrush * BackgroundAreaBrush,const float X0,const float X1,const float X2,const float X3,const float X4,const float Y,const float H)
```

[Разбор связанной реализации](symbols-0701.md#sym-700761)

<a id="sym-700765"></a>

## FNetworkPredictionDrawHelpers::DrawFutureBackground

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionDrawHelpers.h, строка 48 · prototype

```
void FNetworkPredictionDrawHelpers::DrawFutureBackground(const FDrawContext & DrawContext,const FSlateBrush * BackgroundAreaBrush,const FLinearColor & Color,const float X0,const float X1,const float Y,const float H)
```

[Разбор связанной реализации](symbols-0701.md#sym-700762)

<a id="sym-700766"></a>

## FNetworkPredictionInsightsActionManager::FNetworkPredictionInsightsActionManager

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionInsightsActionManager.h, строка 16 · function

```
FNetworkPredictionInsightsActionManager::FNetworkPredictionInsightsActionManager(class FNetworkPredictionInsightsManager * Instance)
```

AST · строки 16–18

```
17 Инициализирует — : This(Instance)
18 Пустое тело функции.
```

<a id="sym-700767"></a>

## FNetworkPredictionInsightsCommands::FNetworkPredictionInsightsCommands

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionInsightsCommands.cpp, строка 8 · function

```
FNetworkPredictionInsightsCommands::FNetworkPredictionInsightsCommands()
```

AST · строки 8–16

```
9 Инициализирует — : TCommands<FNetworkPredictionInsightsCommands>( TEXT("NetworkPredictionCommand"), // Context name for fast lookup NSLOCTEXT("Contexts", "NetworkPredictionCommand", "Network Prediction Insights"), // Localized context name for displaying NAME_None, // Parent FAppStyle::GetAppStyleSetName() // Icon Style Set )
15 Пустое тело функции.
```

<a id="sym-700768"></a>

## FNetworkPredictionInsightsCommands::RegisterCommands

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionInsightsCommands.cpp, строка 21 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void FNetworkPredictionInsightsCommands::RegisterCommands()
```

AST · строки 21–28

```
23 Вызывает UI_COMMAND(ToggleAutoScrollSimulationFrames, "AutoScroll", "Toggles auto scrolling in the simulation frame view when new data is received.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::SpaceBar))
24 Вызывает UI_COMMAND(NextEngineFrame, ">", "Advances Simulation view by one Engine Frame", EUserInterfaceActionType::Button, FInputChord(EKeys::Period))
25 Вызывает UI_COMMAND(PrevEngineFrame, "<", "Rewinds the Simulation view by one Engine Frame", EUserInterfaceActionType::Button, FInputChord(EKeys::Comma))
26 Вызывает UI_COMMAND(FirstEngineFrame, "<<", "Jump to the first frame in the Simulation View", EUserInterfaceActionType::Button, FInputChord(EKeys::Home))
27 Вызывает UI_COMMAND(LastEngineFrame, ">>", "Jump to the last frame in the Simulation View", EUserInterfaceActionType::Button, FInputChord(EKeys::End))
```

<a id="sym-700769"></a>

## FNetworkPredictionInsightsCommands::FNetworkPredictionInsightsCommands

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionInsightsCommands.h, строка 13 · prototype

```
FNetworkPredictionInsightsCommands::FNetworkPredictionInsightsCommands()
```

[Разбор связанной реализации](symbols-0701.md#sym-700767)

Комментарий исходника

```
Default constructor.
```

<a id="sym-700770"></a>

## FNetworkPredictionInsightsCommands::RegisterCommands

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionInsightsCommands.h, строка 16 · prototype

```
void FNetworkPredictionInsightsCommands::RegisterCommands()
```

Комментарий исходника

```
Initialize commands.
```

<a id="sym-700771"></a>

## FNetworkPredictionInsightsManager::FNetworkPredictionInsightsManager

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionInsightsManager.cpp, строка 11 · function

```
FNetworkPredictionInsightsManager::FNetworkPredictionInsightsManager()
```

AST · строки 11–14

```
12 Инициализирует — : ActionManager(this)
13 Пустое тело функции.
```

<a id="sym-700772"></a>

## FNetworkPredictionInsightsManager::PostConstructor

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionInsightsManager.cpp, строка 16 · function

```
void FNetworkPredictionInsightsManager::PostConstructor()
```

AST · строки 16–20

```
18 Вызывает FNetworkPredictionInsightsCommands::Register()
19 Вызывает BindCommands()
```

<a id="sym-700773"></a>

## FNetworkPredictionInsightsManager::BindCommands

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionInsightsManager.cpp, строка 22 · function

```
void FNetworkPredictionInsightsManager::BindCommands()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-700774"></a>

## FNetworkPredictionInsightsManager::~FNetworkPredictionInsightsManager

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionInsightsManager.cpp, строка 26 · function

```
FNetworkPredictionInsightsManager::~FNetworkPredictionInsightsManager()
```

Передаёт управление FNetworkPredictionInsightsCommands::Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает FNetworkPredictionInsightsCommands::Unregister()
```

<a id="sym-700775"></a>

## FNetworkPredictionInsightsManager::Get

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionInsightsManager.cpp, строка 31 · function

```
TSharedPtr<FNetworkPredictionInsightsManager> FNetworkPredictionInsightsManager::Get()
```

AST · строки 31–34

```
33 Возвращает FNetworkPredictionInsightsManager::Instance
```

<a id="sym-700776"></a>

## FNetworkPredictionInsightsManager::GetCommands

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionInsightsManager.cpp, строка 36 · function

```
const FNetworkPredictionInsightsCommands & FNetworkPredictionInsightsManager::GetCommands()
```

Возвращает результат FNetworkPredictionInsightsCommands::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 36–39

```
38 Возвращает FNetworkPredictionInsightsCommands::Get()
```

<a id="sym-700777"></a>

## FNetworkPredictionInsightsManager::GetActionManager

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionInsightsManager.cpp, строка 41 · function

```
FNetworkPredictionInsightsActionManager & FNetworkPredictionInsightsManager::GetActionManager()
```

Границы Ctags · строки 41–44

```
43 Возвращает FNetworkPredictionInsightsManager::Instance->ActionManager
```

<a id="sym-700778"></a>

## FNetworkPredictionInsightsManager::Tick

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionInsightsManager.cpp, строка 46 · function

```
bool FNetworkPredictionInsightsManager::Tick(float DeltaTime)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–49

```
48 Возвращает true
```

<a id="sym-700779"></a>

## FNetworkPredictionInsightsManager::AddProfilerWindow

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionInsightsManager.cpp, строка 51 · function

```
void FNetworkPredictionInsightsManager::AddProfilerWindow(const TSharedRef<SNPWindow> & InWindow)
```

Передаёт управление NetworkPredictionInsightsWindows.Add с аргументами InWindow. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает NetworkPredictionInsightsWindows.Add(InWindow)
```

<a id="sym-700780"></a>

## FNetworkPredictionInsightsManager::RemoveProfilerWindow

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionInsightsManager.cpp, строка 56 · function

```
void FNetworkPredictionInsightsManager::RemoveProfilerWindow(const TSharedRef<SNPWindow> & InWindow)
```

Передаёт управление NetworkPredictionInsightsWindows.Remove с аргументами InWindow. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает NetworkPredictionInsightsWindows.Remove(InWindow)
```

<a id="sym-700781"></a>

## FNetworkPredictionInsightsManager::GetProfilerWindow

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionInsightsManager.cpp, строка 61 · function

```
TSharedPtr<class SNPWindow> FNetworkPredictionInsightsManager::GetProfilerWindow(int32 Index) const
```

AST · строки 61–64

```
63 Возвращает NetworkPredictionInsightsWindows[Index].Pin()
```

<a id="sym-700782"></a>

## FNetworkPredictionInsightsManager::OnSessionChanged

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionInsightsManager.cpp, строка 66 · function

```
void FNetworkPredictionInsightsManager::OnSessionChanged()
```

AST · строки 66–76

```
68 Перебор — for (TWeakPtr<SNPWindow> WndWeakPtr : NetworkPredictionInsightsWindows)
70   Объявляет — TSharedPtr<SNPWindow> Wnd = WndWeakPtr.Pin();
71   Если (Wnd.IsValid())
73     Вызывает Wnd->Reset()
```

<a id="sym-700783"></a>

## FNetworkPredictionInsightsManager::FNetworkPredictionInsightsManager

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionInsightsManager.h, строка 19 · prototype

```
FNetworkPredictionInsightsManager::FNetworkPredictionInsightsManager()
```

[Разбор связанной реализации](symbols-0701.md#sym-700771)

Комментарий исходника

```
Creates the Networking Profiler (Networking Insights) manager, only one instance can exist.
```

<a id="sym-700784"></a>

## FNetworkPredictionInsightsManager::~FNetworkPredictionInsightsManager

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionInsightsManager.h, строка 22 · prototype

```
FNetworkPredictionInsightsManager::~FNetworkPredictionInsightsManager()
```

[Разбор связанной реализации](symbols-0701.md#sym-700774)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-700785"></a>

## FNetworkPredictionInsightsManager::Initialize

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionInsightsManager.h, строка 25 · function

```
TSharedPtr<FNetworkPredictionInsightsManager> FNetworkPredictionInsightsManager::Initialize()
```

AST · строки 25–36

```
27 Если (FNetworkPredictionInsightsManager::Instance.IsValid())
29   Вызывает FNetworkPredictionInsightsManager::Instance.Reset()
32 Записывает в FNetworkPredictionInsightsManager::Instance значение MakeShared<FNetworkPredictionInsightsManager>()
33 Вызывает FNetworkPredictionInsightsManager::Instance->PostConstructor()
35 Возвращает FNetworkPredictionInsightsManager::Instance
```

<a id="sym-700786"></a>

## FNetworkPredictionInsightsManager::Shutdown

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionInsightsManager.h, строка 39 · function

```
void FNetworkPredictionInsightsManager::Shutdown()
```

Передаёт управление FNetworkPredictionInsightsManager::Instance.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает FNetworkPredictionInsightsManager::Instance.Reset()
```

<a id="sym-700787"></a>

## FNetworkPredictionInsightsManager::PostConstructor

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionInsightsManager.h, строка 46 · prototype

```
void FNetworkPredictionInsightsManager::PostConstructor()
```

[Разбор связанной реализации](symbols-0701.md#sym-700772)

Комментарий исходника

```
Finishes initialization of the profiler manager.
```

<a id="sym-700788"></a>

## FNetworkPredictionInsightsManager::BindCommands

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionInsightsManager.h, строка 49 · prototype

```
void FNetworkPredictionInsightsManager::BindCommands()
```

[Разбор связанной реализации](symbols-0701.md#sym-700773)

Комментарий исходника

```
Binds our UI commands to delegates.
```

<a id="sym-700789"></a>

## FNetworkPredictionInsightsManager::Get

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionInsightsManager.h, строка 56 · prototype

```
TSharedPtr<FNetworkPredictionInsightsManager> FNetworkPredictionInsightsManager::Get()
```

[Разбор связанной реализации](symbols-0701.md#sym-700775)

Комментарий исходника

```
@return the global instance of the Network Prediction Insights manager.
This is an internal singleton and cannot be used outside NetworkPredictionInsights module.
```

<a id="sym-700790"></a>

## FNetworkPredictionInsightsManager::GetCommands

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionInsightsManager.h, строка 62 · prototype

```
const class FNetworkPredictionInsightsCommands & FNetworkPredictionInsightsManager::GetCommands()
```

[Разбор связанной реализации](symbols-0701.md#sym-700776)

Комментарий исходника

```
@return an instance of the Networking Profiler commands.
```

<a id="sym-700791"></a>

## FNetworkPredictionInsightsManager::GetActionManager

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionInsightsManager.h, строка 65 · prototype

```
FNetworkPredictionInsightsActionManager & FNetworkPredictionInsightsManager::GetActionManager()
```

[Разбор связанной реализации](symbols-0701.md#sym-700777)

Комментарий исходника

```
@return an instance of the Networking Profiler action manager.
```

<a id="sym-700792"></a>

## FNetworkPredictionInsightsManager::AddProfilerWindow

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionInsightsManager.h, строка 67 · prototype

```
void FNetworkPredictionInsightsManager::AddProfilerWindow(const TSharedRef<SNPWindow> & InWindow)
```

[Разбор связанной реализации](symbols-0701.md#sym-700779)

<a id="sym-700793"></a>

## FNetworkPredictionInsightsManager::RemoveProfilerWindow

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionInsightsManager.h, строка 69 · prototype

```
void FNetworkPredictionInsightsManager::RemoveProfilerWindow(const TSharedRef<SNPWindow> & InWindow)
```

[Разбор связанной реализации](symbols-0701.md#sym-700780)

<a id="sym-700794"></a>

## FNetworkPredictionInsightsManager::GetProfilerWindow

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionInsightsManager.h, строка 75 · prototype

```
TSharedPtr<class SNPWindow> FNetworkPredictionInsightsManager::GetProfilerWindow(int32 Index) const
```

[Разбор связанной реализации](symbols-0701.md#sym-700781)

Комментарий исходника

```
Converts profiler window weak pointer to a shared pointer and returns it.
Make sure the returned pointer is valid before trying to dereference it.
```

<a id="sym-700795"></a>

## FNetworkPredictionInsightsManager::OnSessionChanged

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionInsightsManager.h, строка 79 · prototype

```
void FNetworkPredictionInsightsManager::OnSessionChanged()
```

[Разбор связанной реализации](symbols-0701.md#sym-700782)

<a id="sym-700796"></a>

## FNetworkPredictionInsightsManager::Tick

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/NetworkPredictionInsightsManager.h, строка 83 · prototype

```
bool FNetworkPredictionInsightsManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0701.md#sym-700778)

Комментарий исходника

```
Updates this manager, done through FCoreTicker.
```

<a id="sym-700797"></a>

## SNPSimFrameContents::SNPSimFrameContents

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameContents.cpp, строка 15 · function

```
SNPSimFrameContents::SNPSimFrameContents()
```

AST · строки 15–18

```
16 Пустое тело функции.
```

<a id="sym-700798"></a>

## SNPSimFrameContents::~SNPSimFrameContents

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameContents.cpp, строка 19 · function

```
SNPSimFrameContents::~SNPSimFrameContents()
```

AST · строки 19–22

```
20 Пустое тело функции.
```

<a id="sym-700799"></a>

## SNPSimFrameContents::Reset

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameContents.cpp, строка 24 · function

```
void SNPSimFrameContents::Reset()
```

AST · строки 24–27

```
25 Пустое тело функции.
```

<a id="sym-700800"></a>

## SNPSimFrameContents::Construct

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameContents.cpp, строка 29 · function

```
void SNPSimFrameContents::Construct(const FArguments & InArgs,TSharedPtr<SNPWindow> InNPWindow)
```

AST · строки 29–58

```
31 Записывает в NPWindow значение InNPWindow
32 Операция — ChildSlot [ SNew(SOverlay) .Visibility(EVisibility::SelfHitTestInvisible) + SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Top) .Padding(FMargin(0, 0, 0, 0)) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(2.0f) .AutoHeight() [ SAssignNew(ContentsHBoxPtr, SHorizontalBox) ] +SVerticalBox::Slot() .Padding(2.0f) .AutoHeight() [ SAssignNew(SystemFaultsVBoxPtr, SVerticalBox) ] ] ]
```

<a id="sym-700801"></a>

## SNPSimFrameContents::NotifyContentClicked

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameContents.cpp, строка 60 · function

```
void SNPSimFrameContents::NotifyContentClicked(const FSimContentsView & InContent)
```

AST с фрагментами · строки 60–430

```
62 Операция — struct FUserStateWidgetInfo { const FSimulationData::FUserState* State = nullptr; const TCHAR* Heading = nullptr; FLinearColor Color = FLinearColor::White; }
69 Объявляет — auto MakeUserStateWidget = [&](const FUserStateWidgetInfo& Info, const TCHAR* HighlightUserStr, bool bHighlightAsWarning) { FString HeaderText; FString UserStr; uint64 EngineFrameHyperLink = 0; if (Info.State) { HeaderText = FString::Printf(TEXT("%s [Sim: %d. <a id=\"engine\">Engine: %" UINT64_FMT "</>. %s]"), Info.Heading, Info.State->SimFrame, Info.State->EngineFrame, LexToString(Info.State->Source)); UserStr = Info.State->UserStr; if (HighlightUserStr) { const int32 StartIdx = UserStr.Find(HighlightUserStr); if (StartIdx != INDEX_NONE) { if (bHighlightAsWarning) { UserStr.InsertAt(StartIdx, TEXT("<TextBlock.ShadowedTextWarning>")); } else { UserStr.InsertAt(StartIdx, TEXT("<RichTextBlock.Bold>")); } const int32 EndIdx = UserStr.Find(TEXT("\n"), ESearchCase::IgnoreCase, ESearchDir::FromStart, StartIdx); UserStr.InsertAt(EndIdx == INDEX_NONE ? UserStr.Len()-1 : EndIdx, TEXT("</>")); } } if (Info.State->OOBStr) { UserStr += FString::Printf(TEXT("\nOOB Mod:\n%s"), Info.State->OOBStr); } EngineFrameHyperLink = Info.State->EngineFrame; } else { HeaderText = FString::Printf(TEXT("%s [State not found!]"), Info.Heading); } const FTextBlockStyle& TextStyle = FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText"); TSharedRef<FRichTextLayoutMarshaller> RichTextMarshaller = FRichTextLayoutMarshaller::Create( TArray<TSharedRef<ITextDecorator>>(), //&FCoreStyle::Get() &FAppStyle::Get() ); return SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .Padding(0.0f, 4.0f, 0.0f, 4.0f) [ /* SNew(STextBlock) .Text(FText::FromString(HeaderText)) .ColorAndOpacity(Info.Color) */ SNew( SRichTextBlock ) .Text(FText::FromString(HeaderText)) //.HighlightText( FText::FromString(TEXT("Loc:"))) //.TextStyle(&TextStyle) //.AutoWrapText(true) //.DecoratorStyleSet( &FAppStyle::Get() ) .DecoratorStyleSet( &FCoreStyle::Get() ) +SRichTextBlock::HyperlinkDecorator( TEXT("engine"), FSlateHyperlinkRun::FOnClick::CreateLambda([this, EngineFrameHyperLink](const FSlateHyperlinkRun::FMetadata& Metadata) { NPWindow->SetEngineFrame(EngineFrameHyperLink, true); } ) ) ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) [ /* SNew(SEditableText) .IsReadOnly(true) .Text(FText::FromString(UserStr)) .ColorAndOpacity(Info.Color) */ SNew(SMultiLineEditableText) .Text(FText::FromString(UserStr)) .Marshaller(RichTextMarshaller) .IsReadOnly(true) ]; };
158 Объявляет — auto AddUserStateVSlots = [&](const TArrayView<const FUserStateWidgetInfo>& Source, const TCHAR* HighlightUserStr=nullptr, bool bHighlightAsWarning=false) { TSharedPtr<SVerticalBox> VBox; ContentsHBoxPtr->AddSlot() .AutoWidth() .VAlign(VAlign_Top) .HAlign(HAlign_Left) [ SAssignNew(VBox, SVerticalBox) ]; auto ConditionalMake = [&](const FUserStateWidgetInfo& Info) { if (Info.State) { VBox->AddSlot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Top) .Padding(4.0f, 4.0f, 4.0f, 4.0f) [ MakeUserStateWidget(Info, HighlightUserStr, bHighlightAsWarning) ]; } }; for (const FUserStateWidgetInfo& Info : Source) { ConditionalMake(Info); } };
191 Вызывает ContentsHBoxPtr->ClearChildren()
196 Объявляет — FString GroupNameStr = InContent.SimView->ConstData.GroupName.ToString();
197 Объявляет — FString NetRoleStr = LexToString(InContent.SimView->SparseData->NetRole);
199 Объявляет — FString SimInfoText;
200 Обновляет SimInfoText операцией += с FString::Format(TEXT( "{0}\n" "Sim Group: {1}\n" "SimID: {2}\n" "TraceID: {3}\n" "NetRole: {4}\n" "ServiceMask: {5}\n" "TickingMode: {6}\n" ""), { *InContent.SimView->ConstData.DebugName, *GroupNameStr, InContent.SimView->ConstData.ID.SimID, InContent.SimView->TraceID, *NetRoleStr, InContent.SimView->SparseData->ServiceMask, LexToString(InContent.SimView->SparseData->TickingPolicy) })
219 Объявляет — TSharedPtr<SVerticalBox> VertBox;
221 Операция — ContentsHBoxPtr->AddSlot() .AutoWidth() .VAlign(VAlign_Top) .HAlign(HAlign_Left) .Padding(4.0f, 4.0f, 4.0f, 4.0f) [ SAssignNew(VertBox, SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Top) .Padding(4.0f, 4.0f, 4.0f, 4.0f) [ SNew(STextBlock) .Text(FText::FromString(SimInfoText)) ] ]
242 Если (InContent.SimTick)
244   Объявляет — TSharedRef<FRichTextLayoutMarshaller> RichTextMarshaller = FRichTextLayoutMarshaller::Create( TArray<TSharedRef<ITextDecorator>>(), &FAppStyle::Get());
247   Объявляет — FString TickText;
249   Объявляет — const FSimulationData::FTick& SimTick = *InContent.SimTick;
250   Объявляет — FString ReconcileStr;
252   Объявляет — bool bHighlightAsWarning = true;
254   Если (SimTick.bReconcileDueToOffsetChange || SimTick.ReconcileStr)
256     Записывает в ReconcileStr значение "Required Reconcile:\n"
257     Если (SimTick.bReconcileDueToOffsetChange)
259       Записывает в bHighlightAsWarning значение false
260       Обновляет ReconcileStr операцией += с TEXT("  <TextBlock.ShadowedTextWarning>InputCmd Offset Changed!</>\n")
262     Если (SimTick.ReconcileStr)
264       Обновляет ReconcileStr операцией += с TEXT("  ")
265       Обновляет ReconcileStr операцией += с SimTick.ReconcileStr
269   Обновляет TickText операцией += с FString::Format(TEXT( "Simulation Frame {0}\n" "Local Offset {1}\n" "Start Simulation MS: {2}\n" "End Simulation MS: {3}\n" "Delta Simulation MS: {4}\n" "Num Buffered InputCmds: {5}\n" "Input Buffer Fault: {6}\n" "Repredict: {7}\n" "Confirmed Engine Frame: {8}\n" "Trashed Engine Frame: {9}\n" "GFrameNumber: {10}\n\n" "{11}\n\n"), { SimTick.OutputFrame, SimTick.LocalOffsetFrame, SimTick.StartMS, SimTick.EndMS, (SimTick.EndMS - SimTick.StartMS), SimTick.NumBufferedInputCmds, SimTick.bInputFault, SimTick.bRepredict, SimTick.ConfirmedEngineFrame, SimTick.TrashedEngineFrame, SimTick.EngineFrame, ReconcileStr })
297   Операция — VertBox->AddSlot() .AutoHeight() .VAlign(VAlign_Top) .HAlign(HAlign_Left) .Padding(4.0f, 4.0f, 4.0f, 4.0f) [ /* SNew(STextBlock) .Text(FText::FromString(TickText)) */ SNew(SMultiLineEditableText) .Text(FText::FromString(TickText)) .Marshaller(RichTextMarshaller) .IsReadOnly(true) ]
317   Объявляет — const int32 InputFrame = SimTick.OutputFrame - 1;
319   Объявляет — const FSimulationData::FUserState* InputCmd = InContent.SimView->UserData.Get(ENP_UserState::Input, InputFrame, InContent.SimTick->EngineFrame, (uint8)ENP_UserStateSource::NetRecv);
321   Объявляет — const FSimulationData::FUserState* InSyncState = InContent.SimView->UserData.Get(ENP_UserState::Sync, InputFrame, InContent.SimTick->EngineFrame, (uint8)ENP_UserStateSource::NetRecv);
322   Объявляет — const FSimulationData::FUserState* InAuxState = InContent.SimView->UserData.Get(ENP_UserState::Aux, InputFrame, InContent.SimTick->EngineFrame, (uint8)ENP_UserStateSource::NetRecv);
324   Объявляет — const FSimulationData::FUserState* OutSyncState = InContent.SimView->UserData.Get(ENP_UserState::Sync, SimTick.OutputFrame, InContent.SimTick->EngineFrame, (uint8)ENP_UserStateSource::NetRecv);
325   Объявляет — const FSimulationData::FUserState* OutAuxState = InContent.SimView->UserData.Get(ENP_UserState::Aux, SimTick.OutputFrame, InContent.SimTick->EngineFrame, (uint8)ENP_UserStateSource::NetRecv);
327   Объявляет — const FSimulationData::FUserState* InPhysicsState = InContent.SimView->UserData.Get(ENP_UserState::Physics, InputFrame, InContent.SimTick->EngineFrame, (uint8)ENP_UserStateSource::NetRecv);
329   Вызывает AddUserStateVSlots( { FUserStateWidgetInfo{ InputCmd, TEXT("Input Cmd"), FLinearColor::White } })
330   Вызывает AddUserStateVSlots( { FUserStateWidgetInfo{ InSyncState, TEXT("In Sync"), FLinearColor::White }, FUserStateWidgetInfo{ InAuxState, TEXT("In Aux"), FLinearColor::White } }, SimTick.ReconcileStr, bHighlightAsWarning)
332   Вызывает AddUserStateVSlots( { FUserStateWidgetInfo{ InPhysicsState, TEXT("Physics"), FLinearColor::White } }, SimTick.ReconcileStr, bHighlightAsWarning)
334   Если (InAuxState != OutAuxState)
336     Вызывает AddUserStateVSlots( { FUserStateWidgetInfo{ OutSyncState, TEXT("Out Sync"), FLinearColor::White }, FUserStateWidgetInfo{ OutAuxState, TEXT("Out Aux"), FLinearColor::White } })
338   Иначе
340     Вызывает AddUserStateVSlots( { FUserStateWidgetInfo{ OutSyncState, TEXT("Out Sync"), FLinearColor::White }, FUserStateWidgetInfo{ OutAuxState, TEXT("Out Aux (No Change)"), FLinearColor::Gray} })
348 Если (InContent.NetRecv)
350   Объявляет — const FSimulationData::FNetSerializeRecv& NetRecv = *InContent.NetRecv;
352   Объявляет — FString NetRecvText = FString::Format(TEXT( "Net Receive:\n" "SimFrame: {0}\n" "SimTime MS: {1}\n" "Status:  {2}\n" "GFrameNumber: {3}\n"), { NetRecv.Frame, NetRecv.SimTimeMS, LexToString(NetRecv.Status), NetRecv.EngineFrame });
365   Операция — ContentsHBoxPtr->AddSlot() .AutoWidth() .VAlign(VAlign_Top) .HAlign(HAlign_Left) .Padding(4.0f, 0.0f, 4.0f, 0.0f) [ SAssignNew(VertBox, SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Top) .Padding(4.0f, 4.0f, 4.0f, 4.0f) [ SNew(STextBlock) .Text(FText::FromString(NetRecvText)) ] ]
383   Объявляет — uint8 Mask = ~((uint8)ENP_UserStateSource::NetRecv | (uint8)ENP_UserStateSource::NetRecvCommit);
384   Объявляет — const FSimulationData::FUserState* RecvInputCmd = InContent.SimView->UserData.Get(ENP_UserState::Input, InContent.NetRecv->Frame, InContent.NetRecv->EngineFrame, Mask);
385   Объявляет — const FSimulationData::FUserState* RecvSyncState = InContent.SimView->UserData.Get(ENP_UserState::Sync, InContent.NetRecv->Frame, InContent.NetRecv->EngineFrame, Mask);
386   Объявляет — const FSimulationData::FUserState* RecvAuxState = InContent.SimView->UserData.Get(ENP_UserState::Aux, InContent.NetRecv->Frame, InContent.NetRecv->EngineFrame, Mask);
387   Объявляет — const FSimulationData::FUserState* RecvPhysicsState = InContent.SimView->UserData.Get(ENP_UserState::Physics, InContent.NetRecv->Frame, InContent.NetRecv->EngineFrame, Mask);
389   Объявляет — auto SelectColor = [](const FSimulationData::FUserState* UserState) { return UserState && UserState->Source == ENP_UserStateSource::NetRecvCommit ? FLinearColor::White : FLinearColor::Gray; };
394   Вызывает AddUserStateVSlots( { FUserStateWidgetInfo{ RecvInputCmd, TEXT("Recv InputCmd"), SelectColor(RecvInputCmd) }, FUserStateWidgetInfo{ RecvSyncState, TEXT("Recv Sync"), SelectColor(RecvSyncState) }, FUserStateWidgetInfo{ RecvAuxState, TEXT("Recv Aux"), SelectColor(RecvAuxState) }, FUserStateWidgetInfo{ RecvPhysicsState, TEXT("Recv Physics"), SelectColor(RecvAuxState) }, })
407 Вызывает SystemFaultsVBoxPtr->ClearChildren()
409 Если (InContent.NetRecv && InContent.NetRecv->SystemFaults.Num() > 0)
411   Объявляет — FString FaultString = TEXT("NetRecv Faults:\n");
413   Перебор — for (const FSimulationData::FSystemFault& Fault : InContent.NetRecv->SystemFaults)
415     Вызывает FaultString.Append(Fault.Str)
416     Вызывает FaultString.Append(TEXT("\n"))
419   Операция — SystemFaultsVBoxPtr->AddSlot() .AutoHeight() .VAlign(VAlign_Top) .HAlign(HAlign_Left) .Padding(4.0f, 4.0f, 4.0f, 4.0f) [ SNew(SEditableText) .IsReadOnly(true) .Text(FText::FromString(FaultString)) ]
```

<a id="sym-700802"></a>

## SNPSimFrameContents::NotifyContentClicked::__anonbf571fea0102

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameContents.cpp, строка 70 · function

```
SNPSimFrameContents::NotifyContentClicked::__anonbf571fea0102(const FUserStateWidgetInfo& Info, const TCHAR* HighlightUserStr, bool bHighlightAsWarning)
```

Лямбда AST с фрагментами · строки 70–156

```
69 Захват лямбды — [&]
71 Объявляет — FString HeaderText;
72 Объявляет — FString UserStr;
73 Объявляет — uint64 EngineFrameHyperLink = 0;
74 Если (Info.State)
76   Записывает в HeaderText значение FString::Printf(TEXT("%s [Sim: %d. <a id=\"engine\">Engine: %" UINT64_FMT "</>. %s]"), Info.Heading, Info.State->SimFrame, Info.State->EngineFrame, LexToString(Info.State->Source))
77   Записывает в UserStr значение Info.State->UserStr
79   Если (HighlightUserStr)
81     Объявляет — const int32 StartIdx = UserStr.Find(HighlightUserStr);
82     Если (StartIdx != INDEX_NONE)
84       Если (bHighlightAsWarning)
86         Вызывает UserStr.InsertAt(StartIdx, TEXT("<TextBlock.ShadowedTextWarning>"))
88       Иначе
90         Вызывает UserStr.InsertAt(StartIdx, TEXT("<RichTextBlock.Bold>"))
93       Объявляет — const int32 EndIdx = UserStr.Find(TEXT("\n"), ESearchCase::IgnoreCase, ESearchDir::FromStart, StartIdx);
94       Вызывает UserStr.InsertAt(EndIdx == INDEX_NONE ? UserStr.Len()-1 : EndIdx, TEXT("</>"))
98   Если (Info.State->OOBStr)
100     Обновляет UserStr операцией += с FString::Printf(TEXT("\nOOB Mod:\n%s"), Info.State->OOBStr)
103   Записывает в EngineFrameHyperLink значение Info.State->EngineFrame
105 Иначе
107   Записывает в HeaderText значение FString::Printf(TEXT("%s [State not found!]"), Info.Heading)
110 Объявляет — const FTextBlockStyle& TextStyle = FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText");
112 Объявляет — TSharedRef<FRichTextLayoutMarshaller> RichTextMarshaller = FRichTextLayoutMarshaller::Create( TArray<TSharedRef<ITextDecorator>>(), //&FCoreStyle::Get() &FAppStyle::Get() );
118 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .Padding(0.0f, 4.0f, 0.0f, 4.0f) [ /* SNew(STextBlock) .Text(FText::FromString(HeaderText)) .ColorAndOpacity(Info.Color) */ SNew( SRichTextBlock ) .Text(FText::FromString(HeaderText)) //.HighlightText( FText::FromString(TEXT("Loc:"))) //.TextStyle(&TextStyle) //.AutoWrapText(true) //.DecoratorStyleSet( &FAppStyle::Get() ) .DecoratorStyleSet( &FCoreStyle::Get() ) +SRichTextBlock::HyperlinkDecorator( TEXT("engine"), FSlateHyperlinkRun::FOnClick::CreateLambda([this, EngineFrameHyperLink](const FSlateHyperlinkRun::FMetadata& Metadata) { NPWindow->SetEngineFrame(EngineFrameHyperLink, true); } ) ) ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) [ /* SNew(SEditableText) .IsReadOnly(true) .Text(FText::FromString(UserStr)) .ColorAndOpacity(Info.Color) */ SNew(SMultiLineEditableText) .Text(FText::FromString(UserStr)) .Marshaller(RichTextMarshaller) .IsReadOnly(true) ]
```

<a id="sym-700803"></a>

## SNPSimFrameContents::NotifyContentClicked::__anonbf571fea0102::__anonbf571fea0202

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameContents.cpp, строка 136 · function

```
SNPSimFrameContents::NotifyContentClicked::__anonbf571fea0102::__anonbf571fea0202(const FSlateHyperlinkRun::FMetadata& Metadata)
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — [this, EngineFrameHyperLink]
136 Вызывает NPWindow->SetEngineFrame(EngineFrameHyperLink, true)
```

<a id="sym-700804"></a>

## SNPSimFrameContents::NotifyContentClicked::__anonbf571fea0302

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameContents.cpp, строка 159 · function

```
SNPSimFrameContents::NotifyContentClicked::__anonbf571fea0302(const TArrayView<const FUserStateWidgetInfo>& Source, const TCHAR* HighlightUserStr=nullptr, bool bHighlightAsWarning=false)
```

Лямбда AST · строки 159–188

```
158 Захват лямбды — [&]
160 Объявляет — TSharedPtr<SVerticalBox> VBox;
161 Операция — ContentsHBoxPtr->AddSlot() .AutoWidth() .VAlign(VAlign_Top) .HAlign(HAlign_Left) [ SAssignNew(VBox, SVerticalBox) ]
169 Объявляет — auto ConditionalMake = [&](const FUserStateWidgetInfo& Info) { if (Info.State) { VBox->AddSlot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Top) .Padding(4.0f, 4.0f, 4.0f, 4.0f) [ MakeUserStateWidget(Info, HighlightUserStr, bHighlightAsWarning) ]; } };
184 Перебор — for (const FUserStateWidgetInfo& Info : Source)
186   Вызывает ConditionalMake(Info)
```

<a id="sym-700805"></a>

## SNPSimFrameContents::NotifyContentClicked::__anonbf571fea0302::__anonbf571fea0402

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameContents.cpp, строка 170 · function

```
SNPSimFrameContents::NotifyContentClicked::__anonbf571fea0302::__anonbf571fea0402(const FUserStateWidgetInfo& Info)
```

Лямбда AST · строки 170–182

```
169 Захват лямбды — [&]
171 Если (Info.State)
173   Операция — VBox->AddSlot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Top) .Padding(4.0f, 4.0f, 4.0f, 4.0f) [ MakeUserStateWidget(Info, HighlightUserStr, bHighlightAsWarning) ]
```

<a id="sym-700806"></a>

## SNPSimFrameContents::NotifyContentClicked::__anonbf571fea0502

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameContents.cpp, строка 390 · function

```
SNPSimFrameContents::NotifyContentClicked::__anonbf571fea0502(const FSimulationData::FUserState* UserState)
```

Лямбда AST · строки 390–392

```
389 Захват лямбды — []
391 Возвращает UserState && UserState->Source == ENP_UserStateSource::NetRecvCommit ? FLinearColor::White : FLinearColor::Gray
```

<a id="sym-700807"></a>

## SNPSimFrameContents::SNPSimFrameContents

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameContents.h, строка 18 · prototype

```
SNPSimFrameContents::SNPSimFrameContents()
```

[Разбор связанной реализации](symbols-0701.md#sym-700797)

<a id="sym-700808"></a>

## SNPSimFrameContents::~SNPSimFrameContents

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameContents.h, строка 19 · prototype

```
SNPSimFrameContents::~SNPSimFrameContents()
```

[Разбор связанной реализации](symbols-0701.md#sym-700798)

<a id="sym-700809"></a>

## SNPSimFrameContents::Reset

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameContents.h, строка 21 · prototype

```
void SNPSimFrameContents::Reset()
```

[Разбор связанной реализации](symbols-0701.md#sym-700799)

<a id="sym-700810"></a>

## SNPSimFrameContents::SLATE_BEGIN_ARGS

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameContents.h, строка 23 · function

```
SNPSimFrameContents::SLATE_BEGIN_ARGS(SNPSimFrameContents)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-700811"></a>

## SNPSimFrameContents::SLATE_END_ARGS

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameContents.h, строка 24 · prototype

```
SNPSimFrameContents::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-700812"></a>

## SNPSimFrameContents::NotifyContentClicked

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameContents.h, строка 28 · prototype

```
void SNPSimFrameContents::NotifyContentClicked(const FSimContentsView & InView)
```

[Разбор связанной реализации](symbols-0701.md#sym-700801)

<a id="sym-700813"></a>

## FSimFrameViewDrawHelper::FSimFrameViewDrawHelper

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 22 · function

```
FSimFrameViewDrawHelper::FSimFrameViewDrawHelper(const FDrawContext & InDrawContext,const FSimFrameViewport & InViewport)
```

AST · строки 22–31

```
23 Инициализирует — : DrawContext(InDrawContext) , Viewport(InViewport) , WhiteBrush(FAppStyle::Get().GetBrush("WhiteBrush")) , HoveredEventBorderBrush(FAppStyle::Get().GetBrush("HoveredEventBorder")) , SelectedEventBorderBrush(FAppStyle::Get().GetBrush("SelectedEventBorder")) , SelectionFont(FCoreStyle::GetDefaultFontStyle("Regular", 8))
29 Пустое тело функции.
```

<a id="sym-700814"></a>

## FSimFrameViewDrawHelper::DrawBackground

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 34 · function

```
void FSimFrameViewDrawHelper::DrawBackground(FSimTime Presentable) const
```

AST · строки 34–49

```
36 Объявляет — const FNPAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
38 Объявляет — const float X0 = 0.0f;
39 Объявляет — const float X1 = ViewportX.GetMinPos() - ViewportX.GetPos();
40 Объявляет — const float X2 = ViewportX.GetMaxPos() - ViewportX.GetPos();
41 Объявляет — const float X3 = FMath::CeilToFloat(Viewport.GetWidth());
43 Объявляет — const float Y = 0.0f;
44 Объявляет — const float H = FMath::CeilToFloat(Viewport.GetHeight());
46 Объявляет — const float X4 = ViewportX.GetOffsetForValue(Presentable);
48 Вызывает FNetworkPredictionDrawHelpers::DrawBackground(DrawContext, WhiteBrush, X0, X1, X2, X3, X4, Y, H)
```

<a id="sym-700815"></a>

## FSimFrameViewDrawHelper::GetFramColorByStatus

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 51 · function

```
FLinearColor FSimFrameViewDrawHelper::GetFramColorByStatus(ESimFrameStatus Status,const bool bDesaturate) const
```

AST · строки 51–80

```
53 Объявляет — auto GetBaseColor = [Status]() -> FLinearColor { constexpr float Alpha = 1.0f; switch (Status) { case ESimFrameStatus::Predicted: return FLinearColor(0.33f, 0.33f, 1.00f, Alpha); case ESimFrameStatus::Repredicted: return FLinearColor(0.29f, 0.16f, 0.70f, Alpha); case ESimFrameStatus::Confirmed: return FLinearColor(0.33f, 1.0f, 0.33f, Alpha); case ESimFrameStatus::Trashed: return FLinearColor(1.0f, 0.33f, 0.33f, Alpha); case ESimFrameStatus::Abandoned: return FLinearColor(0.25f, 0.25f, 0.25f, Alpha); default: return FLinearColor(1.0f, 1.0f, 1.0f, Alpha); } };
73 Объявляет — FLinearColor Color = GetBaseColor();
74 Если (bDesaturate)
76   Объявляет — static float d = 0.2f;
77   Записывает в Color значение Color.Desaturate(d)
79 Возвращает Color
```

<a id="sym-700816"></a>

## FSimFrameViewDrawHelper::GetFramColorByStatus::__anonaf1ac1d70102

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 54 · function

```
FLinearColor FSimFrameViewDrawHelper::GetFramColorByStatus::__anonaf1ac1d70102()
```

Лямбда AST · строки 54–71

```
53 Захват лямбды — [Status]
55 Объявляет — constexpr float Alpha = 1.0f;
56 Выбор ветви — switch (Status)
58   Ветка ESimFrameStatus::Predicted
59     Возвращает FLinearColor(0.33f, 0.33f, 1.00f, Alpha)
60   Ветка ESimFrameStatus::Repredicted
61     Возвращает FLinearColor(0.29f, 0.16f, 0.70f, Alpha)
62   Ветка ESimFrameStatus::Confirmed
63     Возвращает FLinearColor(0.33f, 1.0f, 0.33f, Alpha)
64   Ветка ESimFrameStatus::Trashed
65     Возвращает FLinearColor(1.0f, 0.33f, 0.33f, Alpha)
66   Ветка ESimFrameStatus::Abandoned
67     Возвращает FLinearColor(0.25f, 0.25f, 0.25f, Alpha)
68   Ветка default
69     Возвращает FLinearColor(1.0f, 1.0f, 1.0f, Alpha)
```

<a id="sym-700817"></a>

## FSimFrameViewDrawHelper::GetRecvColorByStatus

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 82 · function

```
FLinearColor FSimFrameViewDrawHelper::GetRecvColorByStatus(ENetSerializeRecvStatus Status) const
```

AST · строки 82–108

```
84 Объявляет — constexpr float Alpha = 1.0f;
85 Выбор ветви — switch (Status)
87   Ветка ENetSerializeRecvStatus::Unknown
88     Возвращает FLinearColor(1.0f, 1.0f, 1.0f, Alpha)
90   Ветка ENetSerializeRecvStatus::Confirm
91     Возвращает FLinearColor(0.25f, 1.f, 0.25f, Alpha)
93   Ветка ENetSerializeRecvStatus::Rollback
94     Возвращает FLinearColor(1.25f, 0.25f, 0.25f, Alpha)
96   Ветка ENetSerializeRecvStatus::Jump
97     Возвращает FLinearColor(1.f, 1.f, 0.25f, Alpha)
99   Ветка ENetSerializeRecvStatus::Fault
100     Возвращает FLinearColor(1.f, 0.25f, 1.f, Alpha)
102   Ветка ENetSerializeRecvStatus::Stale
103     Возвращает FLinearColor(0.25f, 0.25f, 0.25f, Alpha)
105   Ветка default
106     Возвращает FLinearColor(1.0f, 0.0f, 0.0f, Alpha)
```

<a id="sym-700818"></a>

## FSimFrameViewDrawHelper::DrawCached

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 110 · function

```
void FSimFrameViewDrawHelper::DrawCached(const FSimulationFrameView & View,float MinY) const
```

AST · строки 110–239

```
112 Объявляет — const FSlateFontInfo& Font = FCoreStyle::GetDefaultFontStyle("Regular", 8);
113 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
114 Объявляет — const float MinWidthForEmbeddedText = FontMeasureService->Measure(TEXT("XXXXX"), Font).X;
116 Объявляет — const FLinearColor TextColor(0.69804f, 0.69804f, 0.69804f);
117 Объявляет — float PulseFactor = FMath::Lerp<float>(0.25f, 1.0f, SNPSimFrameView::PulsePCT);
118 Объявляет — const FLinearColor PulseColor = FLinearColor(PulseFactor, PulseFactor, PulseFactor, 1.f);
119 Объявляет — const FLinearColor SelectedColor(1.0f, 0.5f, 0.0f);
120 Объявляет — const FLinearColor SelectedPulseColor(1.0f * PulseFactor, 0.5f * PulseFactor, 0.0f);
122 Объявляет — const FLinearColor SearchHighlightColor(1.0f, 1.0f, 0.15f);
123 Объявляет — const FLinearColor SearchHighlightPulseColor(1.0f * PulseFactor, 1.0f * PulseFactor, 0.25f);
125 Объявляет — auto SelectBorderColor = [&](const bool bPulse, const bool bSelected, const bool bSearchHighlighted, const FLinearColor& ColorFill) { if (bSelected) { return bPulse ? SelectedPulseColor : SelectedColor; } if (bSearchHighlighted) { return bPulse ? SearchHighlightPulseColor : SearchHighlightColor; } return bPulse ? PulseColor: FLinearColor(ColorFill.R * 0.25f, ColorFill.G * 0.25f, ColorFill.B * 0.25f, ColorFill.A); };
139 Объявляет — auto DrawTick = [&](const FSimulationTrack::FSubTrack::FDrawTick& Tick, const float Y, const float H) { const FSimulationTrack::FSubTrack::FTickSource& Source = Tick.Source; const FLinearColor ColorFill = GetFramColorByStatus(Source.Status, Source.bDesaturate); const FLinearColor ColorBorder = SelectBorderColor(Source.bPulse, Source.bSelected, Source.bSearchHighlighted, ColorFill); const float X = Tick.X; const float W = Tick.W; if ( W > 2.0f) { DrawContext.DrawBox(X + 1.0f, Y + 1.0f, W - 2.0f, H - 2.0f, WhiteBrush, ColorFill); // Draw border. const float B = Source.bSearchHighlighted ? 6.f : ((Source.bPulse || Source.bSelected) ? 4.f : 2.f); const float B2 = B/2.f; DrawContext.DrawBox(X, Y, B2, H, WhiteBrush, ColorBorder); DrawContext.DrawBox(X + W - B2, Y, B2, H, WhiteBrush, ColorBorder); DrawContext.DrawBox(X + B2, Y, W - B, B2, WhiteBrush, ColorBorder); DrawContext.DrawBox(X + B2, Y + H - B2, W - B, B2, WhiteBrush, ColorBorder); } else { DrawContext.DrawBox(X, Y, W, H, WhiteBrush, ColorBorder); } if (W >= MinWidthForEmbeddedText) { const FString Text = View.ContentType == ESimFrameContentType::FrameNumber ? FString::Printf(TEXT("%d"), Source.Tick.OutputFrame) : FString::Printf(TEXT("%d"), Source.Tick.NumBufferedInputCmds); DrawContext.DrawText(X+2, Y, Text, Font, FLinearColor::Black); } };
173 Объявляет — auto DrawNetRecv = [&](const FSimulationTrack::FSubTrack::FDrawNetRecv& NetRecv, const float Y, const float H) { const FSimulationTrack::FSubTrack::FNetRecvSource& Source = NetRecv.Source; const FLinearColor NetRecvColor = GetRecvColorByStatus(Source.NetRecv.Status); const FLinearColor NetRecvBorder(NetRecvColor.R * 0.75f, NetRecvColor.G * 0.75f, NetRecvColor.B * 0.75f, 1.f); const float X = NetRecv.X-1.f; const float W = NetRecv.W(); const float NRY = Y-4.f; const float NRH = H+8.f; const bool DrawBorder = Source.bPulse || Source.bSelected || Source.bSearchHighlighted; if (DrawBorder) { FLinearColor BorderColor = SelectBorderColor(Source.bPulse, Source.bSelected, Source.bSearchHighlighted, NetRecvColor); DrawContext.DrawBox(X-1, NRY-1, W+2, NRH+2, WhiteBrush, BorderColor); } DrawContext.DrawBox(X, NRY, W, NRH, WhiteBrush, NetRecvColor); };
195 Перебор — for (const FSimulationActorGroup& ActorGroup : View.ActorGroups)
197   Если (ActorGroup.Y > MinY)
199     Вызывает DrawContext.DrawText(0, ActorGroup.Y, ActorGroup.DisplayString, Font, TextColor)
200     Операция — DrawContext.LayerId++
203   Перебор — for (const FSimulationTrack& Track : ActorGroup.SimulationTracks)
205     Если (Track.Y > MinY)
207       Вызывает DrawContext.DrawText(0, Track.Y, Track.DisplayString, Font, TextColor)
208       Операция — DrawContext.LayerId++
212     Если (Track.SubTracks.Num() > 0 && Track.SubTracks[0].Y > MinY)
214       Объявляет — const float Y = Track.SubTracks[0].Y;
215       Объявляет — const float H = Track.SubTracks[0].H;
216       Перебор — for (const FSimulationTrack::FSubTrack::FDrawNetRecv& NetRecv : Track.OrphanedDrawNetRecvList)
218         Вызывает DrawNetRecv(NetRecv, Y, H)
222     Перебор — for (const FSimulationTrack::FSubTrack& SubTrack : Track.SubTracks)
224       Объявляет — const float Y = SubTrack.Y;
225       Объявляет — const float H = SubTrack.H;
227       Перебор — for (const FSimulationTrack::FSubTrack::FDrawTick& Tick : SubTrack.DrawTickList)
229         Вызывает DrawTick(Tick, Y, H)
232       Перебор — for (const FSimulationTrack::FSubTrack::FDrawNetRecv& NetRecv : SubTrack.DrawNetRecvList)
234         Вызывает DrawNetRecv(NetRecv, Y, H)
```

<a id="sym-700819"></a>

## FSimFrameViewDrawHelper::DrawCached::__anonaf1ac1d70202

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 126 · function

```
FSimFrameViewDrawHelper::DrawCached::__anonaf1ac1d70202(const bool bPulse, const bool bSelected, const bool bSearchHighlighted, const FLinearColor& ColorFill)
```

Лямбда AST · строки 126–137

```
125 Захват лямбды — [&]
127 Если (bSelected)
129   Возвращает bPulse ? SelectedPulseColor : SelectedColor
131 Если (bSearchHighlighted)
133   Возвращает bPulse ? SearchHighlightPulseColor : SearchHighlightColor
136 Возвращает bPulse ? PulseColor: FLinearColor(ColorFill.R * 0.25f, ColorFill.G * 0.25f, ColorFill.B * 0.25f, ColorFill.A)
```

<a id="sym-700820"></a>

## FSimFrameViewDrawHelper::DrawCached::__anonaf1ac1d70302

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 140 · function

```
FSimFrameViewDrawHelper::DrawCached::__anonaf1ac1d70302(const FSimulationTrack::FSubTrack::FDrawTick& Tick, const float Y, const float H)
```

Лямбда AST · строки 140–171

```
139 Захват лямбды — [&]
141 Объявляет — const FSimulationTrack::FSubTrack::FTickSource& Source = Tick.Source;
143 Объявляет — const FLinearColor ColorFill = GetFramColorByStatus(Source.Status, Source.bDesaturate);
144 Объявляет — const FLinearColor ColorBorder = SelectBorderColor(Source.bPulse, Source.bSelected, Source.bSearchHighlighted, ColorFill);
145 Объявляет — const float X = Tick.X;
146 Объявляет — const float W = Tick.W;
148 Если ( W > 2.0f)
150   Вызывает DrawContext.DrawBox(X + 1.0f, Y + 1.0f, W - 2.0f, H - 2.0f, WhiteBrush, ColorFill)
153   Объявляет — const float B = Source.bSearchHighlighted ? 6.f : ((Source.bPulse || Source.bSelected) ? 4.f : 2.f);
154   Объявляет — const float B2 = B/2.f;
156   Вызывает DrawContext.DrawBox(X, Y, B2, H, WhiteBrush, ColorBorder)
157   Вызывает DrawContext.DrawBox(X + W - B2, Y, B2, H, WhiteBrush, ColorBorder)
158   Вызывает DrawContext.DrawBox(X + B2, Y, W - B, B2, WhiteBrush, ColorBorder)
159   Вызывает DrawContext.DrawBox(X + B2, Y + H - B2, W - B, B2, WhiteBrush, ColorBorder)
161 Иначе
163   Вызывает DrawContext.DrawBox(X, Y, W, H, WhiteBrush, ColorBorder)
166 Если (W >= MinWidthForEmbeddedText)
168   Объявляет — const FString Text = View.ContentType == ESimFrameContentType::FrameNumber ? FString::Printf(TEXT("%d"), Source.Tick.OutputFrame) : FString::Printf(TEXT("%d"), Source.Tick.NumBufferedInputCmds);
169   Вызывает DrawContext.DrawText(X+2, Y, Text, Font, FLinearColor::Black)
```

<a id="sym-700821"></a>

## FSimFrameViewDrawHelper::DrawCached::__anonaf1ac1d70402

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 174 · function

```
FSimFrameViewDrawHelper::DrawCached::__anonaf1ac1d70402(const FSimulationTrack::FSubTrack::FDrawNetRecv& NetRecv, const float Y, const float H)
```

Лямбда AST · строки 174–193

```
173 Захват лямбды — [&]
175 Объявляет — const FSimulationTrack::FSubTrack::FNetRecvSource& Source = NetRecv.Source;
177 Объявляет — const FLinearColor NetRecvColor = GetRecvColorByStatus(Source.NetRecv.Status);
178 Объявляет — const FLinearColor NetRecvBorder(NetRecvColor.R * 0.75f, NetRecvColor.G * 0.75f, NetRecvColor.B * 0.75f, 1.f);
180 Объявляет — const float X = NetRecv.X-1.f;
181 Объявляет — const float W = NetRecv.W();
182 Объявляет — const float NRY = Y-4.f;
183 Объявляет — const float NRH = H+8.f;
185 Объявляет — const bool DrawBorder = Source.bPulse || Source.bSelected || Source.bSearchHighlighted;
186 Если (DrawBorder)
188   Объявляет — FLinearColor BorderColor = SelectBorderColor(Source.bPulse, Source.bSelected, Source.bSearchHighlighted, NetRecvColor);
189   Вызывает DrawContext.DrawBox(X-1, NRY-1, W+2, NRH+2, WhiteBrush, BorderColor)
192 Вызывает DrawContext.DrawBox(X, NRY, W, NRH, WhiteBrush, NetRecvColor)
```

<a id="sym-700822"></a>

## SNPSimFrameView::SNPSimFrameView

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 243 · function

```
SNPSimFrameView::SNPSimFrameView()
```

AST · строки 243–246

```
244 Пустое тело функции.
```

<a id="sym-700823"></a>

## SNPSimFrameView::~SNPSimFrameView

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 248 · function

```
SNPSimFrameView::~SNPSimFrameView()
```

AST · строки 248–251

```
249 Пустое тело функции.
```

<a id="sym-700824"></a>

## SNPSimFrameView::Construct

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 253 · function

```
void SNPSimFrameView::Construct(const FArguments & InArgs,TSharedPtr<SNPWindow> InNetworkPredictionWindow)
```

AST · строки 253–303

```
255 Записывает в NetworkPredictionWindow значение InNetworkPredictionWindow
256 Записывает в InsightsModule значение &FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights")
258 Операция — ChildSlot [ SNew(SOverlay) .Visibility(EVisibility::SelfHitTestInvisible) + SOverlay::Slot() .VAlign(VAlign_Top) .Padding(FMargin(0, 0, 0, 0)) [ SAssignNew(HorizontalScrollBar, SScrollBar) .Orientation(Orient_Horizontal) .AlwaysShowScrollbar(false) .Visibility(EVisibility::Visible) .Thickness(FVector2D(5.0f, 5.0f)) .RenderOpacity(0.75) .OnUserScrolled(this, &SNPSimFrameView::HorizontalScrollBar_OnUserScrolled) ] + SOverlay::Slot() .HAlign(HAlign_Right) .Padding(FMargin(0, 0, 0, 0)) [ SAssignNew(VerticalScrollBar, SScrollBar) .Orientation(Orient_Vertical) .AlwaysShowScrollbar(false) .Visibility(EVisibility::Visible) .Thickness(FVector2D(5.0f, 5.0f)) .RenderOpacity(0.75) .OnUserScrolled(this, &SNPSimFrameView::VerticalScrollBar_OnUserScrolled) ] ]
290 Вызывает UpdateHorizontalScrollBar()
291 Вызывает UpdateVerticalScrollBar()
293 Вызывает Reset()
295 Вызывает NetworkPredictionWindow->OnFilteredDataCollectionChange.AddLambda([this](const FFilteredDataCollection& FilteredData) { bIsStateDirty = true; if (bAutoScroll) { bAutoScrollDirty = true; } })
```

<a id="sym-700825"></a>

## SNPSimFrameView::Construct::__anonaf1ac1d70502

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 296 · function

```
SNPSimFrameView::Construct::__anonaf1ac1d70502(const FFilteredDataCollection& FilteredData)
```

Лямбда AST · строки 296–302

```
295 Захват лямбды — [this]
297 Записывает в bIsStateDirty значение true
298 Если (bAutoScroll)
300   Записывает в bAutoScrollDirty значение true
```

<a id="sym-700826"></a>

## SNPSimFrameView::Tick

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 307 · function

```
void SNPSimFrameView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 307–390

```
309 Обновляет PulseAccumulator операцией += с InDeltaTime
310 Объявляет — const float SinIn = PulseAccumulator * (2.f * PI);
311 Записывает в PulsePCT значение (FMath::Sin(SinIn) + 1.f) / 2.f
312 Если (PulseAccumulator > 100000.f)
314   Записывает в PulseAccumulator значение 0.f
317 Если (ThisGeometry != AllottedGeometry || bIsViewportDirty)
319   Записывает в bIsViewportDirty значение false
320   Объявляет — const float ViewWidth = AllottedGeometry.GetLocalSize().X;
321   Объявляет — const float ViewHeight = AllottedGeometry.GetLocalSize().Y;
322   Вызывает Viewport.SetSize(ViewWidth, ViewHeight)
323   Записывает в bIsDrawDirty значение true
326 Записывает в ThisGeometry значение AllottedGeometry
328 Объявляет — FNPAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
330 Если (!bIsScrolling)
333   Если (ViewportX.UpdatePosWithinLimits())
335     Записывает в bIsDrawDirty значение true
345 Объявляет — FNPAxisViewportDouble& ViewportY = Viewport.GetVerticalAxisViewport();
347 Объявляет — float MinPos = 0.f;
348 Объявляет — float MaxPos = FMath::Max<float>(0.f, Viewport.GetVerticalAxisViewport().GetMaxPos() - ViewportY.GetSize());
350 Если (Viewport.GetVerticalAxisViewport().EnforceScrollLimits(MinPos, MaxPos, 0.f))
352   Записывает в bIsDrawDirty значение true
378 Если (bIsStateDirty)
380   Записывает в bIsStateDirty значение false
381   Вызывает UpdateState()
382   Записывает в bIsDrawDirty значение true
385 Если (bIsDrawDirty || bAutoScrollDirty)
387   Вызывает UpdateDraw()
388   Записывает в bIsDrawDirty значение false
```

<a id="sym-700827"></a>

## SNPSimFrameView::UpdateState

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 392 · function

```
void SNPSimFrameView::UpdateState()
```

AST · строки 392–422

```
394 Вызывает check(InsightsModule)
399 Объявляет — FNPAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
400 Вызывает ViewportX.SetMinMaxInterval(0, 0)
402 Объявляет — const FNPAxisViewportDouble& ViewportY = Viewport.GetVerticalAxisViewport();
408 Вызывает SimulationFrameView.Reset()
410 Объявляет — TArray<FSimulationActorGroup>& ActorGroups = SimulationFrameView.ActorGroups;
412 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = InsightsModule->GetAnalysisSession();
413 Если (Session.IsValid() && NetworkPredictionWindow.IsValid())
415   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
416   Объявляет — const INetworkPredictionProvider* NetworkPredictionProvider = ReadNetworkPredictionProvider(*Session.Get());
417   Если (NetworkPredictionProvider)
419     Вызывает BuildSimulationView_ActorGroups(NetworkPredictionWindow->GetFilteredDataCollection())
```

<a id="sym-700828"></a>

## SNPSimFrameView::BuildSimulationView_ActorGroups

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 427 · function

```
void SNPSimFrameView::BuildSimulationView_ActorGroups(const FFilteredDataCollection & FilteredDataCollection)
```

AST · строки 427–652

```
429 Вызывает SimulationFrameView.Reset()
431 Объявляет — TArray<FSimulationActorGroup>& ActorGroups = SimulationFrameView.ActorGroups;
432 Записывает в SimulationFrameView.HeadEngineFrame значение FilteredDataCollection.LastEngineFrame
437 Перебор — for (const auto& SimView : FilteredDataCollection.Simulations)
439   Объявляет — const auto& SparseData = SimView->SparseData;
440   Если (ActorGroups.FindByPredicate([&](const FSimulationActorGroup& Existing) { return Existing.ID == SimView->ConstData.ID; }) == nullptr)
443     Объявляет — const bool bHasAutoProxy = FilteredDataCollection.Simulations.FindByPredicate([&](TSharedRef<FSimulationData::FRestrictedView>& SearchSimView) -> bool { return (SearchSimView->ConstData.ID == SimView->ConstData.ID) && (SearchSimView->SparseData->NetRole == ENP_NetRole::AutonomousProxy); }) != nullptr;
448     Вызывает ActorGroups.Emplace( FSimulationActorGroup{ SimView->ConstData.ID, SimView->ConstData.DebugName, SimView->ConstData.GroupName, bHasAutoProxy } )
453 Вызывает ActorGroups.Sort([this](const FSimulationActorGroup& A, const FSimulationActorGroup& B) { // Explicit sorting first int32 UserIndexA = UserSortedNetActors.IndexOfByKey(A.ID); int32 UserIndexB = UserSortedNetActors.IndexOfByKey(B.ID); if (UserIndexA != UserIndexB) { return UserIndexA > UserIndexB; } // Score them int32 ScoreA = A.bHasAutoProxy ? 100 : 0; int32 ScoreB = B.bHasAutoProxy ? 100 : 0; ScoreA += A.ID.SimID < B.ID.SimID ? 1 : -1; return ScoreA > ScoreB; })
476 Объявляет — TArray<ENP_NetRole> TrackRoleOrder = {ENP_NetRole::Authority, ENP_NetRole::AutonomousProxy, ENP_NetRole::SimulatedProxy};
478 Перебор — for (FSimulationActorGroup& Group : ActorGroups)
480   Перебор — for (ENP_NetRole Role : TrackRoleOrder)
482     Цикл — for (int32 idx=0; idx < FilteredDataCollection.Simulations.Num(); ++idx)
484       Объявляет — const auto& SimView = FilteredDataCollection.Simulations[idx];
485       Объявляет — const auto& SparseData = SimView->SparseData;
488       Если (SimView->ConstData.ID == Group.ID && SparseData->NetRole == Role)
490         Вызывает Group.SimulationTracks.Emplace( FSimulationTrack{SimView})
491         Записывает в Group.MaxAllowedSimTime значение FMath::Max(Group.MaxAllowedSimTime, SimView->GetMaxSimTime())
492         Записывает в Group.MaxEngineFrame значение FMath::Max(Group.MaxEngineFrame, SimView->GetMaxEngineFrame())
494         Записывает в SimulationFrameView.HeadEngineFrame значение FMath::Max(SimulationFrameView.HeadEngineFrame, Group.MaxEngineFrame)
514 Объявляет — auto IsGroupAPIndependentTick = [](FSimulationActorGroup& Group) { return Group.SimulationTracks.Num() == 0 ? false : Group.SimulationTracks[0].View->SparseData->TickingPolicy == ENP_TickingPolicy::Independent && Group.bHasAutoProxy; };
520 Записывает в SimulationFrameView.PresentableTimeMS значение 0
522 Перебор — for (FSimulationActorGroup& Group : ActorGroups)
524   Записывает в Group.OffsetSimTimeMS значение 0
526   Если (IsGroupAPIndependentTick(Group))
530     Объявляет — const FSimulationTrack* AuthorityTrack = nullptr;
531     Объявляет — uint64 AuthTrackMin = 0;
532     Объявляет — uint64 AuthTrackMax = 0;
534     Перебор — for (const FSimulationTrack& Track : Group.SimulationTracks)
536       Если (Track.View->SparseData->NetRole == ENP_NetRole::Authority)
538         Записывает в AuthorityTrack значение &Track
539         Записывает в AuthTrackMin значение Track.View->Ticks.GetFirst().EngineFrame
540         Записывает в AuthTrackMax значение Track.View->Ticks.GetLast().EngineFrame
541         Выходит из ближайшего цикла или switch — break;
545     Если (!AuthorityTrack)
547       Переходит к следующей итерации — continue;
551     Объявляет — auto AttemptOffsetGroupByTrack = [&Group, AuthorityTrack, AuthTrackMin, AuthTrackMax](const FSimulationTrack& Track) { if (Track.View->SparseData->NetRole == ENP_NetRole::Authority) { const uint64 ThisTrackMin = Track.View->Ticks.GetFirst().EngineFrame; const uint64 ThisTrackMax = Track.View->Ticks.GetLast().EngineFrame; // Do they overlap at all? if (ThisTrackMax < AuthTrackMin || ThisTrackMin > AuthTrackMax) { return false; } auto FindIdx = [](const TRestrictedPageArrayView<FSimulationData::FTick>& TickStateView, uint64 EngineFrame) { const FSimulationData::FTick* Found = nullptr; for (auto It = TickStateView.GetIteratorFromEnd(); It; --It) { if (It->EngineFrame <= EngineFrame) { Found = &*It; break; } } return Found; }; // Find common EngineFrame data const uint64 Max = FMath::Min(AuthTrackMax, ThisTrackMax); const FSimulationData::FTick* BaseState = FindIdx(Track.View->Ticks, Max); const FSimulationData::FTick* CurrentState = FindIdx(AuthorityTrack->View->Ticks, Max); // Calculate Delta const FSimTime BaseSimMS = BaseState->EndMS; const FSimTime CurrentSimMS = CurrentState->EndMS; const FSimTime Delta = BaseSimMS - CurrentSimMS; // Set the offset Group.OffsetSimTimeMS = Delta; return true; } return false; };
600     Объявляет — bool bResolvedOffset = false;
601     Перебор — for (FSimulationActorGroup& FixedTickGroup : ActorGroups)
603       Если (IsGroupAPIndependentTick(FixedTickGroup) == false)
606         Перебор — for (const FSimulationTrack& Track : FixedTickGroup.SimulationTracks)
608           Если (AttemptOffsetGroupByTrack(Track))
610             Записывает в bResolvedOffset значение true
611             Выходит из ближайшего цикла или switch — break;
615         Если (bResolvedOffset)
617           Выходит из ближайшего цикла или switch — break;
622     Если (!bResolvedOffset)
624       Если (ActorGroups.Num() > 0 && &ActorGroups[0] != &Group)
626         Перебор — for (const FSimulationTrack& Track : ActorGroups[0].SimulationTracks)
628           Если (AttemptOffsetGroupByTrack(Track))
630             Записывает в bResolvedOffset значение true
631             Выходит из ближайшего цикла или switch — break;
638   Перебор — for (const FSimulationTrack& Track : Group.SimulationTracks)
640     Записывает в SimulationFrameView.PresentableTimeMS значение FMath::Max(SimulationFrameView.PresentableTimeMS, Track.View->GetMaxSimTime())
645 Перебор — for (FSimulationActorGroup& Group : ActorGroups)
647   Записывает в ViewportMaxSimTimeMS значение FMath::Max(ViewportMaxSimTimeMS, Group.MaxAllowedSimTime + Group.OffsetSimTimeMS)
651 Вызывает BuildSimulationView_Tracks()
```

<a id="sym-700829"></a>

## SNPSimFrameView::BuildSimulationView_ActorGroups::__anonaf1ac1d70602

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 440 · function

```
SNPSimFrameView::BuildSimulationView_ActorGroups::__anonaf1ac1d70602(const FSimulationActorGroup& Existing)
```

Лямбда AST · строки 440–440

```
440 Захват лямбды — [&]
440 Возвращает Existing.ID == SimView->ConstData.ID
```

<a id="sym-700830"></a>

## SNPSimFrameView::BuildSimulationView_ActorGroups::__anonaf1ac1d70702

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 444 · function

```
bool SNPSimFrameView::BuildSimulationView_ActorGroups::__anonaf1ac1d70702(TSharedRef<FSimulationData::FRestrictedView>& SearchSimView)
```

Лямбда AST · строки 444–446

```
443 Захват лямбды — [&]
445 Возвращает (SearchSimView->ConstData.ID == SimView->ConstData.ID) && (SearchSimView->SparseData->NetRole == ENP_NetRole::AutonomousProxy)
```

<a id="sym-700831"></a>

## SNPSimFrameView::BuildSimulationView_ActorGroups::__anonaf1ac1d70802

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 454 · function

```
SNPSimFrameView::BuildSimulationView_ActorGroups::__anonaf1ac1d70802(const FSimulationActorGroup& A, const FSimulationActorGroup& B)
```

Лямбда AST · строки 454–469

```
453 Захват лямбды — [this]
456 Объявляет — int32 UserIndexA = UserSortedNetActors.IndexOfByKey(A.ID);
457 Объявляет — int32 UserIndexB = UserSortedNetActors.IndexOfByKey(B.ID);
458 Если (UserIndexA != UserIndexB)
460   Возвращает UserIndexA > UserIndexB
464 Объявляет — int32 ScoreA = A.bHasAutoProxy ? 100 : 0;
465 Объявляет — int32 ScoreB = B.bHasAutoProxy ? 100 : 0;
467 Обновляет ScoreA операцией += с A.ID.SimID < B.ID.SimID ? 1 : -1
468 Возвращает ScoreA > ScoreB
```

<a id="sym-700832"></a>

## SNPSimFrameView::BuildSimulationView_ActorGroups::__anonaf1ac1d70902

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 515 · function

```
SNPSimFrameView::BuildSimulationView_ActorGroups::__anonaf1ac1d70902(FSimulationActorGroup& Group)
```

Лямбда AST · строки 515–518

```
514 Захват лямбды — []
516 Возвращает Group.SimulationTracks.Num() == 0 ? false : Group.SimulationTracks[0].View->SparseData->TickingPolicy == ENP_TickingPolicy::Independent && Group.bHasAutoProxy
```

<a id="sym-700833"></a>

## SNPSimFrameView::BuildSimulationView_ActorGroups::__anonaf1ac1d70a02

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 552 · function

```
SNPSimFrameView::BuildSimulationView_ActorGroups::__anonaf1ac1d70a02(const FSimulationTrack& Track)
```

Лямбда AST · строки 552–595

```
551 Захват лямбды — [&Group, AuthorityTrack, AuthTrackMin, AuthTrackMax]
553 Если (Track.View->SparseData->NetRole == ENP_NetRole::Authority)
555   Объявляет — const uint64 ThisTrackMin = Track.View->Ticks.GetFirst().EngineFrame;
556   Объявляет — const uint64 ThisTrackMax = Track.View->Ticks.GetLast().EngineFrame;
559   Если (ThisTrackMax < AuthTrackMin || ThisTrackMin > AuthTrackMax)
561     Возвращает false
564   Объявляет — auto FindIdx = [](const TRestrictedPageArrayView<FSimulationData::FTick>& TickStateView, uint64 EngineFrame) { const FSimulationData::FTick* Found = nullptr; for (auto It = TickStateView.GetIteratorFromEnd(); It; --It) { if (It->EngineFrame <= EngineFrame) { Found = &*It; break; } } return Found; };
580   Объявляет — const uint64 Max = FMath::Min(AuthTrackMax, ThisTrackMax);
581   Объявляет — const FSimulationData::FTick* BaseState = FindIdx(Track.View->Ticks, Max);
582   Объявляет — const FSimulationData::FTick* CurrentState = FindIdx(AuthorityTrack->View->Ticks, Max);
585   Объявляет — const FSimTime BaseSimMS = BaseState->EndMS;
586   Объявляет — const FSimTime CurrentSimMS = CurrentState->EndMS;
587   Объявляет — const FSimTime Delta = BaseSimMS - CurrentSimMS;
590   Записывает в Group.OffsetSimTimeMS значение Delta
592   Возвращает true
594 Возвращает false
```

<a id="sym-700834"></a>

## SNPSimFrameView::BuildSimulationView_ActorGroups::__anonaf1ac1d70a02::__anonaf1ac1d70b02

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 565 · function

```
SNPSimFrameView::BuildSimulationView_ActorGroups::__anonaf1ac1d70a02::__anonaf1ac1d70b02(const TRestrictedPageArrayView<FSimulationData::FTick>& TickStateView, uint64 EngineFrame)
```

Лямбда AST · строки 565–577

```
564 Захват лямбды — []
566 Объявляет — const FSimulationData::FTick* Found = nullptr;
567 Цикл — for (auto It = TickStateView.GetIteratorFromEnd(); It; --It)
569   Если (It->EngineFrame <= EngineFrame)
571     Записывает в Found значение &*It
572     Выходит из ближайшего цикла или switch — break;
576 Возвращает Found
```

<a id="sym-700835"></a>

## SNPSimFrameView::BuildSimulationView_Tracks

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 658 · function

```
void SNPSimFrameView::BuildSimulationView_Tracks()
```

AST · строки 658–863

```
660 Объявляет — TArray<FSimulationActorGroup>& ActorGroups = SimulationFrameView.ActorGroups;
661 Объявляет — const FSimulationData::FTick* SelectedTick = NetworkPredictionWindow->GetSelectedContent().SimTick;
662 Объявляет — const FSimulationData::FNetSerializeRecv* SelectedNetRecv = NetworkPredictionWindow->GetSelectedContent().NetRecv;
664 Перебор — for (FSimulationActorGroup& Group : ActorGroups)
666   Объявляет — auto ProcessNetRecv = [&](const FSimulationData::FNetSerializeRecv& NetRecv, TArray<FSimulationTrack::FSubTrack::FNetRecvSource>& NetRecvSourceList, const FSimulationData::FRestrictedView& SimView) { if (NetRecv.EngineFrame > SimulationFrameView.HeadEngineFrame) { return; } const int32 NetMS = NetRecv.SimTimeMS + Group.OffsetSimTimeMS; const bool bPulseNetRecv = NetRecv.EngineFrame == SimulationFrameView.HeadEngineFrame; const bool bSelected = SelectedNetRecv == &NetRecv; const bool bSearchHighlighted = PerformSearch(NetRecv, SimView); NetRecvSourceList.Emplace(FSimulationTrack::FSubTrack::FNetRecvSource{NetRecv, NetMS, bPulseNetRecv, bSelected, bSearchHighlighted}); };
682   Записывает в Group.DisplayString значение FString::Printf(TEXT("%s [SimID: %d] %s"), *Group.DebugName, Group.ID.SimID, *LexToString(Group.MaxAllowedSimTime))
684   Перебор — for (FSimulationTrack& Track : Group.SimulationTracks)
686     Объявляет — const FSimulationData::FRestrictedView& SimView = Track.View.Get();
687     Объявляет — const FSimulationData::FSparse& SparseData = SimView.SparseData.Get();
689     Записывает в Track.DisplayString значение FString::Printf(TEXT("   %s"), LexToString(SparseData.NetRole))
690     Вызывает Track.SubTracks.Reset()
692     Объявляет — FSimulationTrack::FSubTrack* SubTrack = &Track.SubTracks.Emplace_GetRef();
693     Объявляет — uint64 PrevEngineFrame = 0;
694     Объявляет — bool bPrevDesat = false;
696     Цикл — for (auto It = SimView.Ticks.GetIterator(); It; ++It)
698       Объявляет — const FSimulationData::FTick& Tick = *It;
700       Объявляет — const FSimTime StartMS = Tick.StartMS + Group.OffsetSimTimeMS;
701       Объявляет — const FSimTime EndMS = Tick.EndMS + Group.OffsetSimTimeMS;
707       Объявляет — const bool bFitsPrevSubTrack = SubTrack ? (SubTrack->PrevMS <= StartMS) : false;
710       Если (!bFitsPrevSubTrack || !bLinearSimFrameView)
712         Если (bCompactSimFrameView)
715           Записывает в SubTrack значение Track.SubTracks.FindByPredicate([&StartMS](const FSimulationTrack::FSubTrack& ST) { return ST.PrevMS <= StartMS; })
720         Иначе
723           Объявляет — auto CurrentSubTrack = SubTrack;
724           Записывает в SubTrack значение nullptr
726           Объявляет — bool bPassedCurrent = false;
727           Цикл — for (int32 idx=0; idx < Track.SubTracks.Num(); ++idx)
729             Если (&Track.SubTracks[idx] == CurrentSubTrack)
731               Записывает в bPassedCurrent значение true
734             Если (idx > 0 && !bPassedCurrent)
736               Переходит к следующей итерации — continue;
739             Если (Track.SubTracks[idx].PrevMS <= StartMS)
741               Записывает в SubTrack значение &Track.SubTracks[idx]
742               Выходит из ближайшего цикла или switch — break;
749       Если (SubTrack == nullptr)
751         Записывает в SubTrack значение &Track.SubTracks.Emplace_GetRef()
754       Записывает в SubTrack->PrevMS значение EndMS
761       Если (PrevEngineFrame != Tick.EngineFrame)
763         Записывает в bPrevDesat значение !bPrevDesat
764         Записывает в PrevEngineFrame значение Tick.EngineFrame
768       Объявляет — ESimFrameStatus FrameStatus = ESimFrameStatus::Abandoned;
769       Объявляет — uint64 PulseFrameNum = 0;
771       Если (SparseData.NetRole != ENP_NetRole::Authority)
773         Если (Tick.TrashedEngineFrame > 0 && Tick.TrashedEngineFrame <= SimulationFrameView.HeadEngineFrame)
775           Записывает в FrameStatus значение ESimFrameStatus::Trashed
776           Записывает в PulseFrameNum значение Tick.TrashedEngineFrame
778         Иначе
778           Если (Tick.ConfirmedEngineFrame > 0 && Tick.ConfirmedEngineFrame <= SimulationFrameView.HeadEngineFrame)
780             Записывает в FrameStatus значение ESimFrameStatus::Confirmed
781             Записывает в PulseFrameNum значение Tick.ConfirmedEngineFrame
783           Иначе
785             Записывает в FrameStatus значение Tick.bRepredict ? ESimFrameStatus::Repredicted : ESimFrameStatus::Predicted
786             Записывает в PulseFrameNum значение Tick.EngineFrame
789       Иначе
791         Если (Tick.bInputFault)
793           Записывает в FrameStatus значение ESimFrameStatus::Trashed
794           Записывает в PulseFrameNum значение Tick.EngineFrame
796         Иначе
798           Записывает в FrameStatus значение ESimFrameStatus::Confirmed
799           Записывает в PulseFrameNum значение Tick.EngineFrame
803       Объявляет — const bool bPulseFrame = (PulseFrameNum == SimulationFrameView.HeadEngineFrame);
804       Объявляет — const bool bSelected = (&Tick == SelectedTick);
805       Объявляет — const bool bIsSearchHighlighted = PerformSearch(Tick, SimView);
807       Вызывает SubTrack->TickSourceList.Emplace(FSimulationTrack::FSubTrack::FTickSource{Tick, StartMS, EndMS, bPrevDesat, bPulseFrame, bSelected, bIsSearchHighlighted, FrameStatus})
810       Если (Tick.StartNetRecv)
812         Вызывает ensure(Tick.StartNetRecv->NextTick == &Tick)
813         Вызывает ensure(Tick.StartMS == Tick.StartNetRecv->SimTimeMS)
814         Вызывает ProcessNetRecv(*Tick.StartNetRecv, SubTrack->NetRecvSourceList, SimView)
819     Цикл — for (auto It = SimView.NetRecv.GetIterator(); It; ++It)
821       Объявляет — const FSimulationData::FNetSerializeRecv& NetRecv = *It;
822       Если (NetRecv.NextTick == nullptr)
824         Вызывает ProcessNetRecv(NetRecv, Track.OrphanedNetRecvSourceList, SimView)
832 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
833 Объявляет — const FSlateFontInfo& Font = FCoreStyle::GetDefaultFontStyle("Regular", 8);
834 Объявляет — const float MaxFontCharHeight = FontMeasureService->Measure(TEXT("!"), Font).Y;
836 Объявляет — const float Y_Pad = 20.f;
837 Записывает в ViewportYMaxValue значение 0.f
838 Объявляет — float Y = ViewportYContentStartValue;
839 Перебор — for (FSimulationActorGroup& Group : ActorGroups)
841   Объявляет — const float Y_Start = Y;
842   Обновляет Y операцией += с Y_Pad
843   Записывает в Group.ValueY значение Y
844   Обновляет Y операцией += с MaxFontCharHeight
846   Перебор — for (FSimulationTrack& Track : Group.SimulationTracks)
848     Обновляет Y операцией += с Y_Pad/2.f
849     Записывает в Track.ValueY значение Y
851     Перебор — for (FSimulationTrack::FSubTrack& SubTrack : Track.SubTracks)
853       Записывает в SubTrack.ValueY значение Y
854       Записывает в SubTrack.H значение MaxFontCharHeight
855       Обновляет Y операцией += с MaxFontCharHeight + Y_Pad
859   Записывает в Group.H значение Y - Y_Start
862 Записывает в ViewportYMaxValue значение Y
```

<a id="sym-700836"></a>

## SNPSimFrameView::BuildSimulationView_Tracks::__anonaf1ac1d70c02

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 667 · function

```
SNPSimFrameView::BuildSimulationView_Tracks::__anonaf1ac1d70c02(const FSimulationData::FNetSerializeRecv& NetRecv, TArray<FSimulationTrack::FSubTrack::FNetRecvSource>& NetRecvSourceList, const FSimulationData::FRestrictedView& SimView)
```

Лямбда AST · строки 667–680

```
666 Захват лямбды — [&]
668 Если (NetRecv.EngineFrame > SimulationFrameView.HeadEngineFrame)
670   Завершает вызов без значения
673 Объявляет — const int32 NetMS = NetRecv.SimTimeMS + Group.OffsetSimTimeMS;
675 Объявляет — const bool bPulseNetRecv = NetRecv.EngineFrame == SimulationFrameView.HeadEngineFrame;
676 Объявляет — const bool bSelected = SelectedNetRecv == &NetRecv;
677 Объявляет — const bool bSearchHighlighted = PerformSearch(NetRecv, SimView);
679 Вызывает NetRecvSourceList.Emplace(FSimulationTrack::FSubTrack::FNetRecvSource{NetRecv, NetMS, bPulseNetRecv, bSelected, bSearchHighlighted})
```

<a id="sym-700837"></a>

## SNPSimFrameView::BuildSimulationView_Tracks::__anonaf1ac1d70d02

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 716 · function

```
SNPSimFrameView::BuildSimulationView_Tracks::__anonaf1ac1d70d02(const FSimulationTrack::FSubTrack& ST)
```

Лямбда AST · строки 716–718

```
715 Захват лямбды — [&StartMS]
717 Возвращает ST.PrevMS <= StartMS
```

<a id="sym-700838"></a>

## SNPSimFrameView::UpdateDraw

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 869 · function

```
void SNPSimFrameView::UpdateDraw()
```

AST · строки 869–987

```
875 Объявляет — FNPAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
876 Объявляет — FNPAxisViewportDouble& ViewportY = Viewport.GetVerticalAxisViewport();
879 Вызывает ViewportX.SetMinMaxInterval(ViewportMinSimTimeMS, ViewportMaxSimTimeMS)
880 Вызывает ViewportY.SetMinMaxValueInterval(0.f, ViewportYMaxValue)
882 Если (bAutoScrollDirty)
885   Вызывает ViewportX.CenterOnValue(SimulationFrameView.PresentableTimeMS)
888   Объявляет — float MinPos, MaxPos;
889   Вызывает ViewportX.GetScrollLimits(MinPos, MaxPos)
890   Вызывает ViewportX.EnforceScrollLimits(MinPos, MaxPos, 0)
892   Записывает в bAutoScrollDirty значение false
897 Объявляет — TArray<FSimulationActorGroup>& ActorGroups = SimulationFrameView.ActorGroups;
899 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
900 Объявляет — const FSlateFontInfo& Font = FCoreStyle::GetDefaultFontStyle("Regular", 8);
902 Объявляет — const float SampleW = Viewport.GetSampleWidth();
903 Объявляет — const float ViewHeight = FMath::RoundToFloat(Viewport.GetHeight());
904 Объявляет — const float H = Viewport.GetSubTrackHeight();
906 Объявляет — const float MinWidthForEmbeddedText = FontMeasureService->Measure(TEXT("XXXXX"), Font).X;
907 Объявляет — const float SubTrackOffsetX = FontMeasureService->Measure(TEXT("   Autonomous  "), Font).X;
909 Объявляет — const float X_Pad = MinWidthForEmbeddedText;
913 Объявляет — const int32 MinDrawSimMS = FMath::Max(ViewportMinSimTimeMS, ViewportX.GetValueAtOffset(SubTrackOffsetX));
914 Объявляет — const int32 MaxDrawSimMS = ViewportX.GetValueAtOffset(ViewportX.GetSize());
916 Перебор — for (FSimulationActorGroup& Group : ActorGroups)
918   Записывает в Group.Y значение ViewportY.GetOffsetForValue(Group.ValueY)
920   Перебор — for (FSimulationTrack& Track : Group.SimulationTracks)
922     Объявляет — auto ProcessNetRecvList = [&](TArray<FSimulationTrack::FSubTrack::FNetRecvSource>& NetRecvSourceList, TArray<FSimulationTrack::FSubTrack::FDrawNetRecv>& DrawNetRecvList) { for (const FSimulationTrack::FSubTrack::FNetRecvSource& NetRecv : NetRecvSourceList) { if (NetRecv.OffsetNetMS < MinDrawSimMS) { continue; } if (NetRecv.OffsetNetMS > MaxDrawSimMS) { break; } const float NetX = ViewportX.GetOffsetForValue(NetRecv.OffsetNetMS); DrawNetRecvList.Emplace( FSimulationTrack::FSubTrack::FDrawNetRecv{NetX, NetRecv} ); } };
940     Записывает в Track.Y значение ViewportY.GetOffsetForValue(Track.ValueY)
942     Объявляет — const FSimulationData::FRestrictedView& SimView = Track.View.Get();
943     Объявляет — const FSimulationData::FSparse& SparseData = SimView.SparseData.Get();
945     Перебор — for (FSimulationTrack::FSubTrack& SubTrack : Track.SubTracks)
947       Вызывает SubTrack.DrawTickList.Reset()
948       Вызывает SubTrack.DrawNetRecvList.Reset()
950       Записывает в SubTrack.Y значение ViewportY.GetOffsetForValue(SubTrack.ValueY)
952       Если (SubTrack.Y < ViewportYContentStartValue || SubTrack.Y > ViewportY.GetMaxPos())
954         Переходит к следующей итерации — continue;
957       Перебор — for (const FSimulationTrack::FSubTrack::FTickSource& TickSource : SubTrack.TickSourceList)
959         Если (TickSource.OffsetEndMS < MinDrawSimMS)
961           Переходит к следующей итерации — continue;
963         Если (TickSource.OffsetStartMS > MaxDrawSimMS)
965           Выходит из ближайшего цикла или switch — break;
968         Объявляет — const float StartX = FMath::Max(SubTrackOffsetX, ViewportX.GetOffsetForValue(TickSource.OffsetStartMS));
969         Объявляет — const float EndX = FMath::Max(SubTrackOffsetX, ViewportX.GetOffsetForValue(TickSource.OffsetEndMS));
971         Объявляет — const float W = EndX - StartX;
972         Если (W <= 0.f)
974           Переходит к следующей итерации — continue;
977         Вызывает SubTrack.DrawTickList.Emplace( FSimulationTrack::FSubTrack::FDrawTick{StartX, W, TickSource} )
980       Вызывает ProcessNetRecvList(SubTrack.NetRecvSourceList, SubTrack.DrawNetRecvList)
983     Вызывает Track.OrphanedDrawNetRecvList.Reset()
984     Вызывает ProcessNetRecvList(Track.OrphanedNetRecvSourceList, Track.OrphanedDrawNetRecvList)
```

<a id="sym-700839"></a>

## SNPSimFrameView::UpdateDraw::__anonaf1ac1d70e02

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 923 · function

```
SNPSimFrameView::UpdateDraw::__anonaf1ac1d70e02(TArray<FSimulationTrack::FSubTrack::FNetRecvSource>& NetRecvSourceList, TArray<FSimulationTrack::FSubTrack::FDrawNetRecv>& DrawNetRecvList)
```

Лямбда AST · строки 923–938

```
922 Захват лямбды — [&]
924 Перебор — for (const FSimulationTrack::FSubTrack::FNetRecvSource& NetRecv : NetRecvSourceList)
926   Если (NetRecv.OffsetNetMS < MinDrawSimMS)
928     Переходит к следующей итерации — continue;
930   Если (NetRecv.OffsetNetMS > MaxDrawSimMS)
932     Выходит из ближайшего цикла или switch — break;
935   Объявляет — const float NetX = ViewportX.GetOffsetForValue(NetRecv.OffsetNetMS);
936   Вызывает DrawNetRecvList.Emplace( FSimulationTrack::FSubTrack::FDrawNetRecv{NetX, NetRecv} )
```

<a id="sym-700840"></a>

## SNPSimFrameView::SetAutoScroll

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 989 · function

```
void SNPSimFrameView::SetAutoScroll(bool bIn)
```

AST · строки 989–996

```
991 Записывает в bAutoScroll значение bIn
992 Если (bIn)
994   Записывает в bAutoScrollDirty значение true
```

<a id="sym-700841"></a>

## SNPSimFrameView::SetAutoScrollDirty

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 997 · function

```
void SNPSimFrameView::SetAutoScrollDirty()
```

Выполняет присваивание bAutoScrollDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 997–1000

```
999 Записывает в bAutoScrollDirty значение true
```

<a id="sym-700842"></a>

## FSimFrameTrackDrawContext::FSimFrameTrackDrawContext

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 1008 · function

```
FSimFrameTrackDrawContext::FSimFrameTrackDrawContext(const SNPSimFrameView * InSimFrameView,FDrawContext & InDrawContext,const FSimFrameViewDrawHelper & InHelper)
```

AST · строки 1008–1012

```
1009 Инициализирует — : SimFrameView(InSimFrameView) , DrawContext(InDrawContext) , Helper(InHelper)
1012 Пустое тело функции.
```

<a id="sym-700843"></a>

## FSimFrameTrackDrawContext::GetViewport

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 1014 · function

```
const FSimFrameViewport & FSimFrameTrackDrawContext::GetViewport() const
```

Возвращает результат SimFrameView->GetViewport без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1014–1014

```
1014 Возвращает SimFrameView->GetViewport()
```

<a id="sym-700844"></a>

## FSimFrameTrackDrawContext::GetMousePosition

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 1015 · function

```
const FVector2D & FSimFrameTrackDrawContext::GetMousePosition() const
```

Возвращает результат SimFrameView->GetMousePosition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1015–1015

```
1015 Возвращает SimFrameView->GetMousePosition()
```

<a id="sym-700845"></a>

## FSimFrameTrackDrawContext::GetDrawContext

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 1022 · function

```
FDrawContext & FSimFrameTrackDrawContext::GetDrawContext() const
```

Границы Ctags · строки 1022–1022

```
1022 Возвращает DrawContext
```

<a id="sym-700846"></a>

## FSimFrameTrackDrawContext::GetHelper

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 1024 · function

```
const FSimFrameViewDrawHelper & FSimFrameTrackDrawContext::GetHelper() const
```

Границы Ctags · строки 1024–1024

```
1024 Возвращает Helper
```

<a id="sym-700847"></a>

## SNPSimFrameView::OnPaint

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 1034 · function

```
int32 SNPSimFrameView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 1034–1153

```
1036 Объявляет — const bool bEnabled = ShouldBeEnabled(bParentEnabled);
1037 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
1038 Объявляет — FDrawContext DrawContext(AllottedGeometry, MyCullingRect, InWidgetStyle, DrawEffects, OutDrawElements, LayerId);
1040 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
1041 Объявляет — FSlateFontInfo SummaryFont = FCoreStyle::GetDefaultFontStyle("Regular", 8);
1043 Объявляет — const FSlateBrush* WhiteBrush = FAppStyle::GetBrush(TEXT("WhiteBrush"));
1045 Объявляет — const float ViewWidth = AllottedGeometry.Size.X;
1046 Объявляет — const float ViewHeight = AllottedGeometry.Size.Y;
1050 Объявляет — FSimFrameViewDrawHelper Helper(DrawContext, Viewport);
1051 Вызывает Helper.DrawBackground(SimulationFrameView.PresentableTimeMS)
1053 Вызывает Helper.DrawCached(SimulationFrameView, ViewportYContentStartValue)
1055 Вызывает DrawHorizontalAxisGrid(DrawContext, WhiteBrush, SummaryFont)
1059 Если (TooltipOpacity > 0.f)
1061   Объявляет — FString Text;
1062   Объявляет — int NumLines = 0;
1064   Если (HoverView.Tick)
1066     Обновляет Text операцией += с FString::Format(TEXT("Simulation Tick:\n" "Simulation Frame {0}\n" "Start Simulation MS: {1}\n" "End Simulation MS: {2}\n" "Delta Simulation MS: {3}\n" "Repredict: {4}\n" "Input Fault: {5}\n" "Confirmed Engine Frame: {6}\n" "Trashed Engine Frame: {7}\n" "GFrameNumber: {8}\n\n"), { HoverView.Tick->OutputFrame, HoverView.Tick->StartMS, HoverView.Tick->EndMS, (HoverView.Tick->EndMS - HoverView.Tick->StartMS), HoverView.Tick->bRepredict, HoverView.Tick->bInputFault, HoverView.Tick->ConfirmedEngineFrame, HoverView.Tick->TrashedEngineFrame, HoverView.Tick->EngineFrame })
1088     Обновляет NumLines операцией += с 10
1091   Если (HoverView.NetRecv)
1095     Обновляет Text операцией += с FString::Format(TEXT("Net Receive:\n" "SimFrame: {0}\n" "SimTime MS: {1}\n" "Status: {2}\n" "GFrameNumber: {3}\n"), { HoverView.NetRecv->Frame, HoverView.NetRecv->SimTimeMS, LexToString(HoverView.NetRecv->Status), HoverView.NetRecv->EngineFrame })
1107     Обновляет NumLines операцией += с 6
1112   Объявляет — FVector2D TextSize = FontMeasureService->Measure(Text, SummaryFont);
1114   Объявляет — const float DX = 2.0f;
1115   Объявляет — const float W2 = TextSize.X / 2 + DX;
1117   Объявляет — const FNPAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
1118   Объявляет — float X1 = HoverView.X;
1119   Объявляет — float CX = X1 + FMath::RoundToFloat(Viewport.GetSampleWidth() / 2);
1121   Если (CX + W2 > ViewportX.GetSize())
1123     Записывает в CX значение FMath::RoundToFloat(ViewportX.GetSize() - W2)
1125   Если (CX - W2 < 0)
1127     Записывает в CX значение W2
1130   Объявляет — const float H = 2.0f + 13.0f * NumLines;
1131   Объявляет — const float Y = FMath::Max(HoverView.Y - H, 20.f);
1134   Если (MousePosition.Y > Y && MousePosition.Y < (Y + H))
1136     Обновляет CX операцией -= с (W2)
1137     Если ((CX-W2) < 0.f)
1139       Обновляет CX операцией += с (W2*3.f)
1145   Вызывает DrawContext.DrawBox(CX - W2, Y, 2 * W2, H, WhiteBrush, FLinearColor(0.7f, 0.7f, 0.7f, TooltipOpacity))
1146   Операция — DrawContext.LayerId++
1147   Вызывает DrawContext.DrawText(CX - W2 + DX, Y + 1.0f, Text, SummaryFont, FLinearColor(0.0, 0.0, 0.0, TooltipOpacity))
1148   Операция — DrawContext.LayerId++
1152 Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled && IsEnabled())
```

<a id="sym-700848"></a>

## SNPSimFrameView::DrawHorizontalAxisGrid

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 1155 · function

```
void SNPSimFrameView::DrawHorizontalAxisGrid(FDrawContext & DrawContext,const FSlateBrush * Brush,const FSlateFontInfo & Font) const
```

AST · строки 1155–1226

```
1157 Объявляет — const FNPAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
1159 Объявляет — const float RoundedViewWidth = FMath::RoundToFloat(ViewportX.GetSize());
1161 Объявляет — constexpr float MinDX = 100.0f;
1163 Объявляет — const int32 LeftIndex = ViewportX.GetValueAtOffset(0.0f);
1164 Объявляет — const int32 GridIndex = ViewportX.GetValueAtOffset(MinDX);
1165 Объявляет — const int32 RightIndex = ViewportX.GetValueAtOffset(RoundedViewWidth);
1166 Объявляет — const int32 Delta = GridIndex - LeftIndex;
1168 Если (Delta > 0)
1171   Объявляет — int32 Power10 = 1;
1172   Объявляет — int32 Delta10 = Delta;
1173   Цикл с условием — while (Delta10 > 0)
1175     Обновляет Delta10 операцией /= с 10
1176     Обновляет Power10 операцией *= с 10
1178   Если (Power10 >= 100)
1180     Обновляет Power10 операцией /= с 100
1182   Иначе
1184     Записывает в Power10 значение 1
1187   Объявляет — const int32 Grid = ((Delta + Power10 - 1) / Power10) * Power10;
1190   Объявляет — double StartIndex = ((LeftIndex + Grid - 1) / Grid) * Grid;
1191   Цикл с условием — while (StartIndex < 0)
1193     Обновляет StartIndex операцией += с Grid
1196   Объявляет — const float ViewHeight = Viewport.GetHeight();
1198   Объявляет — const FLinearColor GridColor(0.0f, 0.0f, 0.0f, 0.1f);
1201   Объявляет — const FLinearColor TopTextColor(1.0f, 1.0f, 1.0f, 0.7f);
1205   Цикл — for (int32 Index = StartIndex; Index < RightIndex; Index += Grid)
1207     Объявляет — const float X = FMath::RoundToFloat(ViewportX.GetOffsetForValue(Index));
1210     Вызывает DrawContext.DrawBox(X, 0, 1, ViewHeight, Brush, GridColor)
1212     Объявляет — const FString Text = FText::AsNumber(Index).ToString();
1222     Вызывает DrawContext.DrawText(X + 2.0f, 10.0f, Text, Font, TopTextColor)
1224   Операция — DrawContext.LayerId++
```

<a id="sym-700849"></a>

## SNPSimFrameView::OnMouseButtonDown

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 1231 · function

```
FReply SNPSimFrameView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1231–1276

```
1233 Объявляет — FReply Reply = FReply::Unhandled();
1235 Записывает в MousePositionOnButtonDown значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
1236 Записывает в ViewportPosXOnButtonDown значение Viewport.GetHorizontalAxisViewport().GetPos()
1237 Записывает в ViewportPosYOnButtonDown значение Viewport.GetVerticalAxisViewport().GetPos()
1239 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
1241   Записывает в bIsLMB_Pressed значение true
1244   Записывает в Reply значение FReply::Handled().CaptureMouse(SharedThis(this))
1246   Объявляет — FMouseOverInfo MouseOver = GetMouseOverInfo(MousePositionOnButtonDown);
1248   Если (MouseOver.DrawSimTick || MouseOver.DrawNetRecv)
1250     Объявляет — const FSimulationData::FTick* ClickedTick = MouseOver.DrawSimTick ? &MouseOver.DrawSimTick->Source.Tick : nullptr;
1251     Объявляет — const FSimulationData::FNetSerializeRecv* ClickedMouseRecv = MouseOver.GetNetRecv(NetworkPredictionWindow->GetFilteredDataCollection().LastEngineFrame);
1252     Вызывает NetworkPredictionWindow->NotifySimContentClicked(FSimContentsView { MouseOver.Track->View, ClickedTick, ClickedMouseRecv })
1255     Записывает в bIsStateDirty значение true
1258 Иначе
1258   Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
1260     Записывает в bIsRMB_Pressed значение true
1263     Записывает в Reply значение FReply::Handled().CaptureMouse(SharedThis(this))
1265   Иначе
1265     Если (MouseEvent.GetEffectingButton() == EKeys::ThumbMouseButton)
1267       Вызывает NetworkPredictionWindow->JumpPreviousViewedEngineFrame()
1268       Записывает в Reply значение FReply::Handled()
1270     Иначе
1270       Если (MouseEvent.GetEffectingButton() == EKeys::ThumbMouseButton2)
1272         Вызывает NetworkPredictionWindow->JumpNextViewedEngineFrame()
1273         Записывает в Reply значение FReply::Handled()
1275 Возвращает Reply
```

<a id="sym-700850"></a>

## SNPSimFrameView::OnMouseButtonUp

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 1280 · function

```
FReply SNPSimFrameView::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST с фрагментами · строки 1280–1379

```
1282 Объявляет — FReply Reply = FReply::Unhandled();
1284 Записывает в MousePositionOnButtonUp значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
1286 Объявляет — const bool bIsValidForMouseClick = MousePositionOnButtonUp.Equals(MousePositionOnButtonDown, MOUSE_SNAP_DISTANCE);
1288 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
1290   Если (bIsLMB_Pressed)
1292     Если (bIsScrolling)
1294       Записывает в bIsScrolling значение false
1295       Записывает в CursorType значение ECursorType::Default
1297     Иначе
1297       Если (bIsValidForMouseClick)
1302     Записывает в bIsLMB_Pressed значение false
1305     Записывает в Reply значение FReply::Handled().ReleaseMouseCapture()
1308 Иначе
1308   Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
1310     Если (bIsRMB_Pressed)
1312       Если (bIsScrolling)
1314         Записывает в bIsScrolling значение false
1315         Записывает в CursorType значение ECursorType::Default
1317       Иначе
1317         Если (bIsValidForMouseClick)
1319           Объявляет — FMouseOverInfo MouseOver = GetMouseOverInfo(MousePositionOnButtonDown);
1321           Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
1322           Объявляет — const FSimulationData::FNetSerializeRecv* NetRecv = MouseOver.GetNetRecv(NetworkPredictionWindow->GetFilteredDataCollection().LastEngineFrame);
1324           Если (MouseOver.Group)
1326             Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SortGroupToTop", "Sort to top"), LOCTEXT("SortGroupToTopTip", "Bring this Actor Group to the top of the Simulation Timeline View"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SNPSimFrameView::SortActorGroupToTop, MouseOver.Group)), NAME_None, EUserInterfaceActionType::Button )
1336           Если (MouseOver.DrawSimTick)
1338             Объявляет — FString Text = FString::Printf(TEXT("Sim Tick: Jump To %" UINT64_FMT), MouseOver.DrawSimTick->Source.Tick.EngineFrame);
1340             Вызывает MenuBuilder.AddMenuEntry( FText::FromString(Text), LOCTEXT("JumpToSimFrameEngineNumToolTip", "Jump to the Engine Frame that this tick was made on."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(NetworkPredictionWindow.Get(), &SNPWindow::SetEngineFrame, MouseOver.DrawSimTick->Source.Tick.EngineFrame, true)), NAME_None, EUserInterfaceActionType::Button )
1350           Если (NetRecv)
1352             Объявляет — FString Text = FString::Printf(TEXT("Net Recv: Jump To %" UINT64_FMT), NetRecv->EngineFrame);
1354             Вызывает MenuBuilder.AddMenuEntry( FText::FromString(Text), LOCTEXT("JumpToNetRecvEngineNumToolTip", "Jump to the Engine Frame that this Net Receive was received on."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(NetworkPredictionWindow.Get(), &SNPWindow::SetEngineFrame, NetRecv->EngineFrame, true)), NAME_None, EUserInterfaceActionType::Button )
1364           Объявляет — TSharedRef<SWidget> MenuWidget = MenuBuilder.MakeWidget();
1366           Объявляет — FWidgetPath EventPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
1367           Объявляет — const FVector2D ScreenSpacePosition = MouseEvent.GetScreenSpacePosition();
1368           Вызывает FSlateApplication::Get().PushMenu(SharedThis(this), EventPath, MenuWidget, ScreenSpacePosition, FPopupTransitionEffect::ContextMenu)
1371       Записывает в bIsRMB_Pressed значение false
1374       Записывает в Reply значение FReply::Handled().ReleaseMouseCapture()
1378 Возвращает Reply
```

<a id="sym-700851"></a>

## SNPSimFrameView::OnMouseEnter

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 1381 · function

```
void SNPSimFrameView::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1381–1384

```
1382 Пустое тело функции.
```

<a id="sym-700852"></a>

## SNPSimFrameView::OnMouseLeave

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 1385 · function

```
void SNPSimFrameView::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 1385–1397

```
1387 Если (!HasMouseCapture())
1389   Записывает в bIsLMB_Pressed значение false
1390   Записывает в bIsRMB_Pressed значение false
1392   Вызывает HoverView.Reset()
1393   Записывает в TooltipOpacity значение 0.f
1395   Записывает в CursorType значение ECursorType::Default
```

<a id="sym-700853"></a>

## SNPSimFrameView::OnMouseWheel

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 1399 · function

```
FReply SNPSimFrameView::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1399–1432

```
1401 Записывает в MousePosition значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
1403 Если (MouseEvent.GetModifierKeys().IsShiftDown())
1405   Объявляет — FNPAxisViewportDouble& ViewportY = Viewport.GetVerticalAxisViewport();
1408   Объявляет — const float Delta = MouseEvent.GetWheelDelta();
1409   Объявляет — constexpr float ZoomStep = 0.25f;
1410   Объявляет — float ScaleY;
1412   Если (Delta > 0)
1414     Записывает в ScaleY значение ViewportY.GetScale() * FMath::Pow(1.0f + ZoomStep, Delta)
1416   Иначе
1418     Записывает в ScaleY значение ViewportY.GetScale() * FMath::Pow(1.0f / (1.0f + ZoomStep), -Delta)
1421   Вызывает ViewportY.SetScale(ScaleY)
1424 Иначе
1427   Объявляет — const float Delta = MouseEvent.GetWheelDelta();
1428   Вызывает ZoomHorizontally(Delta, MousePosition.X)
1431 Возвращает FReply::Handled()
```

<a id="sym-700854"></a>

## SNPSimFrameView::OnMouseMove

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 1434 · function

```
FReply SNPSimFrameView::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1434–1498

```
1436 Объявляет — FReply Reply = FReply::Unhandled();
1438 Записывает в MousePosition значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
1440 Если (!MouseEvent.GetCursorDelta().IsZero())
1442   Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton) || MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton))
1445     Если (HasMouseCapture())
1447       Если (!bIsScrolling)
1449         Записывает в bIsScrolling значение true
1450         Записывает в CursorType значение ECursorType::Hand
1452         Вызывает HoverView.Reset()
1455       Объявляет — FNPAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
1456       Объявляет — const float PosX = ViewportPosXOnButtonDown + (MousePositionOnButtonDown.X - MousePosition.X);
1457       Вызывает ViewportX.ScrollAtValue(ViewportX.GetValueAtPos(PosX))
1458       Вызывает UpdateHorizontalScrollBar()
1461       Объявляет — FNPAxisViewportDouble& ViewportY = Viewport.GetVerticalAxisViewport();
1462       Объявляет — const float PosY = ViewportPosYOnButtonDown + (MousePositionOnButtonDown.Y - MousePosition.Y);
1463       Вызывает ViewportY.ScrollAtValue(ViewportY.GetValueAtPos(PosY))
1464       Вызывает UpdateVerticalScrollBar()
1467       Вызывает OnUserScroll()
1470   Иначе
1472     Записывает в TooltipOpacity значение 0.f
1473     Записывает в HoverView.Tick значение nullptr
1474     Записывает в HoverView.NetRecv значение nullptr
1476     Объявляет — FMouseOverInfo MouseOver = GetMouseOverInfo(MousePosition);
1477     Если (MouseOver.DrawNetRecv && ensure(MouseOver.Track))
1479       Записывает в HoverView.NetRecv значение &MouseOver.DrawNetRecv->Source.NetRecv
1480       Записывает в HoverView.X значение MouseOver.DrawNetRecv->X
1481       Записывает в HoverView.Y значение MouseOver.Track->Y
1482       Записывает в TooltipOpacity значение 1.f
1485     Если (MouseOver.DrawSimTick && ensure(MouseOver.Track))
1487       Записывает в HoverView.Tick значение &MouseOver.DrawSimTick->Source.Tick
1488       Записывает в HoverView.X значение MouseOver.DrawSimTick->X
1489       Записывает в HoverView.Y значение MouseOver.Track->Y
1490       Записывает в TooltipOpacity значение 1.f
1494   Записывает в Reply значение FReply::Handled()
1497 Возвращает Reply
```

<a id="sym-700855"></a>

## SNPSimFrameView::GetMouseOverInfo

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 1500 · function

```
SNPSimFrameView::FMouseOverInfo SNPSimFrameView::GetMouseOverInfo(FVector2D InMousePosition) const
```

AST · строки 1500–1570

```
1502 Объявляет — FMouseOverInfo Info;
1504 Объявляет — const float Y = InMousePosition.Y;
1505 Объявляет — const float X = InMousePosition.X;
1507 Если (Y > Viewport.GetContentStartY())
1509   Объявляет — auto GetMouseOverInfo = [&]() { for (const FSimulationActorGroup& Group : SimulationFrameView.ActorGroups) { if (Y >= Group.Y && Y < (Group.Y + Group.H)) { Info.Group = &Group; for (const FSimulationTrack& SimTrack : Group.SimulationTracks) { auto FindNetRecv = [&](const TArray<FSimulationTrack::FSubTrack::FDrawNetRecv>& DrawNetRecvList) { for (const FSimulationTrack::FSubTrack::FDrawNetRecv& DrawNetRecv : DrawNetRecvList) { if (X >= DrawNetRecv.X && X < (DrawNetRecv.X + DrawNetRecv.W())) { Info.DrawNetRecv = &DrawNetRecv; return; } } }; Info.Track = &SimTrack; for (const FSimulationTrack::FSubTrack& SubTrack : SimTrack.SubTracks) { if (Y >= SubTrack.Y && Y < (SubTrack.Y + SubTrack.H)) { Info.SubTrack = &SubTrack; auto FindTick = [&]() { for (const FSimulationTrack::FSubTrack::FDrawTick& DrawTick : SubTrack.DrawTickList) { if (X >= DrawTick.X && X < (DrawTick.X + DrawTick.W)) { Info.DrawSimTick = &DrawTick; return; } } }; if (&SubTrack == &SimTrack.SubTracks[0]) { FindNetRecv(SimTrack.OrphanedDrawNetRecvList); } FindNetRecv(SubTrack.DrawNetRecvList); FindTick(); return; } } } return; } } };
1566   Вызывает GetMouseOverInfo()
1569 Возвращает Info
```

<a id="sym-700856"></a>

## SNPSimFrameView::GetMouseOverInfo::__anonaf1ac1d70f02

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 1510 · function

```
SNPSimFrameView::GetMouseOverInfo::__anonaf1ac1d70f02()
```

Лямбда AST · строки 1510–1564

```
1509 Захват лямбды — [&]
1511 Перебор — for (const FSimulationActorGroup& Group : SimulationFrameView.ActorGroups)
1513   Если (Y >= Group.Y && Y < (Group.Y + Group.H))
1515     Записывает в Info.Group значение &Group
1516     Перебор — for (const FSimulationTrack& SimTrack : Group.SimulationTracks)
1518       Объявляет — auto FindNetRecv = [&](const TArray<FSimulationTrack::FSubTrack::FDrawNetRecv>& DrawNetRecvList) { for (const FSimulationTrack::FSubTrack::FDrawNetRecv& DrawNetRecv : DrawNetRecvList) { if (X >= DrawNetRecv.X && X < (DrawNetRecv.X + DrawNetRecv.W())) { Info.DrawNetRecv = &DrawNetRecv; return; } } };
1530       Записывает в Info.Track значение &SimTrack
1531       Перебор — for (const FSimulationTrack::FSubTrack& SubTrack : SimTrack.SubTracks)
1533         Если (Y >= SubTrack.Y && Y < (SubTrack.Y + SubTrack.H))
1535           Записывает в Info.SubTrack значение &SubTrack
1537           Объявляет — auto FindTick = [&]() { for (const FSimulationTrack::FSubTrack::FDrawTick& DrawTick : SubTrack.DrawTickList) { if (X >= DrawTick.X && X < (DrawTick.X + DrawTick.W)) { Info.DrawSimTick = &DrawTick; return; } } };
1549           Если (&SubTrack == &SimTrack.SubTracks[0])
1551             Вызывает FindNetRecv(SimTrack.OrphanedDrawNetRecvList)
1554           Вызывает FindNetRecv(SubTrack.DrawNetRecvList)
1555           Вызывает FindTick()
1556           Завершает вызов без значения
1561     Завершает вызов без значения
```

<a id="sym-700857"></a>

## SNPSimFrameView::GetMouseOverInfo::__anonaf1ac1d70f02::__anonaf1ac1d71002

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 1519 · function

```
SNPSimFrameView::GetMouseOverInfo::__anonaf1ac1d70f02::__anonaf1ac1d71002(const TArray<FSimulationTrack::FSubTrack::FDrawNetRecv>& DrawNetRecvList)
```

Лямбда AST · строки 1519–1528

```
1518 Захват лямбды — [&]
1520 Перебор — for (const FSimulationTrack::FSubTrack::FDrawNetRecv& DrawNetRecv : DrawNetRecvList)
1522   Если (X >= DrawNetRecv.X && X < (DrawNetRecv.X + DrawNetRecv.W()))
1524     Записывает в Info.DrawNetRecv значение &DrawNetRecv
1525     Завершает вызов без значения
```

<a id="sym-700858"></a>

## SNPSimFrameView::GetMouseOverInfo::__anonaf1ac1d70f02::__anonaf1ac1d71102

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 1538 · function

```
SNPSimFrameView::GetMouseOverInfo::__anonaf1ac1d70f02::__anonaf1ac1d71102()
```

Лямбда AST · строки 1538–1547

```
1537 Захват лямбды — [&]
1539 Перебор — for (const FSimulationTrack::FSubTrack::FDrawTick& DrawTick : SubTrack.DrawTickList)
1541   Если (X >= DrawTick.X && X < (DrawTick.X + DrawTick.W))
1543     Записывает в Info.DrawSimTick значение &DrawTick
1544     Завершает вызов без значения
```

<a id="sym-700859"></a>

## SNPSimFrameView::Reset

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 1572 · function

```
void SNPSimFrameView::Reset()
```

AST · строки 1572–1581

```
1574 Вызывает Viewport.Reset()
1575 Объявляет — FNPAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
1576 Вызывает ViewportX.SetScaleLimits(1.f, 16.0f)
1577 Вызывает ViewportX.SetScale(5.0f)
1578 Объявляет — FNPAxisViewportDouble& ViewportY = Viewport.GetVerticalAxisViewport();
1579 Записывает в bIsViewportDirty значение true
1580 Записывает в bIsStateDirty значение true
```

<a id="sym-700860"></a>

## SNPSimFrameView::HorizontalScrollBar_OnUserScrolled

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 1583 · function

```
void SNPSimFrameView::HorizontalScrollBar_OnUserScrolled(float ScrollOffset)
```

AST · строки 1583–1588

```
1585 Объявляет — FNPAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
1586 Вызывает ViewportX.OnUserScrolled(HorizontalScrollBar, ScrollOffset)
1587 Вызывает OnUserScroll()
```

<a id="sym-700861"></a>

## SNPSimFrameView::UpdateHorizontalScrollBar

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 1590 · function

```
void SNPSimFrameView::UpdateHorizontalScrollBar()
```

AST · строки 1590–1594

```
1592 Объявляет — FNPAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
1593 Вызывает ViewportX.UpdateScrollBar(HorizontalScrollBar)
```

<a id="sym-700862"></a>

## SNPSimFrameView::VerticalScrollBar_OnUserScrolled

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 1596 · function

```
void SNPSimFrameView::VerticalScrollBar_OnUserScrolled(float ScrollOffset)
```

AST · строки 1596–1601

```
1598 Объявляет — FNPAxisViewportDouble& ViewportY = Viewport.GetVerticalAxisViewport();
1599 Вызывает ViewportY.OnUserScrolled(VerticalScrollBar, ScrollOffset)
1600 Вызывает OnUserScroll()
```

<a id="sym-700863"></a>

## SNPSimFrameView::UpdateVerticalScrollBar

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 1603 · function

```
void SNPSimFrameView::UpdateVerticalScrollBar()
```

AST · строки 1603–1607

```
1605 Объявляет — FNPAxisViewportDouble& ViewportY = Viewport.GetVerticalAxisViewport();
1606 Вызывает ViewportY.UpdateScrollBar(VerticalScrollBar)
```

<a id="sym-700864"></a>

## SNPSimFrameView::ZoomHorizontally

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 1609 · function

```
void SNPSimFrameView::ZoomHorizontally(const float Delta,const float X)
```

AST · строки 1609–1616

```
1611 Объявляет — FNPAxisViewportInt32& ViewportX = Viewport.GetHorizontalAxisViewport();
1612 Вызывает ViewportX.RelativeZoomWithFixedOffset(Delta, X)
1613 Вызывает ViewportX.ScrollAtValue(ViewportX.GetValueAtPos(ViewportX.GetPos()))
1614 Вызывает UpdateHorizontalScrollBar()
1615 Записывает в bIsDrawDirty значение true
```

<a id="sym-700865"></a>

## SNPSimFrameView::OnUserScroll

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 1618 · function

```
void SNPSimFrameView::OnUserScroll()
```

AST · строки 1618–1622

```
1620 Записывает в bAutoScroll значение false
1621 Записывает в bIsDrawDirty значение true
```

<a id="sym-700866"></a>

## SNPSimFrameView::OnGetOptionsMenu

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 1624 · function

```
void SNPSimFrameView::OnGetOptionsMenu(FMenuBuilder & Builder)
```

AST · строки 1624–1677

```
1626 Вызывает Builder.BeginSection(NAME_None, LOCTEXT("SimulationFrameViewLabel", "Simulation Frame View"))
1628 Вызывает Builder.AddMenuEntry( LOCTEXT("CompactViewLabel","Compact View"), LOCTEXT("CompactViewLabelToolTip", "Display Simulation Frames in a more compact fashion. Takes less vertical space but can make harder to read."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SNPSimFrameView::ToggleCompactSimFrameView), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SNPSimFrameView::CompactSimFrameView)), NAME_None, EUserInterfaceActionType::ToggleButton )
1639 Вызывает Builder.AddMenuEntry( LOCTEXT("LinearViewLabel","Linear View"), LOCTEXT("LinearViewLabelToolTip", "Display Simulation Frames in contingous linear series when possible. Can take more vertical space but is generally easier to read."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SNPSimFrameView::ToggleLinearSimFrameview), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SNPSimFrameView::LinearSimFrameView)), NAME_None, EUserInterfaceActionType::ToggleButton )
1650 Вызывает Builder.EndSection()
1652 Вызывает Builder.BeginSection(NAME_None, LOCTEXT("SimulationFrameContentViewLabel", "Simulation Frame Contents"))
1654 Вызывает Builder.AddMenuEntry( LOCTEXT("FrameViewLabel","Frame Number"), LOCTEXT("FrameViewLabelToolTip", "Display Simulation Frames number in the tick boxes."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SNPSimFrameView::SetFrameContentView_FrameNumber), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SNPSimFrameView::IsFrameContentView_FrameNumber)), NAME_None, EUserInterfaceActionType::RadioButton )
1665 Вызывает Builder.AddMenuEntry( LOCTEXT("BufferedInputCmdsViewLabel","Buffered InputCmds"), LOCTEXT("BufferedInputCmdsViewLabelToolTip", "Display number of buffered InputCmds in the tick boxes."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SNPSimFrameView::SetFrameContentView_NumBufferdInputCmds), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SNPSimFrameView::IsFrameContentView_BufferedInputCmds)), NAME_None, EUserInterfaceActionType::RadioButton )
1676 Вызывает Builder.EndSection()
```

<a id="sym-700867"></a>

## SNPSimFrameView::SearchUserData

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 1679 · function

```
void SNPSimFrameView::SearchUserData(const FText & InFilterText)
```

AST · строки 1679–1683

```
1681 Записывает в UserStateSearchString значение InFilterText.ToString()
1682 Записывает в bIsStateDirty значение true
```

<a id="sym-700868"></a>

## SNPSimFrameView::PerformSearch

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 1685 · function

```
bool SNPSimFrameView::PerformSearch(const FSimulationData::FTick & Tick,const FSimulationData::FRestrictedView & SimView)
```

AST · строки 1685–1711

```
1687 Если (UserStateSearchString.IsEmpty())
1689   Возвращает false
1692 Объявляет — TArray<const FSimulationData::FUserState*, TInlineAllocator<5>> UserStates;
1694 Объявляет — const int32 InputFrame = Tick.OutputFrame - 1;
1695 Объявляет — const int32 OutputFrame = Tick.OutputFrame;
1696 Объявляет — const uint64 EngineFrame = Tick.EngineFrame;
1698 Объявляет — const uint8 Mask = (uint8)ENP_UserStateSource::NetRecv;
1700 Вызывает UserStates.Add(SimView.UserData.Get(ENP_UserState::Input, InputFrame, EngineFrame, Mask))
1702 Вызывает UserStates.Add(SimView.UserData.Get(ENP_UserState::Sync, InputFrame, EngineFrame, Mask))
1703 Вызывает UserStates.Add(SimView.UserData.Get(ENP_UserState::Aux, InputFrame, EngineFrame, Mask))
1704 Вызывает UserStates.Add(SimView.UserData.Get(ENP_UserState::Physics, InputFrame, EngineFrame, Mask))
1706 Вызывает UserStates.Add(SimView.UserData.Get(ENP_UserState::Sync, OutputFrame, EngineFrame, Mask))
1707 Вызывает UserStates.Add(SimView.UserData.Get(ENP_UserState::Aux, OutputFrame, EngineFrame, Mask))
1708 Вызывает UserStates.Add(SimView.UserData.Get(ENP_UserState::Physics, OutputFrame, EngineFrame, Mask))
1710 Возвращает PerformSearchInternal(UserStates)
```

<a id="sym-700869"></a>

## SNPSimFrameView::PerformSearch

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 1713 · function

```
bool SNPSimFrameView::PerformSearch(const FSimulationData::FNetSerializeRecv & NetRecv,const FSimulationData::FRestrictedView & SimView)
```

AST · строки 1713–1731

```
1715 Если (UserStateSearchString.IsEmpty())
1717   Возвращает false
1720 Объявляет — TArray<const FSimulationData::FUserState*, TInlineAllocator<3>> UserStates;
1722 Объявляет — const int32 SimFrame = NetRecv.Frame;
1723 Объявляет — const uint64 EngineFrame = NetRecv.EngineFrame;
1725 Объявляет — uint8 Mask = ~((uint8)ENP_UserStateSource::NetRecv | (uint8)ENP_UserStateSource::NetRecvCommit);
1726 Вызывает UserStates.Add(SimView.UserData.Get(ENP_UserState::Input, SimFrame, EngineFrame, Mask))
1727 Вызывает UserStates.Add(SimView.UserData.Get(ENP_UserState::Sync, SimFrame, EngineFrame, Mask))
1728 Вызывает UserStates.Add(SimView.UserData.Get(ENP_UserState::Aux, SimFrame, EngineFrame, Mask))
1730 Возвращает PerformSearchInternal(UserStates)
```

<a id="sym-700870"></a>

## SNPSimFrameView::PerformSearchInternal

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 1733 · function

```
bool SNPSimFrameView::PerformSearchInternal(const TArrayView<const FSimulationData::FUserState * const> & UserStates)
```

AST · строки 1733–1743

```
1735 Перебор — for (const FSimulationData::FUserState* UserState : UserStates)
1737   Если (UserState && FCString::Stristr(UserState->UserStr, *UserStateSearchString) != nullptr)
1739     Возвращает true
1742 Возвращает false
```

<a id="sym-700871"></a>

## SNPSimFrameView::SortActorGroupToTop

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.cpp, строка 1745 · function

```
void SNPSimFrameView::SortActorGroupToTop(const FSimulationActorGroup * Group)
```

AST · строки 1745–1750

```
1747 Вызывает UserSortedNetActors.Remove(Group->ID)
1748 Вызывает UserSortedNetActors.Push(Group->ID)
1749 Записывает в bIsStateDirty значение true
```

<a id="sym-700872"></a>

## FSimulationTrack::FSubTrack::FDrawNetRecv::W

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 71 · function

```
float FSimulationTrack::FSubTrack::FDrawNetRecv::W()
```

AST · строки 71–71

```
71 Возвращает 3.f
```

<a id="sym-700873"></a>

## FSimulationFrameView::Reset

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 135 · function

```
void FSimulationFrameView::Reset()
```

AST · строки 135–139

```
137 Записывает в HeadEngineFrame значение 0
138 Вызывает ActorGroups.Reset()
```

<a id="sym-700874"></a>

## FSimFrameHoverView::Reset

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 156 · function

```
void FSimFrameHoverView::Reset()
```

AST · строки 156–162

```
158 Записывает в Tick значение nullptr
159 Записывает в NetRecv значение nullptr
160 Записывает в X значение 0
161 Записывает в Y значение 0
```

<a id="sym-700875"></a>

## FSimFrameViewport::FSimFrameViewport

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 176 · function

```
FSimFrameViewport::FSimFrameViewport()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает Reset()
```

<a id="sym-700876"></a>

## FSimFrameViewport::Reset

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 181 · function

```
void FSimFrameViewport::Reset()
```

AST · строки 181–185

```
183 Вызывает HorizontalAxisViewport.Reset()
184 Вызывает VerticalAxisViewport.Reset()
```

<a id="sym-700877"></a>

## FSimFrameViewport::GetHorizontalAxisViewport

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 187 · function

```
const FNPAxisViewportInt32 & FSimFrameViewport::GetHorizontalAxisViewport() const
```

Границы Ctags · строки 187–187

```
187 Возвращает HorizontalAxisViewport
```

<a id="sym-700878"></a>

## FSimFrameViewport::GetHorizontalAxisViewport

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 188 · function

```
FNPAxisViewportInt32 & FSimFrameViewport::GetHorizontalAxisViewport()
```

Границы Ctags · строки 188–188

```
188 Возвращает HorizontalAxisViewport
```

<a id="sym-700879"></a>

## FSimFrameViewport::GetVerticalAxisViewport

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 190 · function

```
const FNPAxisViewportDouble & FSimFrameViewport::GetVerticalAxisViewport() const
```

Границы Ctags · строки 190–190

```
190 Возвращает VerticalAxisViewport
```

<a id="sym-700880"></a>

## FSimFrameViewport::GetVerticalAxisViewport

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 191 · function

```
FNPAxisViewportDouble & FSimFrameViewport::GetVerticalAxisViewport()
```

Границы Ctags · строки 191–191

```
191 Возвращает VerticalAxisViewport
```

<a id="sym-700881"></a>

## FSimFrameViewport::GetWidth

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 193 · function

```
float FSimFrameViewport::GetWidth() const
```

Возвращает результат HorizontalAxisViewport.GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–193

```
193 Возвращает HorizontalAxisViewport.GetSize()
```

<a id="sym-700882"></a>

## FSimFrameViewport::GetHeight

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 194 · function

```
float FSimFrameViewport::GetHeight() const
```

Возвращает результат VerticalAxisViewport.GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–194

```
194 Возвращает VerticalAxisViewport.GetSize()
```

<a id="sym-700883"></a>

## FSimFrameViewport::SetSize

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 196 · function

```
bool FSimFrameViewport::SetSize(const float InWidth,const float InHeight)
```

AST · строки 196–206

```
198 Объявляет — const bool bWidthChanged = HorizontalAxisViewport.SetSize(InWidth);
199 Объявляет — const bool bHeightChanged = VerticalAxisViewport.SetSize(InHeight);
200 Если (bWidthChanged || bHeightChanged)
202   Вызывает OnSizeChanged()
203   Возвращает true
205 Возвращает false
```

<a id="sym-700884"></a>

## FSimFrameViewport::GetSampleWidth

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 208 · function

```
float FSimFrameViewport::GetSampleWidth() const
```

Возвращает результат HorizontalAxisViewport.GetSampleSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–208

```
208 Возвращает HorizontalAxisViewport.GetSampleSize()
```

<a id="sym-700885"></a>

## FSimFrameViewport::GetNumFramesPerSample

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 209 · function

```
int32 FSimFrameViewport::GetNumFramesPerSample() const
```

Возвращает результат HorizontalAxisViewport.GetNumSamplesPerPixel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–209

```
209 Возвращает HorizontalAxisViewport.GetNumSamplesPerPixel()
```

<a id="sym-700886"></a>

## FSimFrameViewport::GetFirstFrameIndex

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 210 · function

```
int32 FSimFrameViewport::GetFirstFrameIndex() const
```

Возвращает результат HorizontalAxisViewport.GetValueAtOffset с аргументами 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–210

```
210 Возвращает HorizontalAxisViewport.GetValueAtOffset(0.0f)
```

<a id="sym-700887"></a>

## FSimFrameViewport::GetContentStartY

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 212 · function

```
float FSimFrameViewport::GetContentStartY() const
```

AST · строки 212–212

```
212 Возвращает 30.f
```

<a id="sym-700888"></a>

## FSimFrameViewport::GetTrackPadding

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 213 · function

```
float FSimFrameViewport::GetTrackPadding() const
```

Возвращает результат GetSubTrackHeight без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–213

```
213 Возвращает GetSubTrackHeight()
```

<a id="sym-700889"></a>

## FSimFrameViewport::GetSubTrackHeight

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 214 · function

```
float FSimFrameViewport::GetSubTrackHeight() const
```

AST · строки 214–220

```
216 Объявляет — const float BaselineY = FMath::RoundToFloat(VerticalAxisViewport.GetOffsetForValue(0.0));
217 Объявляет — const float ValueY = FMath::RoundToFloat(VerticalAxisViewport.GetOffsetForValue(20.0));
218 Объявляет — const float H = ValueY - BaselineY;
219 Возвращает H
```

<a id="sym-700890"></a>

## FSimFrameViewport::OnSizeChanged

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 224 · function

```
void FSimFrameViewport::OnSizeChanged()
```

AST · строки 224–226

```
225 Пустое тело функции.
```

<a id="sym-700891"></a>

## FSimFrameViewDrawHelper::FSimFrameViewDrawHelper

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 246 · prototype

```
FSimFrameViewDrawHelper::FSimFrameViewDrawHelper(const FDrawContext & InDrawContext,const FSimFrameViewport & InViewport)
```

[Разбор связанной реализации](symbols-0701.md#sym-700813)

<a id="sym-700892"></a>

## FSimFrameViewDrawHelper::FSimFrameViewDrawHelper

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 251 · prototype

```
FSimFrameViewDrawHelper::FSimFrameViewDrawHelper(const FSimFrameViewDrawHelper &)
```

Явное объявление · строки 251–251

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-700893"></a>

## FSimFrameViewDrawHelper::operator =

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 252 · prototype

```
FSimFrameViewDrawHelper & FSimFrameViewDrawHelper::operator =(const FSimFrameViewDrawHelper &)
```

Явное объявление · строки 252–252

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-700894"></a>

## FSimFrameViewDrawHelper::DrawBackground

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 254 · prototype

```
void FSimFrameViewDrawHelper::DrawBackground(FSimTime PresentableLine) const
```

[Разбор связанной реализации](symbols-0701.md#sym-700814)

<a id="sym-700895"></a>

## FSimFrameViewDrawHelper::DrawCached

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 255 · prototype

```
void FSimFrameViewDrawHelper::DrawCached(const FSimulationFrameView & View,float MinY) const
```

[Разбор связанной реализации](symbols-0701.md#sym-700818)

<a id="sym-700896"></a>

## FSimFrameViewDrawHelper::GetFramColorByStatus

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 257 · prototype

```
FLinearColor FSimFrameViewDrawHelper::GetFramColorByStatus(ESimFrameStatus Status,const bool bDesaturate) const
```

[Разбор связанной реализации](symbols-0701.md#sym-700815)

<a id="sym-700897"></a>

## FSimFrameViewDrawHelper::GetRecvColorByStatus

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 258 · prototype

```
FLinearColor FSimFrameViewDrawHelper::GetRecvColorByStatus(ENetSerializeRecvStatus Status) const
```

[Разбор связанной реализации](symbols-0701.md#sym-700817)

<a id="sym-700898"></a>

## SNPSimFrameView::SNPSimFrameView

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 303 · prototype

```
SNPSimFrameView::SNPSimFrameView()
```

[Разбор связанной реализации](symbols-0701.md#sym-700822)

<a id="sym-700899"></a>

## SNPSimFrameView::~SNPSimFrameView

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 304 · prototype

```
SNPSimFrameView::~SNPSimFrameView()
```

[Разбор связанной реализации](symbols-0701.md#sym-700823)

<a id="sym-700900"></a>

## SNPSimFrameView::SLATE_BEGIN_ARGS

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 306 · function

```
SNPSimFrameView::SLATE_BEGIN_ARGS(SNPSimFrameView)
```

Выполняет присваивание _Clipping из EWidgetClipping::ClipToBounds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 306–309

```
308 Записывает в _Clipping значение EWidgetClipping::ClipToBounds
```

<a id="sym-700901"></a>

## SNPSimFrameView::SLATE_END_ARGS

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 310 · prototype

```
SNPSimFrameView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-700902"></a>

## SNPSimFrameView::Tick

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 314 · prototype

```
void SNPSimFrameView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0701.md#sym-700826)

<a id="sym-700903"></a>

## SNPSimFrameView::OnPaint

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 316 · prototype

```
int32 SNPSimFrameView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0701.md#sym-700847)

<a id="sym-700904"></a>

## SNPSimFrameView::OnMouseMove

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 317 · prototype

```
FReply SNPSimFrameView::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0701.md#sym-700854)

<a id="sym-700905"></a>

## SNPSimFrameView::OnMouseButtonDown

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 318 · prototype

```
FReply SNPSimFrameView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0701.md#sym-700849)

<a id="sym-700906"></a>

## SNPSimFrameView::OnMouseButtonUp

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 319 · prototype

```
FReply SNPSimFrameView::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0701.md#sym-700850)

<a id="sym-700907"></a>

## SNPSimFrameView::OnMouseEnter

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 320 · prototype

```
void SNPSimFrameView::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0701.md#sym-700851)

<a id="sym-700908"></a>

## SNPSimFrameView::OnMouseLeave

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 321 · prototype

```
void SNPSimFrameView::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0701.md#sym-700852)

<a id="sym-700909"></a>

## SNPSimFrameView::OnMouseWheel

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 322 · prototype

```
FReply SNPSimFrameView::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0701.md#sym-700853)

<a id="sym-700910"></a>

## SNPSimFrameView::DrawHorizontalAxisGrid

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 324 · prototype

```
void SNPSimFrameView::DrawHorizontalAxisGrid(FDrawContext & DrawContext,const FSlateBrush * Brush,const FSlateFontInfo & Font) const
```

[Разбор связанной реализации](symbols-0701.md#sym-700848)

<a id="sym-700911"></a>

## SNPSimFrameView::GetViewport

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 326 · function

```
const FSimFrameViewport & SNPSimFrameView::GetViewport() const
```

Границы Ctags · строки 326–326

```
326 Возвращает Viewport
```

<a id="sym-700912"></a>

## SNPSimFrameView::GetMousePosition

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 327 · function

```
const FVector2D & SNPSimFrameView::GetMousePosition() const
```

Границы Ctags · строки 327–327

```
327 Возвращает MousePosition
```

<a id="sym-700913"></a>

## SNPSimFrameView::GetAutoScroll

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 329 · function

```
bool SNPSimFrameView::GetAutoScroll() const
```

AST · строки 329–329

```
329 Возвращает bAutoScroll
```

<a id="sym-700914"></a>

## SNPSimFrameView::SetAutoScroll

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 330 · prototype

```
void SNPSimFrameView::SetAutoScroll(bool bIn)
```

[Разбор связанной реализации](symbols-0701.md#sym-700840)

<a id="sym-700915"></a>

## SNPSimFrameView::SetAutoScrollDirty

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 331 · prototype

```
void SNPSimFrameView::SetAutoScrollDirty()
```

[Разбор связанной реализации](symbols-0701.md#sym-700841)

<a id="sym-700916"></a>

## SNPSimFrameView::OnGetOptionsMenu

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 335 · prototype

```
void SNPSimFrameView::OnGetOptionsMenu(FMenuBuilder & Builder)
```

[Разбор связанной реализации](symbols-0701.md#sym-700866)

<a id="sym-700917"></a>

## SNPSimFrameView::SearchUserData

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 337 · prototype

```
void SNPSimFrameView::SearchUserData(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0701.md#sym-700867)

<a id="sym-700918"></a>

## SNPSimFrameView::Reset

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 341 · prototype

```
void SNPSimFrameView::Reset()
```

[Разбор связанной реализации](symbols-0701.md#sym-700859)

<a id="sym-700919"></a>

## SNPSimFrameView::UpdateState

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 342 · prototype

```
void SNPSimFrameView::UpdateState()
```

[Разбор связанной реализации](symbols-0701.md#sym-700827)

<a id="sym-700920"></a>

## SNPSimFrameView::BuildSimulationView_ActorGroups

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 343 · prototype

```
void SNPSimFrameView::BuildSimulationView_ActorGroups(const struct FFilteredDataCollection & FilteredDataCollection)
```

[Разбор связанной реализации](symbols-0701.md#sym-700828)

<a id="sym-700921"></a>

## SNPSimFrameView::BuildSimulationView_Tracks

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 344 · prototype

```
void SNPSimFrameView::BuildSimulationView_Tracks()
```

[Разбор связанной реализации](symbols-0701.md#sym-700835)

<a id="sym-700922"></a>

## SNPSimFrameView::UpdateDraw

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 347 · prototype

```
void SNPSimFrameView::UpdateDraw()
```

[Разбор связанной реализации](symbols-0701.md#sym-700838)

<a id="sym-700923"></a>

## SNPSimFrameView::HorizontalScrollBar_OnUserScrolled

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 349 · prototype

```
void SNPSimFrameView::HorizontalScrollBar_OnUserScrolled(float ScrollOffset)
```

[Разбор связанной реализации](symbols-0701.md#sym-700860)

<a id="sym-700924"></a>

## SNPSimFrameView::VerticalScrollBar_OnUserScrolled

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 350 · prototype

```
void SNPSimFrameView::VerticalScrollBar_OnUserScrolled(float ScrollOffset)
```

[Разбор связанной реализации](symbols-0701.md#sym-700862)

<a id="sym-700925"></a>

## SNPSimFrameView::UpdateHorizontalScrollBar

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 351 · prototype

```
void SNPSimFrameView::UpdateHorizontalScrollBar()
```

[Разбор связанной реализации](symbols-0701.md#sym-700861)

<a id="sym-700926"></a>

## SNPSimFrameView::UpdateVerticalScrollBar

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 352 · prototype

```
void SNPSimFrameView::UpdateVerticalScrollBar()
```

[Разбор связанной реализации](symbols-0701.md#sym-700863)

<a id="sym-700927"></a>

## SNPSimFrameView::OnUserScroll

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 353 · prototype

```
void SNPSimFrameView::OnUserScroll()
```

[Разбор связанной реализации](symbols-0701.md#sym-700865)

<a id="sym-700928"></a>

## SNPSimFrameView::ZoomHorizontally

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 355 · prototype

```
void SNPSimFrameView::ZoomHorizontally(const float Delta,const float X)
```

[Разбор связанной реализации](symbols-0701.md#sym-700864)

<a id="sym-700929"></a>

## SNPSimFrameView::FMouseOverInfo::GetNetRecv

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 365 · function

```
const FSimulationData::FNetSerializeRecv * SNPSimFrameView::FMouseOverInfo::GetNetRecv(uint64 MaxEngineFrame)
```

AST · строки 365–377

```
367 Объявляет — const FSimulationData::FNetSerializeRecv* Recv = DrawNetRecv ? &DrawNetRecv->Source.NetRecv : nullptr;
368 Если (!Recv && DrawSimTick)
370   Если (DrawSimTick->Source.Tick.StartNetRecv && DrawSimTick->Source.Tick.StartNetRecv->EngineFrame <= MaxEngineFrame)
372     Записывает в Recv значение DrawSimTick->Source.Tick.StartNetRecv
376 Возвращает Recv
```

<a id="sym-700930"></a>

## SNPSimFrameView::GetMouseOverInfo

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 380 · prototype

```
FMouseOverInfo SNPSimFrameView::GetMouseOverInfo(FVector2D InMousePosition) const
```

[Разбор связанной реализации](symbols-0701.md#sym-700855)

<a id="sym-700931"></a>

## SNPSimFrameView::CompactSimFrameView

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 436 · function

```
bool SNPSimFrameView::CompactSimFrameView() const
```

AST · строки 436–436

```
436 Возвращает bCompactSimFrameView
```

<a id="sym-700932"></a>

## SNPSimFrameView::LinearSimFrameView

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 437 · function

```
bool SNPSimFrameView::LinearSimFrameView() const
```

AST · строки 437–437

```
437 Возвращает bLinearSimFrameView
```

<a id="sym-700933"></a>

## SNPSimFrameView::ToggleCompactSimFrameView

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 439 · function

```
void SNPSimFrameView::ToggleCompactSimFrameView()
```

AST · строки 439–439

```
439 Записывает в bCompactSimFrameView значение !bCompactSimFrameView
439 Записывает в bIsStateDirty значение true
```

<a id="sym-700934"></a>

## SNPSimFrameView::ToggleLinearSimFrameview

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 440 · function

```
void SNPSimFrameView::ToggleLinearSimFrameview()
```

AST · строки 440–440

```
440 Записывает в bLinearSimFrameView значение !bLinearSimFrameView
440 Записывает в bIsStateDirty значение true
```

<a id="sym-700935"></a>

## SNPSimFrameView::PerformSearch

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 451 · prototype

```
bool SNPSimFrameView::PerformSearch(const FSimulationData::FTick &,const FSimulationData::FRestrictedView & SimView)
```

[Разбор связанной реализации](symbols-0701.md#sym-700868)

<a id="sym-700936"></a>

## SNPSimFrameView::PerformSearch

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 452 · prototype

```
bool SNPSimFrameView::PerformSearch(const FSimulationData::FNetSerializeRecv &,const FSimulationData::FRestrictedView & SimView)
```

[Разбор связанной реализации](symbols-0701.md#sym-700869)

<a id="sym-700937"></a>

## SNPSimFrameView::PerformSearchInternal

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 453 · prototype

```
bool SNPSimFrameView::PerformSearchInternal(const TArrayView<const FSimulationData::FUserState * const> & UserStates)
```

[Разбор связанной реализации](symbols-0701.md#sym-700870)

<a id="sym-700938"></a>

## SNPSimFrameView::SortActorGroupToTop

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 455 · prototype

```
void SNPSimFrameView::SortActorGroupToTop(const FSimulationActorGroup * Group)
```

[Разбор связанной реализации](symbols-0701.md#sym-700871)

<a id="sym-700939"></a>

## SNPSimFrameView::IsFrameContentView_FrameNumber

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 459 · function

```
bool SNPSimFrameView::IsFrameContentView_FrameNumber() const
```

Результат определяет оператор == для левого операнда SimulationFrameView.ContentType и правого операнда ESimFrameContentType::FrameNumber.

AST · строки 459–459

```
459 Возвращает SimulationFrameView.ContentType == ESimFrameContentType::FrameNumber
```

<a id="sym-700940"></a>

## SNPSimFrameView::IsFrameContentView_BufferedInputCmds

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 460 · function

```
bool SNPSimFrameView::IsFrameContentView_BufferedInputCmds() const
```

Результат определяет оператор == для левого операнда SimulationFrameView.ContentType и правого операнда ESimFrameContentType::NumBufferedInputCmds.

AST · строки 460–460

```
460 Возвращает SimulationFrameView.ContentType == ESimFrameContentType::NumBufferedInputCmds
```

<a id="sym-700941"></a>

## SNPSimFrameView::SetFrameContentView_FrameNumber

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 462 · function

```
void SNPSimFrameView::SetFrameContentView_FrameNumber()
```

AST · строки 462–462

```
462 Записывает в SimulationFrameView.ContentType значение ESimFrameContentType::FrameNumber
462 Записывает в bIsStateDirty значение true
```

<a id="sym-700942"></a>

## SNPSimFrameView::SetFrameContentView_NumBufferdInputCmds

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPSimFrameView.h, строка 463 · function

```
void SNPSimFrameView::SetFrameContentView_NumBufferdInputCmds()
```

AST · строки 463–463

```
463 Записывает в SimulationFrameView.ContentType значение ESimFrameContentType::NumBufferedInputCmds
463 Записывает в bIsStateDirty значение true
```

<a id="sym-700943"></a>

## SNPToolbar::SNPToolbar

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPToolbar.cpp, строка 17 · function

```
SNPToolbar::SNPToolbar()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-700944"></a>

## SNPToolbar::~SNPToolbar

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPToolbar.cpp, строка 21 · function

```
SNPToolbar::~SNPToolbar()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-700945"></a>

## SNPToolbar::Construct

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPToolbar.cpp, строка 25 · function

```
void SNPToolbar::Construct(const FArguments & InArgs,TSharedPtr<SNPWindow> InParentWindow)
```

AST с фрагментами · строки 25–238

```
27 Записывает в ParentWindow значение InParentWindow
29 Операция — struct Local { static void FillViewToolbar(TSharedPtr<SNPWindow> ProfilerWindow, FToolBarBuilder& ToolbarBuilder) { ToolbarBuilder.BeginSection("View"); { ToolbarBuilder.AddToolBarButton(FNetworkPredictionInsightsManager::GetCommands().ToggleAutoScrollSimulationFrames); } ToolbarBuilder.EndSection(); /* ToolbarBuilder.BeginSection("Connection"); { TSharedRef<SWidget> GameInstanceWidget = ProfilerWindow->CreateGameInstanceComboBox(); ToolbarBuilder.AddWidget(GameInstanceWidget); TSharedRef<SWidget> ConnectionWidget = ProfilerWindow->CreateConnectionComboBox(); ToolbarBuilder.AddWidget(ConnectionWidget); TSharedRef<SWidget> ConnectionModeWidget = ProfilerWindow->CreateConnectionModeComboBox(); ToolbarBuilder.AddWidget(ConnectionModeWidget); } ToolbarBuilder.EndSection(); ToolbarBuilder.BeginSection("New"); { //TODO: ToolbarBuilder.AddToolBarButton(FNetworkPredictionManager::GetCommands().OpenNewWindow); } ToolbarBuilder.EndSection(); */ } static void FillRightSideToolbarPre(FToolBarBuilder& ToolbarBuilder) { ToolbarBuilder.BeginSection("Debug"); { ToolbarBuilder.AddToolBarButton(FNetworkPredictionInsightsManager::GetCommands().FirstEngineFrame); ToolbarBuilder.AddToolBarButton(FNetworkPredictionInsightsManager::GetCommands().PrevEngineFrame); } ToolbarBuilder.EndSection(); } static void FillRightSideToolbarPost(FToolBarBuilder& ToolbarBuilder) { ToolbarBuilder.BeginSection("Debug"); { ToolbarBuilder.AddToolBarButton(FNetworkPredictionInsightsManager::GetCommands().NextEngineFrame); ToolbarBuilder.AddToolBarButton(FNetworkPredictionInsightsManager::GetCommands().LastEngineFrame); } ToolbarBuilder.EndSection(); } }
80 Объявляет — TSharedPtr<FUICommandList> CommandList = ParentWindow->GetCommandList();
82 Объявляет — FToolBarBuilder ToolbarBuilder(CommandList.ToSharedRef(), FMultiBoxCustomization::None);
83 Вызывает Local::FillViewToolbar(ParentWindow, ToolbarBuilder)
86 Объявляет — FToolBarBuilder RightSideToolbarBuilderPrev(CommandList.ToSharedRef(), FMultiBoxCustomization::None);
87 Вызывает Local::FillRightSideToolbarPre(RightSideToolbarBuilderPrev)
89 Объявляет — FToolBarBuilder RightSideToolbarBuilderPost(CommandList.ToSharedRef(), FMultiBoxCustomization::None);
90 Вызывает Local::FillRightSideToolbarPost(RightSideToolbarBuilderPost)
93 Операция — ChildSlot [ SNew(SHorizontalBox) #if 0 +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ SNew(SComboButton) .Visibility(EVisibility::Visible) //.ComboButtonStyle(FSourceFilterStyle::Get(), "SourceFilter.ComboButton") //.ForegroundColor(FLinearColor::White) .ContentPadding(0.0f) .OnGetMenuContent(this, &SNPToolbar::OnGetOptionsMenu) .ButtonContent() [ SNew(SHorizontalBox) /* +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) //.TextStyle(FSourceFilterStyle::Get(), "SourceFilter.TextStyle") //.Font(FAppStyle::Get().GetFontStyle("FontAwesome.9")) .Text(FText::FromString(FString(TEXT("\xf0b0")))) ]*/ +SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 0, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) //.TextStyle(FSourceFilterStyle::Get(), "SourceFilter.TextStyle") .Text(LOCTEXT("OptionMenuLabel", "Options")) ] ] ] #endif + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2.0f) .FillWidth(1.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.f) .Padding(2.0f) .MaxWidth(300.f) [ SNew(SSearchBox) .HintText(LOCTEXT("UserStateSearchBoxHint", "Search simulation states")) .OnTextChanged(ParentWindow.ToSharedRef(), &SNPWindow::SearchUserData) .ToolTipText(LOCTEXT("UserStateSearchHint", "Type here to search for content in user simulation states")) .MinDesiredWidth(300.f) ] +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f) [ SNew(SBorder) .Padding(0) .BorderImage(FAppStyle::GetBrush("NoBorder")) .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) [ ToolbarBuilder.MakeWidget() ] ] +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f) [ SAssignNew(PIESessionComboBox, SComboBox<TSharedPtr<int32>>) .ToolTipText(LOCTEXT("PIESessionComboBoxToolTip", "Filters view to a given session of PIE.")) .OptionsSource(&ParentWindow->PIESessionOptions) .Visibility(MakeAttributeLambda([this] { return ParentWindow->PIESessionOptions.Num() > 1 ? EVisibility::Visible : EVisibility::Collapsed; })) .OnSelectionChanged(ParentWindow.ToSharedRef(), &SNPWindow::PIESessionComboBox_OnSelectionChanged) .OnGenerateWidget(ParentWindow.ToSharedRef(), &SNPWindow::PIESessionComboBox_OnGenerateWidget) [ SNew(STextBlock) .Text(ParentWindow.ToSharedRef(), &SNPWindow::PIESessionComboBox_GetSelectionText) ] ] ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f) [ RightSideToolbarBuilderPrev.MakeWidget() ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f) [ SNew(SBorder) .Padding(0) .BorderImage(FAppStyle::GetBrush("NoBorder")) .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) [ SNew(SNumericEntryBox<uint64>) .ToolTipText(LOCTEXT("EngineFrameToolTip", "Current Engine Frame the simulation timeline is viewing.")) .OnValueCommitted_Lambda([this](uint64 InValue, ETextCommit::Type InCommitType){ ParentWindow->SetEngineFrame(InValue); }) .Value_Lambda([this]() { return ParentWindow->GetCurrentEngineFrame(); } ) .MinValue_Lambda([this]() { return ParentWindow->GetMinEngineFrame(); } ) .MaxValue_Lambda([this]() { return ParentWindow->GetMaxEngineFrame(); } ) ] ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f) [ RightSideToolbarBuilderPost.MakeWidget() ] ] ]
```

<a id="sym-700946"></a>

## SNPToolbar::Construct::Local::FillViewToolbar

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPToolbar.cpp, строка 31 · function

```
void SNPToolbar::Construct::Local::FillViewToolbar(TSharedPtr<SNPWindow> ProfilerWindow,FToolBarBuilder & ToolbarBuilder)
```

AST · строки 31–57

```
33 Вызывает ToolbarBuilder.BeginSection("View")
35 Вызывает ToolbarBuilder.AddToolBarButton(FNetworkPredictionInsightsManager::GetCommands().ToggleAutoScrollSimulationFrames)
37 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-700947"></a>

## SNPToolbar::Construct::Local::FillRightSideToolbarPre

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPToolbar.cpp, строка 59 · function

```
void SNPToolbar::Construct::Local::FillRightSideToolbarPre(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 59–67

```
61 Вызывает ToolbarBuilder.BeginSection("Debug")
63 Вызывает ToolbarBuilder.AddToolBarButton(FNetworkPredictionInsightsManager::GetCommands().FirstEngineFrame)
64 Вызывает ToolbarBuilder.AddToolBarButton(FNetworkPredictionInsightsManager::GetCommands().PrevEngineFrame)
66 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-700948"></a>

## SNPToolbar::Construct::Local::FillRightSideToolbarPost

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPToolbar.cpp, строка 68 · function

```
void SNPToolbar::Construct::Local::FillRightSideToolbarPost(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 68–76

```
70 Вызывает ToolbarBuilder.BeginSection("Debug")
72 Вызывает ToolbarBuilder.AddToolBarButton(FNetworkPredictionInsightsManager::GetCommands().NextEngineFrame)
73 Вызывает ToolbarBuilder.AddToolBarButton(FNetworkPredictionInsightsManager::GetCommands().LastEngineFrame)
75 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-700949"></a>

## SNPToolbar::Construct::__anon05e7045b0102

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPToolbar.cpp, строка 181 · function

```
SNPToolbar::Construct::__anon05e7045b0102
```

Лямбда AST · строки 181–181

```
181 Захват лямбды — [this]
181 Возвращает ParentWindow->PIESessionOptions.Num() > 1 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-700950"></a>

## SNPToolbar::Construct::__anon05e7045b0202

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPToolbar.cpp, строка 221 · function

```
SNPToolbar::Construct::__anon05e7045b0202(uint64 InValue, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 221–221

```
221 Захват лямбды — [this]
221 Вызывает ParentWindow->SetEngineFrame(InValue)
```

<a id="sym-700951"></a>

## SNPToolbar::Construct::__anon05e7045b0302

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPToolbar.cpp, строка 222 · function

```
SNPToolbar::Construct::__anon05e7045b0302()
```

Лямбда AST · строки 222–222

```
222 Захват лямбды — [this]
222 Возвращает ParentWindow->GetCurrentEngineFrame()
```

<a id="sym-700952"></a>

## SNPToolbar::Construct::__anon05e7045b0402

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPToolbar.cpp, строка 223 · function

```
SNPToolbar::Construct::__anon05e7045b0402()
```

Лямбда AST · строки 223–223

```
223 Захват лямбды — [this]
223 Возвращает ParentWindow->GetMinEngineFrame()
```

<a id="sym-700953"></a>

## SNPToolbar::Construct::__anon05e7045b0502

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPToolbar.cpp, строка 224 · function

```
SNPToolbar::Construct::__anon05e7045b0502()
```

Лямбда AST · строки 224–224

```
224 Захват лямбды — [this]
224 Возвращает ParentWindow->GetMaxEngineFrame()
```

<a id="sym-700954"></a>

## SNPToolbar::OnGetOptionsMenu

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPToolbar.cpp, строка 240 · function

```
TSharedRef<SWidget> SNPToolbar::OnGetOptionsMenu()
```

AST · строки 240–248

```
242 Объявляет — FMenuBuilder Builder(true, TSharedPtr<FUICommandList>());
243 Если (ParentWindow.IsValid())
245   Вызывает ParentWindow->OnGetOptionsMenu(Builder)
247 Возвращает Builder.MakeWidget()
```

<a id="sym-700955"></a>

## SNPToolbar::SNPToolbar

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPToolbar.h, строка 17 · prototype

```
SNPToolbar::SNPToolbar()
```

[Разбор связанной реализации](symbols-0701.md#sym-700943)

Комментарий исходника

```
Default constructor.
```

<a id="sym-700956"></a>

## SNPToolbar::~SNPToolbar

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPToolbar.h, строка 20 · prototype

```
SNPToolbar::~SNPToolbar()
```

[Разбор связанной реализации](symbols-0701.md#sym-700944)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-700957"></a>

## SNPToolbar::SLATE_BEGIN_ARGS

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPToolbar.h, строка 22 · function

```
SNPToolbar::SLATE_BEGIN_ARGS(SNPToolbar)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-700958"></a>

## SNPToolbar::SLATE_END_ARGS

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPToolbar.h, строка 23 · prototype

```
SNPToolbar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-700959"></a>

## SNPToolbar::OnGetOptionsMenu

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPToolbar.h, строка 35 · prototype

```
TSharedRef<SWidget> SNPToolbar::OnGetOptionsMenu()
```

[Разбор связанной реализации](symbols-0701.md#sym-700954)

<a id="sym-700960"></a>

## SNPWindow::SNPWindow

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 24 · function

```
SNPWindow::SNPWindow()
```

AST · строки 24–27

```
25 Пустое тело функции.
```

<a id="sym-700961"></a>

## SNPWindow::~SNPWindow

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 29 · function

```
SNPWindow::~SNPWindow()
```

AST · строки 29–32

```
30 Пустое тело функции.
```

<a id="sym-700962"></a>

## SNPWindow::Construct

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 34 · function

```
void SNPWindow::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

AST · строки 34–195

```
36 Записывает в InsightsModule значение &FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights")
37 Записывает в CommandList значение MakeShareable(new FUICommandList)
40 Записывает в TabManager значение FGlobalTabmanager::Get()->NewTabManager(ConstructUnderMajorTab)
41 Объявляет — TSharedRef<FWorkspaceItem> AppMenuGroup = TabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("NetworkPredictionMenuGroupName", "Network Prediction Insights"));
44 Вызывает TabManager->RegisterTabSpawner(FNetworkPredictionInsightsTabs::ToolbarID, FOnSpawnTab::CreateRaw(this, &SNPWindow::SpawnTab_Toolbar)) .SetDisplayName(LOCTEXT("DeviceToolbarTabTitle", "Toolbar")) //.SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "Toolbar.Icon.Small")) .SetGroup(AppMenuGroup)
49 Вызывает TabManager->RegisterTabSpawner(FNetworkPredictionInsightsTabs::SimFrameViewID, FOnSpawnTab::CreateRaw(this, &SNPWindow::SpawnTab_SimFrameView)) .SetDisplayName(LOCTEXT("NetworkPredictionInsights.SimFrameViewTabTitle", "Simulation Frame View")) //.SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "PacketView.Icon.Small")) .SetGroup(AppMenuGroup)
55 Вызывает TabManager->RegisterTabSpawner(FNetworkPredictionInsightsTabs::SimFrameContentsID, FOnSpawnTab::CreateRaw(this, &SNPWindow::SpawnTab_SimFrameContentView)) .SetDisplayName(LOCTEXT("NetworkPredictionInsights.SimFrameContentsTitle", "Simulation Frame Content")) //.SetIcon(FSlateIcon(FInsightsStyle::GetStyleSetName(), "PacketContentView.Icon.Small")) .SetGroup(AppMenuGroup)
71 Объявляет — const TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout("NetworkingPredictionInsightsProfilerLayout_v1.0") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->AddTab(FNetworkPredictionInsightsTabs::ToolbarID, ETabState::OpenedTab) ->SetHideTabWell(true) ->SetSizeCoefficient(0.10f) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->SetSizeCoefficient(1.0f) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.65f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.65f) ->SetHideTabWell(true) ->AddTab(FNetworkPredictionInsightsTabs::SimFrameViewID, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.35f) ->SetHideTabWell(true) ->AddTab(FNetworkPredictionInsightsTabs::SimFrameContentsID, ETabState::OpenedTab) ) ) /* ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.35f) //->AddTab(FNetworkingProfilerTabs::NetStatsViewID, ETabState::OpenedTab) //->SetForegroundTab(FNetworkingProfilerTabs::NetStatsViewID) ) */ ) );
124 Объявляет — FMenuBarBuilder MenuBarBuilder = FMenuBarBuilder(CommandList);
126 Вызывает MenuBarBuilder.AddPullDownMenu( LOCTEXT("MenuLabel", "MENU"), FText::GetEmpty(), FNewMenuDelegate::CreateSP(this, &SNPWindow::FillMenu, TabManager), FName(TEXT("MENU")) )
133 Объявляет — TSharedRef<SWidget> MenuWidget = MenuBarBuilder.MakeWidget();
135 Операция — ChildSlot [ SNew(SOverlay) // Version + SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Top) .Padding(0.0f, -16.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Clipping(EWidgetClipping::ClipToBoundsWithoutIntersecting) .Text(LOCTEXT("NetworkPredictionInsightsVersion", "0.1e-32")) .ColorAndOpacity(FLinearColor(0.15f, 0.15f, 0.15f, 1.0f)) ] // Overlay slot for the main window area + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ MenuWidget ] + SVerticalBox::Slot() .FillHeight(1.0f) [ TabManager->RestoreFrom(Layout, ConstructUnderWindow).ToSharedRef() ] ] // Session hint overlay /* + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBorder) //.Visibility(this, &SNetworkingProfilerWindow::IsSessionOverlayVisible) .BorderImage(FAppStyle::GetBrush("NotificationList.ItemBackground")) .Padding(8.0f) [ SNew(STextBlock) .Text(LOCTEXT("SelectTraceOverlayText", "Please select a trace.")) ] ] */ ]
190 Вызывает TabManager->SetMenuMultiBox(MenuBarBuilder.GetMultiBox(), MenuWidget)
192 Вызывает BindCommands()
194 Вызывает SetEngineFrame(0)
```

<a id="sym-700963"></a>

## SNPWindow::Tick

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 197 · function

```
void SNPWindow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 197–213

```
199 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = InsightsModule->GetAnalysisSession();
200 Если (Session.IsValid())
202   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
203   Если (const INetworkPredictionProvider* NetworkPredictionProvider = ReadNetworkPredictionProvider(*Session.Get()))
205     Объявляет — uint64 NewDataCounter = NetworkPredictionProvider->GetNetworkPredictionDataCounter();
206     Если (NewDataCounter != CachedProviderDataCounter)
208       Вызывает PopulateFilteredDataView()
209       Записывает в CachedProviderDataCounter значение NewDataCounter
```

<a id="sym-700964"></a>

## SNPWindow::Reset

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 215 · function

```
void SNPWindow::Reset()
```

AST · строки 215–218

```
216 Пустое тело функции.
```

<a id="sym-700965"></a>

## SNPWindow::BindCommands

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 220 · function

```
void SNPWindow::BindCommands()
```

AST · строки 220–245

```
222 Вызывает Map_ToggleAutoScrollSimulationFrames()
224 Вызывает CommandList->MapAction( FNetworkPredictionInsightsManager::GetCommands().NextEngineFrame, FExecuteAction::CreateSP(this, &SNPWindow::NextEngineFrame), FCanExecuteAction::CreateSP(this, &SNPWindow::CanNextEngineFrame), EUIActionRepeatMode::RepeatEnabled)
230 Вызывает CommandList->MapAction( FNetworkPredictionInsightsManager::GetCommands().PrevEngineFrame, FExecuteAction::CreateSP(this, &SNPWindow::PrevEngineFrame), FCanExecuteAction::CreateSP(this, &SNPWindow::CanPrevEngineFrame), EUIActionRepeatMode::RepeatEnabled)
236 Вызывает CommandList->MapAction( FNetworkPredictionInsightsManager::GetCommands().FirstEngineFrame, FExecuteAction::CreateSP(this, &SNPWindow::FirstEngineFrame), FCanExecuteAction::CreateSP(this, &SNPWindow::CanFirstEngineFrame))
241 Вызывает CommandList->MapAction( FNetworkPredictionInsightsManager::GetCommands().LastEngineFrame, FExecuteAction::CreateSP(this, &SNPWindow::LastEngineFrame), FCanExecuteAction::CreateSP(this, &SNPWindow::CanLastEngineFrame))
```

<a id="sym-700966"></a>

## SNPWindow::OnKeyDown

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 247 · function

```
FReply SNPWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 247–255

```
250 Если (CommandList->ProcessCommandBindings(InKeyEvent.GetKey(), InKeyEvent.GetModifierKeys(), InKeyEvent.IsRepeat()))
252   Возвращает FReply::Handled()
254 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-700967"></a>

## SNPWindow::AutoScrollSimulationFrames

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 257 · function

```
const bool SNPWindow::AutoScrollSimulationFrames() const
```

AST · строки 257–265

```
259 Если (FrameView.IsValid())
261   Возвращает FrameView->GetAutoScroll()
264 Возвращает false
```

<a id="sym-700968"></a>

## SNPWindow::SetAutoScrollSimulationFrames

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 266 · function

```
void SNPWindow::SetAutoScrollSimulationFrames(const bool bAutoScroll)
```

AST · строки 266–272

```
268 Если (FrameView.IsValid())
270   Вызывает FrameView->SetAutoScroll(bAutoScroll)
```

<a id="sym-700969"></a>

## SNPWindow::SetAutoScrollDirty

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 274 · function

```
void SNPWindow::SetAutoScrollDirty()
```

AST · строки 274–280

```
276 Если (FrameView.IsValid())
278   Вызывает FrameView->SetAutoScrollDirty()
```

<a id="sym-700970"></a>

## IMPLEMENT_TOGGLE_COMMAND

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 317 · function

```
IMPLEMENT_TOGGLE_COMMAND(ToggleAutoScrollSimulationFrames,AutoScrollSimulationFrames,SetAutoScrollSimulationFrames)
```

Границы Ctags · строки 317–334

```
322 Если (!InTabManager.IsValid())
324   Завершает вызов без значения
327 Ветка препроцессора — #if !WITH_EDITOR
331 Вызывает TabManager->PopulateLocalTabSpawnerMenu(MenuBuilder)
333 Вызывает OnGetOptionsMenu(MenuBuilder)
```

<a id="sym-700971"></a>

## SNPWindow::SpawnTab_Toolbar

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 336 · function

```
TSharedRef<SDockTab> SNPWindow::SpawnTab_Toolbar(const FSpawnTabArgs & Args)
```

AST · строки 336–347

```
338 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(true) .TabRole(ETabRole::PanelTab) [ SNew(SNPToolbar, SharedThis(this)) ];
345 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &SNPWindow::OnToolbarTabClosed))
346 Возвращает DockTab
```

<a id="sym-700972"></a>

## SNPWindow::SpawnTab_SimFrameView

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 349 · function

```
TSharedRef<SDockTab> SNPWindow::SpawnTab_SimFrameView(const FSpawnTabArgs & Args)
```

AST · строки 349–360

```
351 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(FrameView, SNPSimFrameView, SharedThis(this)) ];
358 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &SNPWindow::OnSimFrameViewTabClosed))
359 Возвращает DockTab
```

<a id="sym-700973"></a>

## SNPWindow::SpawnTab_SimFrameContentView

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 362 · function

```
TSharedRef<SDockTab> SNPWindow::SpawnTab_SimFrameContentView(const FSpawnTabArgs & Args)
```

AST · строки 362–374

```
364 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(SimFrameContents, SNPSimFrameContents, SharedThis(this)) ];
371 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &SNPWindow::OnSimFrameContentTabClosed))
372 Возвращает DockTab
```

<a id="sym-700974"></a>

## SNPWindow::OnSimFrameViewTabClosed

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 376 · function

```
void SNPWindow::OnSimFrameViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

Выполняет присваивание FrameView из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 376–379

```
378 Записывает в FrameView значение nullptr
```

<a id="sym-700975"></a>

## SNPWindow::OnToolbarTabClosed

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 381 · function

```
void SNPWindow::OnToolbarTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 381–384

```
382 Пустое тело функции.
```

<a id="sym-700976"></a>

## SNPWindow::OnSimFrameContentTabClosed

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 386 · function

```
void SNPWindow::OnSimFrameContentTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

Выполняет присваивание SimFrameContents из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 386–389

```
388 Записывает в SimFrameContents значение nullptr
```

<a id="sym-700977"></a>

## SNPWindow::SetEngineFrame

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 393 · function

```
void SNPWindow::SetEngineFrame(uint64 InFrame,const bool bSetAutoScrollDirty)
```

AST · строки 393–412

```
395 Вызывает MaxEngineFrameHistory.SetNum(EngineFrameHistoryIndex+1)
396 Вызывает MaxEngineFrameHistory.Add(InFrame)
397 Записывает в EngineFrameHistoryIndex значение MaxEngineFrameHistory.Num()-1
399 Если (MaxEngineFrameHistory.Num() > 32)
401   Вызывает MaxEngineFrameHistory.RemoveAt(0, 16, EAllowShrinking::No)
402   Обновляет EngineFrameHistoryIndex операцией -= с 16
403   Вызывает check(EngineFrameHistoryIndex >= 0)
406 Записывает в Filter.MaxEngineFrame значение InFrame
407 Вызывает PopulateFilteredDataView()
408 Если (bSetAutoScrollDirty)
410   Вызывает SetAutoScrollDirty()
```

<a id="sym-700978"></a>

## SNPWindow::GetCurrentEngineFrame

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 413 · function

```
uint64 SNPWindow::GetCurrentEngineFrame() const
```

AST · строки 413–416

```
415 Возвращает Filter.MaxEngineFrame == 0 ? UnfilteredDataView.LastEngineFrame : Filter.MaxEngineFrame
```

<a id="sym-700979"></a>

## SNPWindow::GetMinEngineFrame

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 417 · function

```
uint64 SNPWindow::GetMinEngineFrame() const
```

AST · строки 417–421

```
419 Возвращает UnfilteredDataView.FirstEngineFrame
```

<a id="sym-700980"></a>

## SNPWindow::GetMaxEngineFrame

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 422 · function

```
uint64 SNPWindow::GetMaxEngineFrame() const
```

AST · строки 422–425

```
424 Возвращает UnfilteredDataView.LastEngineFrame
```

<a id="sym-700981"></a>

## SNPWindow::NextEngineFrame

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 427 · function

```
void SNPWindow::NextEngineFrame()
```

AST · строки 427–430

```
429 Вызывает SetEngineFrame(FMath::Min<uint64>(GetCurrentEngineFrame()+1, GetMaxEngineFrame()))
```

<a id="sym-700982"></a>

## SNPWindow::CanNextEngineFrame

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 431 · function

```
bool SNPWindow::CanNextEngineFrame() const
```

AST · строки 431–434

```
433 Возвращает (GetCurrentEngineFrame() < GetMaxEngineFrame())
```

<a id="sym-700983"></a>

## SNPWindow::PrevEngineFrame

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 436 · function

```
void SNPWindow::PrevEngineFrame()
```

AST · строки 436–440

```
439 Вызывает SetEngineFrame(FMath::Max<uint64>(GetCurrentEngineFrame()-1, GetMinEngineFrame()))
```

<a id="sym-700984"></a>

## SNPWindow::CanPrevEngineFrame

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 441 · function

```
bool SNPWindow::CanPrevEngineFrame() const
```

AST · строки 441–444

```
443 Возвращает (GetCurrentEngineFrame() > GetMinEngineFrame())
```

<a id="sym-700985"></a>

## SNPWindow::FirstEngineFrame

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 446 · function

```
void SNPWindow::FirstEngineFrame()
```

AST · строки 446–450

```
448 Вызывает SetEngineFrame(GetMinEngineFrame())
449 Вызывает SetAutoScrollDirty()
```

<a id="sym-700986"></a>

## SNPWindow::CanFirstEngineFrame

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 451 · function

```
bool SNPWindow::CanFirstEngineFrame() const
```

AST · строки 451–454

```
453 Возвращает (GetCurrentEngineFrame() > GetMinEngineFrame())
```

<a id="sym-700987"></a>

## SNPWindow::LastEngineFrame

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 456 · function

```
void SNPWindow::LastEngineFrame()
```

AST · строки 456–460

```
458 Вызывает SetEngineFrame(0)
459 Вызывает SetAutoScrollSimulationFrames(true)
```

<a id="sym-700988"></a>

## SNPWindow::CanLastEngineFrame

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 461 · function

```
bool SNPWindow::CanLastEngineFrame() const
```

AST · строки 461–464

```
463 Возвращает (GetCurrentEngineFrame() < GetMaxEngineFrame())
```

<a id="sym-700989"></a>

## SNPWindow::NotifySimContentClicked

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 466 · function

```
void SNPWindow::NotifySimContentClicked(const FSimContentsView & Content)
```

AST · строки 466–473

```
468 Записывает в SelectedContent значение Content
469 Если (SimFrameContents.IsValid())
471   Вызывает SimFrameContents->NotifyContentClicked(SelectedContent)
```

<a id="sym-700990"></a>

## SNPWindow::JumpPreviousViewedEngineFrame

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 475 · function

```
void SNPWindow::JumpPreviousViewedEngineFrame()
```

AST · строки 475–482

```
477 Записывает в EngineFrameHistoryIndex значение FMath::Max(0, EngineFrameHistoryIndex - 1)
479 Записывает в Filter.MaxEngineFrame значение MaxEngineFrameHistory[EngineFrameHistoryIndex]
480 Вызывает PopulateFilteredDataView()
481 Вызывает SetAutoScrollSimulationFrames(true)
```

<a id="sym-700991"></a>

## SNPWindow::JumpNextViewedEngineFrame

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 484 · function

```
void SNPWindow::JumpNextViewedEngineFrame()
```

AST · строки 484–491

```
486 Записывает в EngineFrameHistoryIndex значение FMath::Min(MaxEngineFrameHistory.Num()-1, EngineFrameHistoryIndex + 1)
488 Записывает в Filter.MaxEngineFrame значение MaxEngineFrameHistory[EngineFrameHistoryIndex]
489 Вызывает PopulateFilteredDataView()
490 Вызывает SetAutoScrollSimulationFrames(true)
```

<a id="sym-700992"></a>

## SNPWindow::SearchUserData

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 493 · function

```
void SNPWindow::SearchUserData(const FText & InFilterText)
```

AST · строки 493–499

```
495 Если (FrameView.IsValid())
497   Вызывает FrameView->SearchUserData(InFilterText)
```

<a id="sym-700993"></a>

## SNPWindow::PopulateFilteredDataView

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 501 · function

```
void SNPWindow::PopulateFilteredDataView()
```

AST · строки 501–618

```
503 Вызывает FilteredDataCollection.Simulations.Reset()
504 Записывает в FilteredDataCollection.FirstEngineFrame значение TNumericLimits<uint64>::Max()
505 Записывает в FilteredDataCollection.LastEngineFrame значение 0
507 Записывает в UnfilteredDataView.FirstEngineFrame значение TNumericLimits<uint64>::Max()
508 Записывает в UnfilteredDataView.LastEngineFrame значение 0
510 Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> Session = InsightsModule->GetAnalysisSession();
511 Если (Session.IsValid())
513   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session.Get());
514   Объявляет — const INetworkPredictionProvider* NetworkPredictionProvider = ReadNetworkPredictionProvider(*Session.Get());
515   Если (NetworkPredictionProvider)
517     Объявляет — TArrayView<const TSharedRef<FSimulationData>> UnfilteredSimulationList = NetworkPredictionProvider->ReadSimulationData();
518     Если (UnfilteredSimulationList.Num() == 0)
520       Завершает вызов без значения
523     Объявляет — TArray<TSharedPtr<const FSimulationData>> FilteredSimulationList;
524     Вызывает FilteredSimulationList.Reserve(UnfilteredSimulationList.Num())
527     Перебор — for (auto& SharedRef : UnfilteredSimulationList)
529       Объявляет — const int32 PIESession = SharedRef->ConstData.ID.PIESession;
530       Если (!PIESessionOptions.FindByPredicate([PIESession](const TSharedPtr<int32>& SharedPtr) { return *SharedPtr == PIESession; }))
532         Вызывает PIESessionOptions.Add(MakeShareable(new int32(PIESession)))
533         Вызывает SetEngineFrame(0, true)
534         Записывает в SelectedPIESession значение PIESession
535         Вызывает SetAutoScrollSimulationFrames(true)
540     Вызывает check(PIESessionOptions.Num() > 0)
541     Объявляет — const uint64 FilteredPieSession = SelectedPIESession == -1 ? *PIESessionOptions.Last() : SelectedPIESession;
544     Перебор — for (auto& SharedRef : UnfilteredSimulationList)
546       Если (SharedRef->ConstData.ID.SimID <= 0)
549         Переходит к следующей итерации — continue;
554       Если (FilteredPieSession != SharedRef->ConstData.ID.PIESession)
556         Переходит к следующей итерации — continue;
559       Вызывает FilteredSimulationList.Add(SharedRef)
563     Перебор — for (auto& SharedPtr : FilteredSimulationList)
565       Объявляет — const FSimulationData* SimData = SharedPtr.Get();
566       Если (!ensure(SimData))
568         Переходит к следующей итерации — continue;
571       Объявляет — uint64 SimMinEngineFrame = TNumericLimits<uint64>::Max();
572       Объявляет — uint64 SimMaxEngineFrame = 0;
574       Если (SimData->Ticks.Num() > 0)
576         Записывает в SimMinEngineFrame значение FMath::Min<uint64>(SimMinEngineFrame, SimData->Ticks[0].EngineFrame)
577         Записывает в SimMaxEngineFrame значение FMath::Max<uint64>(SimMinEngineFrame, SimData->Ticks[SimData->Ticks.Num()-1].EngineFrame)
580       Если (SimData->NetRecv.Num() > 0)
582         Записывает в SimMinEngineFrame значение FMath::Min<uint64>(SimMinEngineFrame, SimData->NetRecv[0].EngineFrame)
583         Записывает в SimMaxEngineFrame значение FMath::Max<uint64>(SimMinEngineFrame, SimData->NetRecv[SimData->NetRecv.Num()-1].EngineFrame)
586       Если (SimMaxEngineFrame < SimMinEngineFrame)
588         Переходит к следующей итерации — continue;
591       Записывает в UnfilteredDataView.FirstEngineFrame значение FMath::Min(UnfilteredDataView.FirstEngineFrame, SimMinEngineFrame)
592       Записывает в UnfilteredDataView.LastEngineFrame значение FMath::Max(UnfilteredDataView.LastEngineFrame, SimMaxEngineFrame)
594       Если (SimMaxEngineFrame < Filter.MinEngineFrame)
596         Переходит к следующей итерации — continue;
599       Если (Filter.MaxEngineFrame != 0 && SimMinEngineFrame > Filter.MaxEngineFrame)
601         Переходит к следующей итерации — continue;
605       Объявляет — const uint64 FirstFilteredFrame = FMath::Max(SimMinEngineFrame, Filter.MinEngineFrame);
606       Объявляет — const uint64 LastFilteredFrame = Filter.MaxEngineFrame == 0 ? SimMaxEngineFrame : FMath::Min(SimMaxEngineFrame, Filter.MaxEngineFrame);
608       Записывает в FilteredDataCollection.FirstEngineFrame значение FMath::Min(FilteredDataCollection.FirstEngineFrame, FirstFilteredFrame)
609       Записывает в FilteredDataCollection.LastEngineFrame значение FMath::Max(FilteredDataCollection.LastEngineFrame, LastFilteredFrame)
611       Вызывает FilteredDataCollection.Simulations.Emplace(SimData->MakeRestrictedView(Filter.MinEngineFrame, FilteredDataCollection.LastEngineFrame))
617 Вызывает OnFilteredDataCollectionChange.Broadcast(FilteredDataCollection)
```

<a id="sym-700994"></a>

## SNPWindow::PopulateFilteredDataView::__anona8aec9a00102

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 530 · function

```
SNPWindow::PopulateFilteredDataView::__anona8aec9a00102(const TSharedPtr<int32>& SharedPtr)
```

Лямбда AST · строки 530–530

```
530 Захват лямбды — [PIESession]
530 Возвращает *SharedPtr == PIESession
```

<a id="sym-700995"></a>

## SNPWindow::OnGetOptionsMenu

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 620 · function

```
void SNPWindow::OnGetOptionsMenu(FMenuBuilder & Builder)
```

AST · строки 620–626

```
622 Если (FrameView.IsValid())
624   Вызывает FrameView->OnGetOptionsMenu(Builder)
```

<a id="sym-700996"></a>

## SNPWindow::PIESessionComboBox_GetSelectionText

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 628 · function

```
FText SNPWindow::PIESessionComboBox_GetSelectionText() const
```

AST с фрагментами · строки 628–637

```
630 Объявляет — uint64 ActualSession = SelectedPIESession;
631 Если (SelectedPIESession == -1 && PIESessionOptions.Num() > 0)
633   Записывает в ActualSession значение *PIESessionOptions.Last()
636 Возвращает FText::FromString( FString::Printf(TEXT("PIE Session: %" UINT64_FMT), ActualSession) )
```

<a id="sym-700997"></a>

## SNPWindow::PIESessionComboBox_OnSelectionChanged

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 639 · function

```
void SNPWindow::PIESessionComboBox_OnSelectionChanged(TSharedPtr<int32> NewPIEMode,ESelectInfo::Type SelectInfo)
```

AST · строки 639–647

```
641 Если (NewPIEMode.IsValid())
643   Записывает в SelectedPIESession значение *NewPIEMode
644   Вызывает PopulateFilteredDataView()
645   Вызывает SetEngineFrame(UnfilteredDataView.LastEngineFrame, true)
```

<a id="sym-700998"></a>

## SNPWindow::PIESessionComboBox_OnGenerateWidget

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.cpp, строка 649 · function

```
TSharedRef<SWidget> SNPWindow::PIESessionComboBox_OnGenerateWidget(TSharedPtr<int32> InPIEMode) const
```

AST · строки 649–653

```
651 Возвращает SNew(STextBlock) .Text(FText::FromString(LexToString(*InPIEMode)))
```

<a id="sym-700999"></a>

## SNPWindow::SNPWindow

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.h, строка 110 · prototype

```
SNPWindow::SNPWindow()
```

[Разбор связанной реализации](symbols-0701.md#sym-700960)

<a id="sym-701000"></a>

## SNPWindow::~SNPWindow

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/Private/UI/SNPWindow.h, строка 111 · prototype

```
SNPWindow::~SNPWindow()
```

[Разбор связанной реализации](symbols-0701.md#sym-700961)

