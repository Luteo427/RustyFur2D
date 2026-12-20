# Записи 106001–107000

[По модулям](README.md) · [Предыдущий том](symbols-0106.md) · [Следующий том](symbols-0108.md)

<a id="sym-106001"></a>

## UE::Cameras::FDrivenControlRotationHelperService::RemoveMonitoredContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/DrivenControlRotationCameraNode.cpp, строка 94 · function

```
void UE::Cameras::FDrivenControlRotationHelperService::RemoveMonitoredContext(TSharedPtr<const FCameraEvaluationContext> InContext)
```

AST · строки 94–104

```
96 Если (FMonitoredContext* ExistingEntry = MonitoredContexts.Find(InContext))
98   Операция — --ExistingEntry->MonitoringRequests
99   Если (ExistingEntry->MonitoringRequests == 0)
101     Вызывает MonitoredContexts.Remove(InContext)
```

<a id="sym-106002"></a>

## UE::Cameras::FDrivenControlRotationHelperService::GetCachedControlRotation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/DrivenControlRotationCameraNode.cpp, строка 106 · function

```
FRotator3d UE::Cameras::FDrivenControlRotationHelperService::GetCachedControlRotation(TSharedPtr<const FCameraEvaluationContext> InContext) const
```

AST · строки 106–113

```
108 Если (const FMonitoredContext* ExistingEntry = MonitoredContexts.Find(InContext))
110   Возвращает ExistingEntry->CachedControlRotation
112 Возвращает FRotator3d::ZeroRotator
```

<a id="sym-106003"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/DrivenControlRotationCameraNode.cpp, строка 118 · function

```
,FDrivenControlRotationHelperDebugBlock UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(TArray<FString>,ContextNames)
```

Границы Ctags · строки 118–136

```
127 Объявляет — FDrivenControlRotationHelperDebugBlock& DebugBlock = Builder.AttachDebugBlock<FDrivenControlRotationHelperDebugBlock>();
128 Перебор — for (const FMonitoredContexts::ElementType& Pair : MonitoredContexts)
130   Объявляет — TSharedPtr<const FCameraEvaluationContext> Context = Pair.Key;
131   Объявляет — const FMonitoredContext& MonitoredContext = Pair.Value;
132   Вызывает DebugBlock.ContextNames.Add(GetNameSafe(Context->GetOwner()))
133   Вызывает DebugBlock.CachedControlRotations.Add(MonitoredContext.CachedControlRotation)
134   Вызывает DebugBlock.MonitoringRequests.Add(MonitoredContext.MonitoringRequests)
```

<a id="sym-106004"></a>

## UE::Cameras::FDrivenControlRotationHelperDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/DrivenControlRotationCameraNode.cpp, строка 138 · function

```
void UE::Cameras::FDrivenControlRotationHelperDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 138–152

```
140 Объявляет — const int32 Num = FMath::Min(ContextNames.Num(), FMath::Min(CachedControlRotations.Num(), MonitoringRequests.Num()));
141 Вызывает Renderer.AddText(TEXT("%d monitored contexts"), Num)
142 Вызывает Renderer.AddIndent()
144 Цикл — for (int32 Index = 0; Index < Num; ++Index)
146   Вызывает Renderer.AddText( TEXT("{cam_notice}'%s'{cam_passive} (%d requests){cam_defualt} : %s\n"), *ContextNames[Index], MonitoringRequests[Index], *CachedControlRotations[Index].ToString())
151 Вызывает Renderer.RemoveIndent()
```

<a id="sym-106005"></a>

## UE::Cameras::FDrivenControlRotationCameraNodeEvaluator::FDrivenControlRotationCameraNodeEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/DrivenControlRotationCameraNode.cpp, строка 162 · prototype

```
UE::Cameras::FDrivenControlRotationCameraNodeEvaluator::FDrivenControlRotationCameraNodeEvaluator()
```

Реализация для этой записи пока не установлена.

<a id="sym-106006"></a>

## UE::Cameras::FDrivenControlRotationCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/DrivenControlRotationCameraNode.cpp, строка 167 · prototype

```
void UE::Cameras::FDrivenControlRotationCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106014)

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-106007"></a>

## UE::Cameras::FDrivenControlRotationCameraNodeEvaluator::OnTeardown

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/DrivenControlRotationCameraNode.cpp, строка 168 · prototype

```
void UE::Cameras::FDrivenControlRotationCameraNodeEvaluator::OnTeardown(const FCameraNodeEvaluatorTeardownParams & Params)
```

[Разбор связанной реализации](symbols-0107.md#sym-106015)

<a id="sym-106008"></a>

## UE::Cameras::FDrivenControlRotationCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/DrivenControlRotationCameraNode.cpp, строка 169 · prototype

```
void UE::Cameras::FDrivenControlRotationCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106016)

<a id="sym-106009"></a>

## UE::Cameras::FDrivenControlRotationCameraNodeEvaluator::OnExecuteOperation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/DrivenControlRotationCameraNode.cpp, строка 170 · prototype

```
void UE::Cameras::FDrivenControlRotationCameraNodeEvaluator::OnExecuteOperation(const FCameraOperationParams & Params,FCameraOperation & Operation)
```

[Разбор связанной реализации](symbols-0107.md#sym-106017)

<a id="sym-106010"></a>

## UE::Cameras::FDrivenControlRotationCameraNodeEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/DrivenControlRotationCameraNode.cpp, строка 171 · prototype

```
void UE::Cameras::FDrivenControlRotationCameraNodeEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0107.md#sym-106019)

<a id="sym-106011"></a>

## UE::Cameras::FDrivenControlRotationCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/DrivenControlRotationCameraNode.cpp, строка 174 · prototype

```
void UE::Cameras::FDrivenControlRotationCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-106012"></a>

## UE::Cameras::FDrivenControlRotationCameraNodeEvaluator::LimitControlRotation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/DrivenControlRotationCameraNode.cpp, строка 179 · prototype

```
void UE::Cameras::FDrivenControlRotationCameraNodeEvaluator::LimitControlRotation(APlayerController * PlayerController,FRotator3d & InOutControlRotation)
```

[Разбор связанной реализации](symbols-0107.md#sym-106018)

<a id="sym-106013"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/DrivenControlRotationCameraNode.cpp, строка 194 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FDrivenControlRotationCameraNodeEvaluator)
```

Передаёт управление SetNodeEvaluatorFlags с аргументами ECameraNodeEvaluatorFlags::NeedsSerialize | ECameraNodeEvaluatorFlags::SupportsOperations. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 194–199

```
198 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::NeedsSerialize | ECameraNodeEvaluatorFlags::SupportsOperations)
```

<a id="sym-106014"></a>

## UE::Cameras::FDrivenControlRotationCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/DrivenControlRotationCameraNode.cpp, строка 201 · function

```
void UE::Cameras::FDrivenControlRotationCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 201–207

```
203 Записывает в bLastWasActiveCameraRig значение true
205 Записывает в HelperService значение Params.Evaluator->FindOrRegisterEvaluationService<FDrivenControlRotationHelperService>()
206 Вызывает HelperService->AddMonitoredContext(Params.EvaluationContext)
```

<a id="sym-106015"></a>

## UE::Cameras::FDrivenControlRotationCameraNodeEvaluator::OnTeardown

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/DrivenControlRotationCameraNode.cpp, строка 209 · function

```
void UE::Cameras::FDrivenControlRotationCameraNodeEvaluator::OnTeardown(const FCameraNodeEvaluatorTeardownParams & Params)
```

AST · строки 209–215

```
211 Если (HelperService)
213   Вызывает HelperService->RemoveMonitoredContext(Params.EvaluationContext)
```

<a id="sym-106016"></a>

## UE::Cameras::FDrivenControlRotationCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/DrivenControlRotationCameraNode.cpp, строка 217 · function

```
void UE::Cameras::FDrivenControlRotationCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 217–261

```
219 Если (APlayerController* PlayerController = Params.EvaluationContext->GetPlayerController())
221   Объявляет — const FRotator3d ControlRotation = PlayerController->GetControlRotation();
223   Если (Params.bIsActiveCameraRig && !bIsLockedThisFrame)
226     Записывает в InputValue значение FVector2d(ControlRotation.Yaw, ControlRotation.Pitch)
228   Иначе
228     Если (!Params.bIsActiveCameraRig && !bIsLockedThisFrame)
240       Объявляет — const FRotator3d CachedControlRotation = HelperService->GetCachedControlRotation(Params.EvaluationContext);
241       Объявляет — FRotator3d DeltaRotation((CachedControlRotation - LastControlRotation).GetNormalized());
242       Объявляет — FRotator3d LocalControlRotation(InputValue.Y + DeltaRotation.Pitch, InputValue.X + DeltaRotation.Yaw, 0.0);
245       Вызывает LimitControlRotation(PlayerController, LocalControlRotation)
247       Записывает в InputValue.X значение LocalControlRotation.Yaw
248       Записывает в InputValue.Y значение LocalControlRotation.Pitch
250       Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
251         Записывает в LastDeltaControlRotation значение DeltaRotation
255   Записывает в LastControlRotation значение ControlRotation
258 Записывает в bLastWasActiveCameraRig значение Params.bIsActiveCameraRig
260 Записывает в bIsLockedThisFrame значение false
```

<a id="sym-106017"></a>

## UE::Cameras::FDrivenControlRotationCameraNodeEvaluator::OnExecuteOperation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/DrivenControlRotationCameraNode.cpp, строка 263 · function

```
void UE::Cameras::FDrivenControlRotationCameraNodeEvaluator::OnExecuteOperation(const FCameraOperationParams & Params,FCameraOperation & Operation)
```

AST · строки 263–307

```
265 Если (FYawPitchCameraOperation* YawPitchOp = Operation.CastOperation<FYawPitchCameraOperation>())
267   Если (APlayerController* PlayerController = Params.EvaluationContext->GetPlayerController())
272     Если (bLastWasActiveCameraRig)
274       Объявляет — FRotator3d ControlRotation = PlayerController->GetControlRotation();
277       Записывает в ControlRotation.Yaw значение FRotator3d::ClampAxis(YawPitchOp->Yaw.Apply(ControlRotation.Yaw))
278       Записывает в ControlRotation.Pitch значение FRotator3d::NormalizeAxis(YawPitchOp->Pitch.Apply(ControlRotation.Pitch))
280       Вызывает LimitControlRotation(PlayerController, ControlRotation)
282       Вызывает PlayerController->SetControlRotation(ControlRotation)
284       Записывает в InputValue значение FVector2d(ControlRotation.Yaw, ControlRotation.Pitch)
286     Иначе
288       Записывает в InputValue.X значение YawPitchOp->Yaw.Apply(InputValue.X)
289       Записывает в InputValue.Y значение YawPitchOp->Pitch.Apply(InputValue.Y)
293 Иначе
293   Если (FLockUserInputCameraOperation* LockOp = Operation.CastOperation<FLockUserInputCameraOperation>())
297     Объявляет — APlayerController* PlayerController = Params.EvaluationContext->GetPlayerController();
298     Если (LockOp->bLockThisFrame && bLastWasActiveCameraRig && PlayerController)
300       Объявляет — FRotator3d LockedControlRotation(InputValue.Y, InputValue.X, 0);
301       Вызывает LimitControlRotation(PlayerController, LockedControlRotation)
302       Вызывает PlayerController->SetControlRotation(LockedControlRotation)
305     Записывает в bIsLockedThisFrame значение LockOp->bLockThisFrame
```

<a id="sym-106018"></a>

## UE::Cameras::FDrivenControlRotationCameraNodeEvaluator::LimitControlRotation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/DrivenControlRotationCameraNode.cpp, строка 309 · function

```
void UE::Cameras::FDrivenControlRotationCameraNodeEvaluator::LimitControlRotation(APlayerController * PlayerController,FRotator3d & InOutControlRotation)
```

AST · строки 309–318

```
312 Если (APlayerCameraManager* CameraManager = PlayerController->PlayerCameraManager)
314   Вызывает CameraManager->LimitViewPitch(InOutControlRotation, CameraManager->ViewPitchMin, CameraManager->ViewPitchMax)
315   Вызывает CameraManager->LimitViewYaw(InOutControlRotation, CameraManager->ViewYawMin, CameraManager->ViewYawMax)
316   Вызывает CameraManager->LimitViewRoll(InOutControlRotation, CameraManager->ViewRollMin, CameraManager->ViewRollMax)
```

<a id="sym-106019"></a>

## UE::Cameras::FDrivenControlRotationCameraNodeEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/DrivenControlRotationCameraNode.cpp, строка 320 · function

```
void UE::Cameras::FDrivenControlRotationCameraNodeEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

AST · строки 320–327

```
322 Вызывает Super::OnSerialize(Params, Ar)
324 Операция — Ar << LastControlRotation
325 Операция — Ar << bLastWasActiveCameraRig
326 Операция — Ar << bIsLockedThisFrame
```

<a id="sym-106020"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/DrivenControlRotationCameraNode.cpp, строка 332 · function

```
,FDrivenControlRotationDebugBlock UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(FVector2d,InputValue)
```

Границы Ctags · строки 332–345

```
341 Объявляет — FDrivenControlRotationDebugBlock& DebugBlock = Builder.AttachDebugBlock<FDrivenControlRotationDebugBlock>();
342 Записывает в DebugBlock.InputValue значение InputValue
343 Записывает в DebugBlock.LastDeltaControlRotation значение LastDeltaControlRotation
344 Записывает в DebugBlock.bLastWasActiveCameraRig значение bLastWasActiveCameraRig
```

<a id="sym-106021"></a>

## UE::Cameras::FDrivenControlRotationDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/DrivenControlRotationCameraNode.cpp, строка 347 · function

```
void UE::Cameras::FDrivenControlRotationDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 347–359

```
349 Если (bLastWasActiveCameraRig)
351   Вызывает Renderer.AddText(TEXT("[Active] yaw: %.3f pitch: %.3f"), InputValue.X, InputValue.Y)
353 Иначе
355   Вызывает Renderer.AddText( TEXT("[Driven] yaw: %.3f pitch: %.3f (delta yaw: %.3f pitch: %.3f)"), InputValue.X, InputValue.Y, LastDeltaControlRotation.Yaw, LastDeltaControlRotation.Pitch)
```

<a id="sym-106022"></a>

## UDrivenControlRotationCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/DrivenControlRotationCameraNode.cpp, строка 365 · function

```
FCameraNodeEvaluatorPtr UDrivenControlRotationCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 365–369

```
367 Объявляет — using namespace UE::Cameras;
368 Возвращает Builder.BuildEvaluator<FDrivenControlRotationCameraNodeEvaluator>()
```

<a id="sym-106023"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/Input1DCameraNode.cpp, строка 10 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FInput1DCameraNodeEvaluator)
```

Границы Ctags · строки 10–15

```
14 Операция — Ar << InputValue
```

<a id="sym-106024"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/Input2DCameraNode.cpp, строка 10 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FInput2DCameraNodeEvaluator)
```

Границы Ctags · строки 10–15

```
14 Операция — Ar << InputValue
```

<a id="sym-106025"></a>

## UE::Cameras::FInputAccumulator2DCameraNodeEvaluator::FInputAccumulator2DCameraNodeEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/InputAccumulator2DCameraNode.cpp, строка 20 · prototype

```
UE::Cameras::FInputAccumulator2DCameraNodeEvaluator::FInputAccumulator2DCameraNodeEvaluator()
```

Реализация для этой записи пока не установлена.

<a id="sym-106026"></a>

## UE::Cameras::FInputAccumulator2DCameraNodeEvaluator::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/InputAccumulator2DCameraNode.cpp, строка 25 · prototype

```
void UE::Cameras::FInputAccumulator2DCameraNodeEvaluator::OnBuild(const FCameraNodeEvaluatorBuildParams & Params)
```

[Разбор связанной реализации](symbols-0107.md#sym-106030)

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-106027"></a>

## UE::Cameras::FInputAccumulator2DCameraNodeEvaluator::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/InputAccumulator2DCameraNode.cpp, строка 26 · prototype

```
FCameraNodeEvaluatorChildrenView UE::Cameras::FInputAccumulator2DCameraNodeEvaluator::OnGetChildren()
```

[Разбор связанной реализации](symbols-0107.md#sym-106031)

<a id="sym-106028"></a>

## UE::Cameras::FInputAccumulator2DCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/InputAccumulator2DCameraNode.cpp, строка 27 · prototype

```
void UE::Cameras::FInputAccumulator2DCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106032)

<a id="sym-106029"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/InputAccumulator2DCameraNode.cpp, строка 34 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FInputAccumulator2DCameraNodeEvaluator)
```

Выполняет присваивание bIsAccumulated из true. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 34–39

```
38 Записывает в bIsAccumulated значение true
```

<a id="sym-106030"></a>

## UE::Cameras::FInputAccumulator2DCameraNodeEvaluator::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/InputAccumulator2DCameraNode.cpp, строка 41 · function

```
void UE::Cameras::FInputAccumulator2DCameraNodeEvaluator::OnBuild(const FCameraNodeEvaluatorBuildParams & Params)
```

AST · строки 41–47

```
43 Вызывает Super::OnBuild(Params)
45 Объявляет — const UInputAccumulator2DCameraNode* AccumulatorNode = GetCameraNodeAs<UInputAccumulator2DCameraNode>();
46 Записывает в InputSlotEvaluator значение Params.BuildEvaluatorAs<FInput2DCameraNodeEvaluator>(AccumulatorNode->InputSlot)
```

<a id="sym-106031"></a>

## UE::Cameras::FInputAccumulator2DCameraNodeEvaluator::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/InputAccumulator2DCameraNode.cpp, строка 49 · function

```
FCameraNodeEvaluatorChildrenView UE::Cameras::FInputAccumulator2DCameraNodeEvaluator::OnGetChildren()
```

AST · строки 49–52

```
51 Возвращает FCameraNodeEvaluatorChildrenView{ InputSlotEvaluator }
```

<a id="sym-106032"></a>

## UE::Cameras::FInputAccumulator2DCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/InputAccumulator2DCameraNode.cpp, строка 54 · function

```
void UE::Cameras::FInputAccumulator2DCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 54–63

```
56 Если (InputSlotEvaluator)
58   Вызывает InputSlotEvaluator->Run(Params, OutResult)
59   Записывает в DeltaInputValue значение InputSlotEvaluator->GetInputValue()
62 Вызывает Super::OnRun(Params, OutResult)
```

<a id="sym-106033"></a>

## UInputAccumulator2DCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/InputAccumulator2DCameraNode.cpp, строка 67 · function

```
FCameraNodeEvaluatorPtr UInputAccumulator2DCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 67–71

```
69 Объявляет — using namespace UE::Cameras;
70 Возвращает Builder.BuildEvaluator<FInputAccumulator2DCameraNodeEvaluator>()
```

<a id="sym-106034"></a>

## UE::Cameras::FInputAxisBinding2DCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/InputAxisBinding2DCameraNode.cpp, строка 22 · prototype

```
void UE::Cameras::FInputAxisBinding2DCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-106035"></a>

## UE::Cameras::FInputAxisBinding2DCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/InputAxisBinding2DCameraNode.cpp, строка 23 · prototype

```
void UE::Cameras::FInputAxisBinding2DCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106037)

<a id="sym-106036"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/InputAxisBinding2DCameraNode.cpp, строка 33 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FInputAxisBinding2DCameraNodeEvaluator)
```

Границы Ctags · строки 33–45

```
37 Объявляет — const UInputAxisBinding2DCameraNode* AxisBindingNode = GetCameraNodeAs<UInputAxisBinding2DCameraNode>();
39 Вызывает MultiplierReader.Initialize(AxisBindingNode->Multiplier)
41 Записывает в InputComponent значение FInputAxisBindingHelpers::FindInputComponent(Params)
42 Вызывает FInputAxisBindingHelpers::BindActionValues(Params, AxisBindingNode, InputComponent, AxisBindingNode->AxisActions, AxisValueBindings)
44 Вызывает Super::OnInitialize(Params, OutResult)
```

<a id="sym-106037"></a>

## UE::Cameras::FInputAxisBinding2DCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/InputAxisBinding2DCameraNode.cpp, строка 47 · function

```
void UE::Cameras::FInputAxisBinding2DCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 47–55

```
49 Объявляет — const FVector2d Multiplier = MultiplierReader.Get(OutResult.VariableTable);
51 Объявляет — const FVector2d HighestValue = FInputAxisBindingHelpers::GetHighestValue(AxisValueBindings);
52 Записывает в DeltaInputValue значение FVector2d(HighestValue.X * Multiplier.X, HighestValue.Y * Multiplier.Y)
54 Вызывает Super::OnRun(Params, OutResult)
```

<a id="sym-106038"></a>

## UInputAxisBinding2DCameraNode::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/InputAxisBinding2DCameraNode.cpp, строка 59 · function

```
void UInputAxisBinding2DCameraNode::PostLoad()
```

AST · строки 59–68

```
61 Если (!InputSlotParameters_DEPRECATED.bIsAccumulated)
63   Записывает в InputSlotParameters_DEPRECATED.bIsAccumulated значение true
64   Записывает в bIsAccumulated значение false
67 Вызывает Super::PostLoad()
```

<a id="sym-106039"></a>

## UInputAxisBinding2DCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/InputAxisBinding2DCameraNode.cpp, строка 70 · function

```
FCameraNodeEvaluatorPtr UInputAxisBinding2DCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 70–74

```
72 Объявляет — using namespace UE::Cameras;
73 Возвращает Builder.BuildEvaluator<FInputAxisBinding2DCameraNodeEvaluator>()
```

<a id="sym-106040"></a>

## UE::Cameras::FInputAxisBindingHelpers::FindInputComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/InputAxisBindingHelpers.cpp, строка 15 · function

```
UEnhancedInputComponent * UE::Cameras::FInputAxisBindingHelpers::FindInputComponent(const UE::Cameras::FCameraNodeEvaluatorInitializeParams & Params)
```

AST · строки 15–30

```
17 Объявляет — UObject* ContextOwner = Params.EvaluationContext->GetOwner();
18 Если (ContextOwner)
20   Если (AActor* ContextOwnerActor = Cast<AActor>(ContextOwner))
22     Возвращает Cast<UEnhancedInputComponent>(ContextOwnerActor->InputComponent)
24   Иначе
24     Если (AActor* OuterActor = ContextOwner->GetTypedOuter<AActor>())
26       Возвращает Cast<UEnhancedInputComponent>(OuterActor->InputComponent)
29 Возвращает nullptr
```

<a id="sym-106041"></a>

## UE::Cameras::FInputAxisBindingHelpers::BindActionValues

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/InputAxisBindingHelpers.cpp, строка 32 · function

```
void UE::Cameras::FInputAxisBindingHelpers::BindActionValues(const UE::Cameras::FCameraNodeEvaluatorInitializeParams & Params,const UCameraNode * CameraNode,UEnhancedInputComponent * InputComponent,const TArray<TObjectPtr<UInputAction>> & AxisActions,TArray<FEnhancedInputActionValueBinding * > & OutAxisValueBindings)
```

AST · строки 32–56

```
39 Объявляет — UObject* ContextOwner = Params.EvaluationContext->GetOwner();
41 Если (InputComponent)
43   Перебор — for (TObjectPtr<UInputAction> AxisAction : AxisActions)
45     Объявляет — FEnhancedInputActionValueBinding* AxisValueBinding = &InputComponent->BindActionValue(AxisAction);
46     Вызывает OutAxisValueBindings.Add(AxisValueBinding)
49 Иначе
49   Если (Params.Evaluator->GetRole() == ECameraSystemEvaluatorRole::Game)
51     Вызывает UE_LOGF(LogCameraSystem, Error, "No input component found on context owner '%ls' for node '%ls' in '%ls'.", *GetNameSafe(ContextOwner), *GetNameSafe(CameraNode), *GetNameSafe(CameraNode ? CameraNode->GetOutermost() : nullptr))
```

<a id="sym-106042"></a>

## UE::Cameras::FInputAxisBindingHelpers::GetHighestValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/InputAxisBindingHelpers.cpp, строка 58 · function

```
FVector2d UE::Cameras::FInputAxisBindingHelpers::GetHighestValue(const TArray<FEnhancedInputActionValueBinding * > & AxisValueBindings)
```

AST · строки 58–79

```
60 Объявляет — FVector2d HighestValue(FVector2d::ZeroVector);
61 Объявляет — double HighestSquaredLenth = 0.f;
63 Перебор — for (FEnhancedInputActionValueBinding* AxisValueBinding : AxisValueBindings)
65   Если (!AxisValueBinding)
67     Переходит к следующей итерации — continue;
70   Объявляет — const FVector2d Value = AxisValueBinding->GetValue().Get<FVector2D>();
71   Объявляет — const double ValueSquaredLength = Value.SquaredLength();
72   Если (ValueSquaredLength > HighestSquaredLenth)
74     Записывает в HighestValue значение Value
78 Возвращает HighestValue
```

<a id="sym-106043"></a>

## UE::Cameras::FInputAxisBindingHelpers::FindInputComponent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/InputAxisBindingHelpers.h, строка 24 · prototype

```
UE_API UEnhancedInputComponent * UE::Cameras::FInputAxisBindingHelpers::FindInputComponent(const UE::Cameras::FCameraNodeEvaluatorInitializeParams & Params)
```

[Разбор связанной реализации](symbols-0107.md#sym-106040)

<a id="sym-106044"></a>

## UE::Cameras::FInputAxisBindingHelpers::BindActionValues

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/InputAxisBindingHelpers.h, строка 26 · prototype

```
UE_API void UE::Cameras::FInputAxisBindingHelpers::BindActionValues(const UE::Cameras::FCameraNodeEvaluatorInitializeParams & Params,const UCameraNode * CameraNode,UEnhancedInputComponent * InputComponent,const TArray<TObjectPtr<UInputAction>> & AxisActions,TArray<FEnhancedInputActionValueBinding * > & OutAxisValueBindings)
```

[Разбор связанной реализации](symbols-0107.md#sym-106041)

<a id="sym-106045"></a>

## UE::Cameras::FInputAxisBindingHelpers::GetHighestValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/InputAxisBindingHelpers.h, строка 33 · prototype

```
UE_API FVector2d UE::Cameras::FInputAxisBindingHelpers::GetHighestValue(const TArray<FEnhancedInputActionValueBinding * > & AxisValueBindings)
```

[Разбор связанной реализации](symbols-0107.md#sym-106042)

<a id="sym-106046"></a>

## UE::Cameras::FRawInputAxisBinding2DCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/RawInputAxisBinding2DCameraNode.cpp, строка 22 · prototype

```
void UE::Cameras::FRawInputAxisBinding2DCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-106047"></a>

## UE::Cameras::FRawInputAxisBinding2DCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/RawInputAxisBinding2DCameraNode.cpp, строка 23 · prototype

```
void UE::Cameras::FRawInputAxisBinding2DCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106049)

<a id="sym-106048"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/RawInputAxisBinding2DCameraNode.cpp, строка 33 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FRawInputAxisBinding2DCameraNodeEvaluator)
```

Границы Ctags · строки 33–45

```
37 Объявляет — const URawInputAxisBinding2DCameraNode* AxisBindingNode = GetCameraNodeAs<URawInputAxisBinding2DCameraNode>();
39 Вызывает MultiplierReader.Initialize(AxisBindingNode->Multiplier)
41 Записывает в InputComponent значение FInputAxisBindingHelpers::FindInputComponent(Params)
42 Вызывает FInputAxisBindingHelpers::BindActionValues(Params, AxisBindingNode, InputComponent, AxisBindingNode->AxisActions, AxisValueBindings)
44 Вызывает Super::OnInitialize(Params, OutResult)
```

<a id="sym-106049"></a>

## UE::Cameras::FRawInputAxisBinding2DCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/RawInputAxisBinding2DCameraNode.cpp, строка 47 · function

```
void UE::Cameras::FRawInputAxisBinding2DCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 47–55

```
49 Объявляет — const FVector2d Multiplier = MultiplierReader.Get(OutResult.VariableTable);
51 Объявляет — const FVector2d HighestValue = FInputAxisBindingHelpers::GetHighestValue(AxisValueBindings);
52 Записывает в InputValue значение FVector2d(HighestValue.X * Multiplier.X, HighestValue.Y * Multiplier.Y)
54 Вызывает Super::OnRun(Params, OutResult)
```

<a id="sym-106050"></a>

## URawInputAxisBinding2DCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Input/RawInputAxisBinding2DCameraNode.cpp, строка 59 · function

```
FCameraNodeEvaluatorPtr URawInputAxisBinding2DCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 59–63

```
61 Объявляет — using namespace UE::Cameras;
62 Возвращает Builder.BuildEvaluator<FRawInputAxisBinding2DCameraNodeEvaluator>()
```

<a id="sym-106051"></a>

## UE::Cameras::FCameraShakeCameraNodeEvaluator::FCameraShakeCameraNodeEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/CameraShakeCameraNode.cpp, строка 25 · prototype

```
UE::Cameras::FCameraShakeCameraNodeEvaluator::FCameraShakeCameraNodeEvaluator()
```

Реализация для этой записи пока не установлена.

<a id="sym-106052"></a>

## UE::Cameras::FCameraShakeCameraNodeEvaluator::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/CameraShakeCameraNode.cpp, строка 30 · prototype

```
FCameraNodeEvaluatorChildrenView UE::Cameras::FCameraShakeCameraNodeEvaluator::OnGetChildren()
```

[Разбор связанной реализации](symbols-0107.md#sym-106058)

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-106053"></a>

## UE::Cameras::FCameraShakeCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/CameraShakeCameraNode.cpp, строка 31 · prototype

```
void UE::Cameras::FCameraShakeCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106060)

<a id="sym-106054"></a>

## UE::Cameras::FCameraShakeCameraNodeEvaluator::OnUpdateParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/CameraShakeCameraNode.cpp, строка 32 · prototype

```
void UE::Cameras::FCameraShakeCameraNodeEvaluator::OnUpdateParameters(const FCameraBlendedParameterUpdateParams & Params,FCameraBlendedParameterUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106061)

<a id="sym-106055"></a>

## UE::Cameras::FCameraShakeCameraNodeEvaluator::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/CameraShakeCameraNode.cpp, строка 33 · prototype

```
void UE::Cameras::FCameraShakeCameraNodeEvaluator::OnBuild(const FCameraNodeEvaluatorBuildParams & Params)
```

[Разбор связанной реализации](symbols-0107.md#sym-106059)

<a id="sym-106056"></a>

## UE::Cameras::FCameraShakeCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/CameraShakeCameraNode.cpp, строка 34 · prototype

```
void UE::Cameras::FCameraShakeCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106062)

<a id="sym-106057"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/CameraShakeCameraNode.cpp, строка 45 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FCameraShakeCameraNodeEvaluator)
```

Передаёт управление SetNodeEvaluatorFlags с аргументами ECameraNodeEvaluatorFlags::NeedsParameterUpdate. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 45–50

```
49 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::NeedsParameterUpdate)
```

<a id="sym-106058"></a>

## UE::Cameras::FCameraShakeCameraNodeEvaluator::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/CameraShakeCameraNode.cpp, строка 52 · function

```
FCameraNodeEvaluatorChildrenView UE::Cameras::FCameraShakeCameraNodeEvaluator::OnGetChildren()
```

Возвращает результат FCameraNodeEvaluatorChildrenView с аргументами { CameraShakeRootEvaluator }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает FCameraNodeEvaluatorChildrenView({ CameraShakeRootEvaluator })
```

<a id="sym-106059"></a>

## UE::Cameras::FCameraShakeCameraNodeEvaluator::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/CameraShakeCameraNode.cpp, строка 57 · function

```
void UE::Cameras::FCameraShakeCameraNodeEvaluator::OnBuild(const FCameraNodeEvaluatorBuildParams & Params)
```

AST · строки 57–71

```
59 Объявляет — const UCameraShakeCameraNode* CameraShakeNode = GetCameraNodeAs<UCameraShakeCameraNode>();
60 Записывает в EvaluationMode значение CameraShakeNode->EvaluationMode
63 Если (CameraShakeNode->EvaluationMode == ECameraShakeEvaluationMode::Inline)
65   Объявляет — const UCameraShakeAsset* CameraShake = CameraShakeNode->CameraShakeReference.GetCameraShake();
66   Если (CameraShake && CameraShake->RootNode)
68     Записывает в CameraShakeRootEvaluator значение Params.BuildEvaluatorAs<FShakeCameraNodeEvaluator>(CameraShake->RootNode)
```

<a id="sym-106060"></a>

## UE::Cameras::FCameraShakeCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/CameraShakeCameraNode.cpp, строка 73 · function

```
void UE::Cameras::FCameraShakeCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 73–92

```
75 Объявляет — const UCameraShakeCameraNode* PrefabNode = GetCameraNodeAs<UCameraShakeCameraNode>();
80 Вызывает PrefabNode->CameraShakeReference.EnsureAllocationInfo(OutResult)
83 Вызывает PrefabNode->CameraShakeReference.ApplyParameterOverridesAndDefaults(OutResult)
87 Если (EvaluationMode == ECameraShakeEvaluationMode::VisualLayer)
89   Записывает в CameraShakeService значение Params.Evaluator->FindEvaluationService<FCameraShakeService>()
90   Вызывает ensure(CameraShakeService)
```

<a id="sym-106061"></a>

## UE::Cameras::FCameraShakeCameraNodeEvaluator::OnUpdateParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/CameraShakeCameraNode.cpp, строка 94 · function

```
void UE::Cameras::FCameraShakeCameraNodeEvaluator::OnUpdateParameters(const FCameraBlendedParameterUpdateParams & Params,FCameraBlendedParameterUpdateResult & OutResult)
```

AST · строки 94–99

```
97 Объявляет — const UCameraShakeCameraNode* PrefabNode = GetCameraNodeAs<UCameraShakeCameraNode>();
98 Вызывает PrefabNode->CameraShakeReference.ApplyParameterOverrides(OutResult.VariableTable, false)
```

<a id="sym-106062"></a>

## UE::Cameras::FCameraShakeCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/CameraShakeCameraNode.cpp, строка 101 · function

```
void UE::Cameras::FCameraShakeCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 101–125

```
104 Если (CameraShakeRootEvaluator)
106   Вызывает CameraShakeRootEvaluator->Run(Params, OutResult)
108   Объявляет — FCameraNodeShakeParams ShakeParams(Params);
109   Объявляет — FCameraNodeShakeResult ShakeResult(OutResult);
110   Вызывает CameraShakeRootEvaluator->ShakeResult(ShakeParams, ShakeResult)
111   Вызывает ShakeResult.ApplyDelta(ShakeParams)
117 Иначе
117   Если (CameraShakeService)
119     Объявляет — const UCameraShakeCameraNode* CameraShakeNode = GetCameraNodeAs<UCameraShakeCameraNode>();
121     Объявляет — FStartCameraShakeParams StartParams;
122     Записывает в StartParams.CameraShake значение CameraShakeNode->CameraShakeReference.GetCameraShake()
123     Вызывает CameraShakeService->RequestCameraShakeThisFrame(StartParams)
```

<a id="sym-106063"></a>

## UCameraShakeCameraNode::OnPreBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/CameraShakeCameraNode.cpp, строка 129 · function

```
void UCameraShakeCameraNode::OnPreBuild(FCameraBuildContext & BuildContext)
```

AST · строки 129–144

```
133 Если (UCameraShakeAsset* CameraShake = CameraShakeReference.GetCameraShake())
135   Объявляет — const bool bNeedsBuild = CameraShake->BuildStatus == ECameraBuildStatus::Dirty;
136   Если (bNeedsBuild)
138     Вызывает CameraShake->BuildCameraShake(BuildContext)
143 Вызывает CameraShakeReference.RebuildParametersIfNeeded()
```

<a id="sym-106064"></a>

## UCameraShakeCameraNode::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/CameraShakeCameraNode.cpp, строка 146 · function

```
void UCameraShakeCameraNode::OnBuild(FCameraObjectBuildContext & BuildContext)
```

AST · строки 146–180

```
148 Объявляет — using namespace UE::Cameras;
150 Объявляет — UCameraShakeAsset* CameraShake = CameraShakeReference.GetCameraShake();
151 Если (!CameraShake)
153   Вызывает BuildContext.BuildLog.AddMessage(EMessageSeverity::Error, this, LOCTEXT("MissingCameraShake", "No camera shake specified on camera shake node."))
155   Завершает вызов без значения
158 Объявляет — const bool bDidModify = CameraShakeReference.PostBuild();
159 Если (bDidModify)
161   Вызывает Modify()
164 Если (BuildContext.IsCooking())
170   Объявляет — FCameraObjectAllocationInfo CameraShakeAllocationInfo(CameraShake->AllocationInfo);
171   Если (EvaluationMode == ECameraShakeEvaluationMode::VisualLayer)
173     Перебор — for (FCameraVariableDefinition& VariableDefinition : CameraShakeAllocationInfo.VariableTableInfo.VariableDefinitions)
175       Записывает в VariableDefinition.bIsPrivate значение false
178   Вызывает BuildContext.AllocationInfo.Append(CameraShakeAllocationInfo)
```

<a id="sym-106065"></a>

## UCameraShakeCameraNode::GetCustomCameraNodeParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/CameraShakeCameraNode.cpp, строка 182 · function

```
void UCameraShakeCameraNode::GetCustomCameraNodeParameters(FCameraNodeParameterInfos & OutParameterInfos)
```

Передаёт управление CameraShakeReference.GetCustomCameraNodeParameters с аргументами OutParameterInfos. Сам вызов записан как отдельная инструкция.

AST · строки 182–185

```
184 Вызывает CameraShakeReference.GetCustomCameraNodeParameters(OutParameterInfos)
```

<a id="sym-106066"></a>

## UCameraShakeCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/CameraShakeCameraNode.cpp, строка 187 · function

```
FCameraNodeEvaluatorPtr UCameraShakeCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 187–191

```
189 Объявляет — using namespace UE::Cameras;
190 Возвращает Builder.BuildEvaluator<FCameraShakeCameraNodeEvaluator>()
```

<a id="sym-106067"></a>

## UCameraShakeCameraNode::PostEditChangeProperty

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/CameraShakeCameraNode.cpp, строка 195 · function

```
void UCameraShakeCameraNode::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 195–203

```
197 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
199 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UCameraShakeCameraNode, CameraShakeReference))
201   Вызывает OnCustomCameraNodeParametersChanged(this)
```

<a id="sym-106068"></a>

## UE::Cameras::FCompositeShakeCameraNodeEvaluator::FCompositeShakeCameraNodeEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/CompositeShakeCameraNode.cpp, строка 18 · function

```
UE::Cameras::FCompositeShakeCameraNodeEvaluator::FCompositeShakeCameraNodeEvaluator()
```

Передаёт управление SetNodeEvaluatorFlags с аргументами ECameraNodeEvaluatorFlags::None. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::None)
```

<a id="sym-106069"></a>

## UE::Cameras::FCompositeShakeCameraNodeEvaluator::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/CompositeShakeCameraNode.cpp, строка 26 · prototype

```
void UE::Cameras::FCompositeShakeCameraNodeEvaluator::OnBuild(const FCameraNodeEvaluatorBuildParams & Params)
```

Комментарий исходника

```
FShakeCameraNodeEvaluator interface.
```

<a id="sym-106070"></a>

## UE::Cameras::FCompositeShakeCameraNodeEvaluator::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/CompositeShakeCameraNode.cpp, строка 27 · prototype

```
FCameraNodeEvaluatorChildrenView UE::Cameras::FCompositeShakeCameraNodeEvaluator::OnGetChildren()
```

[Разбор связанной реализации](symbols-0107.md#sym-106075)

<a id="sym-106071"></a>

## UE::Cameras::FCompositeShakeCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/CompositeShakeCameraNode.cpp, строка 28 · prototype

```
void UE::Cameras::FCompositeShakeCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106076)

<a id="sym-106072"></a>

## UE::Cameras::FCompositeShakeCameraNodeEvaluator::OnShakeResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/CompositeShakeCameraNode.cpp, строка 29 · prototype

```
void UE::Cameras::FCompositeShakeCameraNodeEvaluator::OnShakeResult(const FCameraNodeShakeParams & Params,FCameraNodeShakeResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106077)

<a id="sym-106073"></a>

## UE::Cameras::FCompositeShakeCameraNodeEvaluator::OnRestartShake

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/CompositeShakeCameraNode.cpp, строка 30 · prototype

```
void UE::Cameras::FCompositeShakeCameraNodeEvaluator::OnRestartShake(const FCameraNodeShakeRestartParams & Params)
```

[Разбор связанной реализации](symbols-0107.md#sym-106078)

<a id="sym-106074"></a>

## UE::Cameras::UE_DEFINE_SHAKE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/CompositeShakeCameraNode.cpp, строка 37 · function

```
UE::Cameras::UE_DEFINE_SHAKE_CAMERA_NODE_EVALUATOR(FCompositeShakeCameraNodeEvaluator)
```

Границы Ctags · строки 37–50

```
41 Объявляет — const UCompositeShakeCameraNode* CompositeShake = GetCameraNodeAs<UCompositeShakeCameraNode>();
42 Перебор — for (const UShakeCameraNode* Shake : CompositeShake->Shakes)
44   Объявляет — FShakeCameraNodeEvaluator* ShakeEvaluator = Params.BuildEvaluatorAs<FShakeCameraNodeEvaluator>(Shake);
45   Если (ShakeEvaluator)
47     Вызывает ShakeEvaluators.Add(ShakeEvaluator)
```

<a id="sym-106075"></a>

## UE::Cameras::FCompositeShakeCameraNodeEvaluator::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/CompositeShakeCameraNode.cpp, строка 52 · function

```
FCameraNodeEvaluatorChildrenView UE::Cameras::FCompositeShakeCameraNodeEvaluator::OnGetChildren()
```

AST · строки 52–55

```
54 Возвращает FCameraNodeEvaluatorChildrenView{ TArrayView<FShakeCameraNodeEvaluator*>(ShakeEvaluators) }
```

<a id="sym-106076"></a>

## UE::Cameras::FCompositeShakeCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/CompositeShakeCameraNode.cpp, строка 57 · function

```
void UE::Cameras::FCompositeShakeCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 57–63

```
59 Перебор — for (FShakeCameraNodeEvaluator* ShakeEvaluator : ShakeEvaluators)
61   Вызывает ShakeEvaluator->Run(Params, OutResult)
```

<a id="sym-106077"></a>

## UE::Cameras::FCompositeShakeCameraNodeEvaluator::OnShakeResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/CompositeShakeCameraNode.cpp, строка 65 · function

```
void UE::Cameras::FCompositeShakeCameraNodeEvaluator::OnShakeResult(const FCameraNodeShakeParams & Params,FCameraNodeShakeResult & OutResult)
```

AST · строки 65–85

```
67 Объявляет — float MaxTimeLeft = 0.f;
68 Объявляет — bool bAnyInfiniteShake = false;
70 Перебор — for (FShakeCameraNodeEvaluator* ShakeEvaluator : ShakeEvaluators)
72   Вызывает ShakeEvaluator->ShakeResult(Params, OutResult)
74   Если (OutResult.ShakeTimeLeft >= 0.f)
76     Записывает в MaxTimeLeft значение FMath::Max(MaxTimeLeft, OutResult.ShakeTimeLeft)
78   Иначе
80     Записывает в bAnyInfiniteShake значение true
84 Записывает в OutResult.ShakeTimeLeft значение (bAnyInfiniteShake ? -1.f : MaxTimeLeft)
```

<a id="sym-106078"></a>

## UE::Cameras::FCompositeShakeCameraNodeEvaluator::OnRestartShake

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/CompositeShakeCameraNode.cpp, строка 87 · function

```
void UE::Cameras::FCompositeShakeCameraNodeEvaluator::OnRestartShake(const FCameraNodeShakeRestartParams & Params)
```

AST · строки 87–93

```
89 Перебор — for (FShakeCameraNodeEvaluator* ShakeEvaluator : ShakeEvaluators)
91   Вызывает ShakeEvaluator->RestartShake(Params)
```

<a id="sym-106079"></a>

## UCompositeShakeCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/CompositeShakeCameraNode.cpp, строка 97 · function

```
FCameraNodeEvaluatorPtr UCompositeShakeCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 97–101

```
99 Объявляет — using namespace UE::Cameras;
100 Возвращает Builder.BuildEvaluator<FCompositeShakeCameraNodeEvaluator>()
```

<a id="sym-106080"></a>

## UE::Cameras::FEnvelopeShakeCameraNodeEvaluator::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/EnvelopeShakeCameraNode.cpp, строка 21 · prototype

```
void UE::Cameras::FEnvelopeShakeCameraNodeEvaluator::OnBuild(const FCameraNodeEvaluatorBuildParams & Params)
```

Комментарий исходника

```
FShakeCameraNodeEvaluator interface.
```

<a id="sym-106081"></a>

## UE::Cameras::FEnvelopeShakeCameraNodeEvaluator::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/EnvelopeShakeCameraNode.cpp, строка 22 · prototype

```
FCameraNodeEvaluatorChildrenView UE::Cameras::FEnvelopeShakeCameraNodeEvaluator::OnGetChildren()
```

[Разбор связанной реализации](symbols-0107.md#sym-106088)

<a id="sym-106082"></a>

## UE::Cameras::FEnvelopeShakeCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/EnvelopeShakeCameraNode.cpp, строка 23 · prototype

```
void UE::Cameras::FEnvelopeShakeCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106089)

<a id="sym-106083"></a>

## UE::Cameras::FEnvelopeShakeCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/EnvelopeShakeCameraNode.cpp, строка 24 · prototype

```
void UE::Cameras::FEnvelopeShakeCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106090)

<a id="sym-106084"></a>

## UE::Cameras::FEnvelopeShakeCameraNodeEvaluator::OnShakeResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/EnvelopeShakeCameraNode.cpp, строка 25 · prototype

```
void UE::Cameras::FEnvelopeShakeCameraNodeEvaluator::OnShakeResult(const FCameraNodeShakeParams & Params,FCameraNodeShakeResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106091)

<a id="sym-106085"></a>

## UE::Cameras::FEnvelopeShakeCameraNodeEvaluator::OnRestartShake

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/EnvelopeShakeCameraNode.cpp, строка 26 · prototype

```
void UE::Cameras::FEnvelopeShakeCameraNodeEvaluator::OnRestartShake(const FCameraNodeShakeRestartParams & Params)
```

[Разбор связанной реализации](symbols-0107.md#sym-106092)

<a id="sym-106086"></a>

## UE::Cameras::FEnvelopeShakeCameraNodeEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/EnvelopeShakeCameraNode.cpp, строка 27 · prototype

```
void UE::Cameras::FEnvelopeShakeCameraNodeEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0107.md#sym-106093)

<a id="sym-106087"></a>

## UE::Cameras::UE_DEFINE_SHAKE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/EnvelopeShakeCameraNode.cpp, строка 40 · function

```
UE::Cameras::UE_DEFINE_SHAKE_CAMERA_NODE_EVALUATOR(FEnvelopeShakeCameraNodeEvaluator)
```

Границы Ctags · строки 40–46

```
44 Объявляет — const UEnvelopeShakeCameraNode* EnvelopeNode = GetCameraNodeAs<UEnvelopeShakeCameraNode>();
45 Записывает в ShakeEvaluator значение Params.BuildEvaluatorAs<FShakeCameraNodeEvaluator>(EnvelopeNode->Shake)
```

<a id="sym-106088"></a>

## UE::Cameras::FEnvelopeShakeCameraNodeEvaluator::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/EnvelopeShakeCameraNode.cpp, строка 48 · function

```
FCameraNodeEvaluatorChildrenView UE::Cameras::FEnvelopeShakeCameraNodeEvaluator::OnGetChildren()
```

AST · строки 48–51

```
50 Возвращает FCameraNodeEvaluatorChildrenView{ ShakeEvaluator }
```

<a id="sym-106089"></a>

## UE::Cameras::FEnvelopeShakeCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/EnvelopeShakeCameraNode.cpp, строка 53 · function

```
void UE::Cameras::FEnvelopeShakeCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 53–73

```
55 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::NeedsSerialize)
57 Объявляет — const UEnvelopeShakeCameraNode* EnvelopeNode = GetCameraNodeAs<UEnvelopeShakeCameraNode>();
59 Записывает в EaseInTime значение EnvelopeNode->EaseInTime.GetValue(OutResult.VariableTable)
60 Записывает в EaseOutTime значение EnvelopeNode->EaseOutTime.GetValue(OutResult.VariableTable)
61 Записывает в TotalTime значение EnvelopeNode->TotalTime.GetValue(OutResult.VariableTable)
63 Записывает в EaseInTime значение FMath::Max(0, EaseInTime)
64 Записывает в EaseOutTime значение FMath::Max(0, EaseOutTime)
65 Записывает в TotalTime значение FMath::Max(0, TotalTime)
66 Если (EaseInTime + EaseOutTime > TotalTime)
68   Объявляет — const float HalfTotalTime = TotalTime / 2.f;
69   Записывает в EaseInTime значение EaseOutTime = HalfTotalTime
72 Записывает в CurrentTime значение 0.f
```

<a id="sym-106090"></a>

## UE::Cameras::FEnvelopeShakeCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/EnvelopeShakeCameraNode.cpp, строка 75 · function

```
void UE::Cameras::FEnvelopeShakeCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 75–88

```
77 Если (CurrentTime >= TotalTime)
79   Завершает вызов без значения
82 Обновляет CurrentTime операцией += с Params.DeltaTime
84 Если (ShakeEvaluator)
86   Вызывает ShakeEvaluator->Run(Params, OutResult)
```

<a id="sym-106091"></a>

## UE::Cameras::FEnvelopeShakeCameraNodeEvaluator::OnShakeResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/EnvelopeShakeCameraNode.cpp, строка 90 · function

```
void UE::Cameras::FEnvelopeShakeCameraNodeEvaluator::OnShakeResult(const FCameraNodeShakeParams & Params,FCameraNodeShakeResult & OutResult)
```

AST · строки 90–132

```
92 Если (CurrentTime >= TotalTime || !ShakeEvaluator)
94   Записывает в OutResult.ShakeTimeLeft значение 0.f
95   Завершает вызов без значения
98 Объявляет — float Alpha = 1.f;
99 Если (EaseInTime > 0 && CurrentTime < EaseInTime)
101   Записывает в Alpha значение SmoothStep(CurrentTime / EaseInTime)
103 Иначе
103   Если (EaseOutTime > 0 && CurrentTime > TotalTime - EaseOutTime)
105     Записывает в Alpha значение SmoothStep((TotalTime - CurrentTime) / EaseOutTime)
108 Объявляет — const float EnvelopeTimeLeft = (TotalTime - CurrentTime);
110 Объявляет — FCameraNodeShakeParams ChildParams(Params);
111 Обновляет ChildParams.ShakeScale операцией *= с Alpha
113 Объявляет — FCameraNodeShakeResult ChildResult(OutResult.ShakenResult);
115 Вызывает ShakeEvaluator->ShakeResult(ChildParams, ChildResult)
117 Вызывает OutResult.ShakeDelta.Combine(ChildResult.ShakeDelta, ChildParams.ShakeScale)
118 Записывает в OutResult.ShakeTimeLeft значение ChildResult.ShakeTimeLeft
121 Если (OutResult.ShakeTimeLeft >= 0.f)
125   Записывает в OutResult.ShakeTimeLeft значение FMath::Clamp(OutResult.ShakeTimeLeft, 0, EnvelopeTimeLeft)
127 Иначе
130   Записывает в OutResult.ShakeTimeLeft значение EnvelopeTimeLeft
```

<a id="sym-106092"></a>

## UE::Cameras::FEnvelopeShakeCameraNodeEvaluator::OnRestartShake

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/EnvelopeShakeCameraNode.cpp, строка 134 · function

```
void UE::Cameras::FEnvelopeShakeCameraNodeEvaluator::OnRestartShake(const FCameraNodeShakeRestartParams & Params)
```

AST · строки 134–157

```
136 Если (EaseInTime > 0 && CurrentTime < EaseInTime)
139   Обновляет TotalTime операцией += с CurrentTime
141 Иначе
141   Если (EaseOutTime > 0 && CurrentTime > TotalTime - EaseOutTime)
144     Объявляет — const float Alpha = (TotalTime - CurrentTime) / EaseOutTime;
145     Записывает в CurrentTime значение Alpha * EaseInTime
147   Иначе
150     Обновляет TotalTime операцией += с (TotalTime - CurrentTime)
153 Если (ShakeEvaluator)
155   Вызывает ShakeEvaluator->RestartShake(Params)
```

<a id="sym-106093"></a>

## UE::Cameras::FEnvelopeShakeCameraNodeEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/EnvelopeShakeCameraNode.cpp, строка 159 · function

```
void UE::Cameras::FEnvelopeShakeCameraNodeEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

AST · строки 159–167

```
161 Вызывает Super::OnSerialize(Params, Ar)
163 Операция — Ar << EaseInTime
164 Операция — Ar << EaseOutTime
165 Операция — Ar << TotalTime
166 Операция — Ar << CurrentTime
```

<a id="sym-106094"></a>

## UEnvelopeShakeCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/EnvelopeShakeCameraNode.cpp, строка 171 · function

```
FCameraNodeEvaluatorPtr UEnvelopeShakeCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 171–175

```
173 Объявляет — using namespace UE::Cameras;
174 Возвращает Builder.BuildEvaluator<FEnvelopeShakeCameraNodeEvaluator>()
```

<a id="sym-106095"></a>

## UE::Cameras::FPerlinNoiseLocationShakeCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/PerlinNoiseLocationShakeCameraNode.cpp, строка 29 · prototype

```
void UE::Cameras::FPerlinNoiseLocationShakeCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Комментарий исходника

```
FShakeCameraNodeEvaluator interface.
```

<a id="sym-106096"></a>

## UE::Cameras::FPerlinNoiseLocationShakeCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/PerlinNoiseLocationShakeCameraNode.cpp, строка 30 · prototype

```
void UE::Cameras::FPerlinNoiseLocationShakeCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106101)

<a id="sym-106097"></a>

## UE::Cameras::FPerlinNoiseLocationShakeCameraNodeEvaluator::OnShakeResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/PerlinNoiseLocationShakeCameraNode.cpp, строка 31 · prototype

```
void UE::Cameras::FPerlinNoiseLocationShakeCameraNodeEvaluator::OnShakeResult(const FCameraNodeShakeParams & Params,FCameraNodeShakeResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106102)

<a id="sym-106098"></a>

## UE::Cameras::FPerlinNoiseLocationShakeCameraNodeEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/PerlinNoiseLocationShakeCameraNode.cpp, строка 32 · prototype

```
void UE::Cameras::FPerlinNoiseLocationShakeCameraNodeEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0107.md#sym-106103)

<a id="sym-106099"></a>

## UE::Cameras::FPerlinNoiseLocationShakeCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/PerlinNoiseLocationShakeCameraNode.cpp, строка 34 · prototype

```
void UE::Cameras::FPerlinNoiseLocationShakeCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

[Разбор связанной реализации](symbols-0107.md#sym-106104)

<a id="sym-106100"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/PerlinNoiseLocationShakeCameraNode.cpp, строка 55 · function

```
,FPerlinNoiseLocationShakeDebugBlock UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(TCameraDebugGraph<3>,NoiseValues)
```

Границы Ctags · строки 55–84

```
64 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::NeedsSerialize)
66 Объявляет — const UPerlinNoiseLocationShakeCameraNode* ShakeNode = GetCameraNodeAs<UPerlinNoiseLocationShakeCameraNode>();
68 Вызывает AmplitudeMultiplier.Initialize(ShakeNode->AmplitudeMultiplier)
69 Вызывает FrequencyMultiplier.Initialize(ShakeNode->FrequencyMultiplier)
70 Вызывает Octaves.Initialize(ShakeNode->Octaves)
72 Записывает в GeneratorX значение FPerlinNoise( ShakeNode->X.Amplitude * AmplitudeMultiplier.Get(OutResult.VariableTable), ShakeNode->X.Frequency * FrequencyMultiplier.Get(OutResult.VariableTable), Octaves.Get(OutResult.VariableTable))
76 Записывает в GeneratorY значение FPerlinNoise( ShakeNode->Y.Amplitude * AmplitudeMultiplier.Get(OutResult.VariableTable), ShakeNode->Y.Frequency * FrequencyMultiplier.Get(OutResult.VariableTable), Octaves.Get(OutResult.VariableTable))
80 Записывает в GeneratorY значение FPerlinNoise( ShakeNode->Y.Amplitude * AmplitudeMultiplier.Get(OutResult.VariableTable), ShakeNode->Y.Frequency * FrequencyMultiplier.Get(OutResult.VariableTable), Octaves.Get(OutResult.VariableTable))
```

<a id="sym-106101"></a>

## UE::Cameras::FPerlinNoiseLocationShakeCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/PerlinNoiseLocationShakeCameraNode.cpp, строка 86 · function

```
void UE::Cameras::FPerlinNoiseLocationShakeCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 86–111

```
88 Объявляет — const UPerlinNoiseLocationShakeCameraNode* ShakeNode = GetCameraNodeAs<UPerlinNoiseLocationShakeCameraNode>();
90 Вызывает GeneratorX.SetAmplitude(ShakeNode->X.Amplitude * AmplitudeMultiplier.Get(OutResult.VariableTable))
91 Вызывает GeneratorX.SetFrequency(ShakeNode->X.Frequency * FrequencyMultiplier.Get(OutResult.VariableTable))
92 Вызывает GeneratorX.SetNumOctaves(Octaves.Get(OutResult.VariableTable))
94 Вызывает GeneratorY.SetAmplitude(ShakeNode->Y.Amplitude * AmplitudeMultiplier.Get(OutResult.VariableTable))
95 Вызывает GeneratorY.SetFrequency(ShakeNode->Y.Frequency * FrequencyMultiplier.Get(OutResult.VariableTable))
96 Вызывает GeneratorY.SetNumOctaves(Octaves.Get(OutResult.VariableTable))
98 Вызывает GeneratorZ.SetAmplitude(ShakeNode->Z.Amplitude * AmplitudeMultiplier.Get(OutResult.VariableTable))
99 Вызывает GeneratorZ.SetFrequency(ShakeNode->Z.Frequency * FrequencyMultiplier.Get(OutResult.VariableTable))
100 Вызывает GeneratorZ.SetNumOctaves(Octaves.Get(OutResult.VariableTable))
102 Объявляет — const float ValueX = GeneratorX.GenerateValue(Params.DeltaTime);
103 Объявляет — const float ValueY = GeneratorY.GenerateValue(Params.DeltaTime);
104 Объявляет — const float ValueZ = GeneratorZ.GenerateValue(Params.DeltaTime);
106 Записывает в NoiseValue значение FVector3d(ValueX, ValueY, ValueZ)
108 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
109   Вызывает NoiseValues.Add(Params.DeltaTime, ValueX, ValueY, ValueZ)
```

<a id="sym-106102"></a>

## UE::Cameras::FPerlinNoiseLocationShakeCameraNodeEvaluator::OnShakeResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/PerlinNoiseLocationShakeCameraNode.cpp, строка 113 · function

```
void UE::Cameras::FPerlinNoiseLocationShakeCameraNodeEvaluator::OnShakeResult(const FCameraNodeShakeParams & Params,FCameraNodeShakeResult & OutResult)
```

AST · строки 113–117

```
115 Обновляет OutResult.ShakeDelta.Location операцией += с NoiseValue
116 Записывает в OutResult.ShakeTimeLeft значение -1.f
```

<a id="sym-106103"></a>

## UE::Cameras::FPerlinNoiseLocationShakeCameraNodeEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/PerlinNoiseLocationShakeCameraNode.cpp, строка 119 · function

```
void UE::Cameras::FPerlinNoiseLocationShakeCameraNodeEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

AST · строки 119–126

```
121 Вызывает Super::OnSerialize(Params, Ar)
123 Операция — Ar << GeneratorX
124 Операция — Ar << GeneratorY
125 Операция — Ar << GeneratorZ
```

<a id="sym-106104"></a>

## UE::Cameras::FPerlinNoiseLocationShakeCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/PerlinNoiseLocationShakeCameraNode.cpp, строка 130 · function

```
void UE::Cameras::FPerlinNoiseLocationShakeCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

AST · строки 130–134

```
132 Объявляет — FPerlinNoiseLocationShakeDebugBlock& DebugBlock = Builder.AttachDebugBlock<FPerlinNoiseLocationShakeDebugBlock>();
133 Записывает в DebugBlock.NoiseValues значение NoiseValues
```

<a id="sym-106105"></a>

## UE::Cameras::FPerlinNoiseLocationShakeDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/PerlinNoiseLocationShakeCameraNode.cpp, строка 136 · function

```
void UE::Cameras::FPerlinNoiseLocationShakeDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 136–139

```
138 Вызывает Renderer.DrawGraph(NoiseValues, LOCTEXT("DebugGraphName", "Location Noise"))
```

<a id="sym-106106"></a>

## UPerlinNoiseLocationShakeCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/PerlinNoiseLocationShakeCameraNode.cpp, строка 145 · function

```
FCameraNodeEvaluatorPtr UPerlinNoiseLocationShakeCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 145–149

```
147 Объявляет — using namespace UE::Cameras;
148 Возвращает Builder.BuildEvaluator<FPerlinNoiseLocationShakeCameraNodeEvaluator>()
```

<a id="sym-106107"></a>

## UE::Cameras::FPerlinNoiseRotationShakeCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/PerlinNoiseRotationShakeCameraNode.cpp, строка 29 · prototype

```
void UE::Cameras::FPerlinNoiseRotationShakeCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Комментарий исходника

```
FShakeCameraNodeEvaluator interface.
```

<a id="sym-106108"></a>

## UE::Cameras::FPerlinNoiseRotationShakeCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/PerlinNoiseRotationShakeCameraNode.cpp, строка 30 · prototype

```
void UE::Cameras::FPerlinNoiseRotationShakeCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106113)

<a id="sym-106109"></a>

## UE::Cameras::FPerlinNoiseRotationShakeCameraNodeEvaluator::OnShakeResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/PerlinNoiseRotationShakeCameraNode.cpp, строка 31 · prototype

```
void UE::Cameras::FPerlinNoiseRotationShakeCameraNodeEvaluator::OnShakeResult(const FCameraNodeShakeParams & Params,FCameraNodeShakeResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106114)

<a id="sym-106110"></a>

## UE::Cameras::FPerlinNoiseRotationShakeCameraNodeEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/PerlinNoiseRotationShakeCameraNode.cpp, строка 32 · prototype

```
void UE::Cameras::FPerlinNoiseRotationShakeCameraNodeEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0107.md#sym-106115)

<a id="sym-106111"></a>

## UE::Cameras::FPerlinNoiseRotationShakeCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/PerlinNoiseRotationShakeCameraNode.cpp, строка 34 · prototype

```
void UE::Cameras::FPerlinNoiseRotationShakeCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

[Разбор связанной реализации](symbols-0107.md#sym-106116)

<a id="sym-106112"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/PerlinNoiseRotationShakeCameraNode.cpp, строка 55 · function

```
,FPerlinNoiseRotationShakeDebugBlock UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(TCameraDebugGraph<3>,NoiseValues)
```

Границы Ctags · строки 55–84

```
64 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::NeedsSerialize)
66 Объявляет — const UPerlinNoiseRotationShakeCameraNode* ShakeNode = GetCameraNodeAs<UPerlinNoiseRotationShakeCameraNode>();
68 Вызывает AmplitudeMultiplier.Initialize(ShakeNode->AmplitudeMultiplier)
69 Вызывает FrequencyMultiplier.Initialize(ShakeNode->FrequencyMultiplier)
70 Вызывает Octaves.Initialize(ShakeNode->Octaves)
72 Записывает в GeneratorYaw значение FPerlinNoise( ShakeNode->Yaw.Amplitude * AmplitudeMultiplier.Get(OutResult.VariableTable), ShakeNode->Yaw.Frequency * FrequencyMultiplier.Get(OutResult.VariableTable), Octaves.Get(OutResult.VariableTable))
76 Записывает в GeneratorPitch значение FPerlinNoise( ShakeNode->Pitch.Amplitude * AmplitudeMultiplier.Get(OutResult.VariableTable), ShakeNode->Pitch.Frequency * FrequencyMultiplier.Get(OutResult.VariableTable), Octaves.Get(OutResult.VariableTable))
80 Записывает в GeneratorRoll значение FPerlinNoise( ShakeNode->Roll.Amplitude * AmplitudeMultiplier.Get(OutResult.VariableTable), ShakeNode->Roll.Frequency * FrequencyMultiplier.Get(OutResult.VariableTable), Octaves.Get(OutResult.VariableTable))
```

<a id="sym-106113"></a>

## UE::Cameras::FPerlinNoiseRotationShakeCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/PerlinNoiseRotationShakeCameraNode.cpp, строка 86 · function

```
void UE::Cameras::FPerlinNoiseRotationShakeCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 86–110

```
88 Объявляет — const UPerlinNoiseRotationShakeCameraNode* ShakeNode = GetCameraNodeAs<UPerlinNoiseRotationShakeCameraNode>();
90 Вызывает GeneratorYaw.SetAmplitude(ShakeNode->Yaw.Amplitude * AmplitudeMultiplier.Get(OutResult.VariableTable))
91 Вызывает GeneratorYaw.SetFrequency(ShakeNode->Yaw.Frequency * FrequencyMultiplier.Get(OutResult.VariableTable))
92 Вызывает GeneratorYaw.SetNumOctaves(Octaves.Get(OutResult.VariableTable))
94 Вызывает GeneratorPitch.SetAmplitude(ShakeNode->Pitch.Amplitude * AmplitudeMultiplier.Get(OutResult.VariableTable))
95 Вызывает GeneratorPitch.SetFrequency(ShakeNode->Pitch.Frequency * FrequencyMultiplier.Get(OutResult.VariableTable))
96 Вызывает GeneratorPitch.SetNumOctaves(Octaves.Get(OutResult.VariableTable))
98 Вызывает GeneratorRoll.SetAmplitude(ShakeNode->Roll.Amplitude * AmplitudeMultiplier.Get(OutResult.VariableTable))
99 Вызывает GeneratorRoll.SetFrequency(ShakeNode->Roll.Frequency * FrequencyMultiplier.Get(OutResult.VariableTable))
100 Вызывает GeneratorRoll.SetNumOctaves(Octaves.Get(OutResult.VariableTable))
102 Объявляет — const float ValueYaw = GeneratorYaw.GenerateValue(Params.DeltaTime);
103 Объявляет — const float ValuePitch = GeneratorPitch.GenerateValue(Params.DeltaTime);
104 Объявляет — const float ValueRoll = GeneratorRoll.GenerateValue(Params.DeltaTime);
105 Записывает в NoiseValue значение FRotator3d(ValuePitch, ValueYaw, ValueRoll)
107 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
108   Вызывает NoiseValues.Add(Params.DeltaTime, ValueYaw, ValuePitch, ValueRoll)
```

<a id="sym-106114"></a>

## UE::Cameras::FPerlinNoiseRotationShakeCameraNodeEvaluator::OnShakeResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/PerlinNoiseRotationShakeCameraNode.cpp, строка 112 · function

```
void UE::Cameras::FPerlinNoiseRotationShakeCameraNodeEvaluator::OnShakeResult(const FCameraNodeShakeParams & Params,FCameraNodeShakeResult & OutResult)
```

AST · строки 112–116

```
114 Обновляет OutResult.ShakeDelta.Rotation операцией += с NoiseValue
115 Записывает в OutResult.ShakeTimeLeft значение -1.f
```

<a id="sym-106115"></a>

## UE::Cameras::FPerlinNoiseRotationShakeCameraNodeEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/PerlinNoiseRotationShakeCameraNode.cpp, строка 118 · function

```
void UE::Cameras::FPerlinNoiseRotationShakeCameraNodeEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

AST · строки 118–125

```
120 Вызывает Super::OnSerialize(Params, Ar)
122 Операция — Ar << GeneratorYaw
123 Операция — Ar << GeneratorPitch
124 Операция — Ar << GeneratorRoll
```

<a id="sym-106116"></a>

## UE::Cameras::FPerlinNoiseRotationShakeCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/PerlinNoiseRotationShakeCameraNode.cpp, строка 129 · function

```
void UE::Cameras::FPerlinNoiseRotationShakeCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

AST · строки 129–133

```
131 Объявляет — FPerlinNoiseRotationShakeDebugBlock& DebugBlock = Builder.AttachDebugBlock<FPerlinNoiseRotationShakeDebugBlock>();
132 Записывает в DebugBlock.NoiseValues значение NoiseValues
```

<a id="sym-106117"></a>

## UE::Cameras::FPerlinNoiseRotationShakeDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/PerlinNoiseRotationShakeCameraNode.cpp, строка 135 · function

```
void UE::Cameras::FPerlinNoiseRotationShakeDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 135–138

```
137 Вызывает Renderer.DrawGraph(NoiseValues, LOCTEXT("DebugGraphName", "Rotation Noise"))
```

<a id="sym-106118"></a>

## UPerlinNoiseRotationShakeCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Shakes/PerlinNoiseRotationShakeCameraNode.cpp, строка 144 · function

```
FCameraNodeEvaluatorPtr UPerlinNoiseRotationShakeCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 144–148

```
146 Объявляет — using namespace UE::Cameras;
147 Возвращает Builder.BuildEvaluator<FPerlinNoiseRotationShakeCameraNodeEvaluator>()
```

<a id="sym-106119"></a>

## UE::Cameras::FBlueprintCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 40 · prototype

```
void UE::Cameras::FBlueprintCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-106120"></a>

## UE::Cameras::FBlueprintCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 41 · prototype

```
void UE::Cameras::FBlueprintCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106126)

<a id="sym-106121"></a>

## UE::Cameras::FBlueprintCameraNodeEvaluator::OnAddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 42 · prototype

```
void UE::Cameras::FBlueprintCameraNodeEvaluator::OnAddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0107.md#sym-106127)

<a id="sym-106122"></a>

## UE::Cameras::FBlueprintCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 44 · prototype

```
void UE::Cameras::FBlueprintCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

[Разбор связанной реализации](symbols-0107.md#sym-106129)

<a id="sym-106123"></a>

## UE::Cameras::FBlueprintCameraNodeEvaluator::ApplyParameterOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 49 · prototype

```
void UE::Cameras::FBlueprintCameraNodeEvaluator::ApplyParameterOverrides(const FCameraVariableTable & VariableTable,const FCameraContextDataTable & ContextDataTable)
```

[Разбор связанной реализации](symbols-0107.md#sym-106128)

<a id="sym-106124"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 59 · prototype

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(FString,BlueprintEvaluatorName)
```

[Одноимённые определения макроса](macros.md#macro-1919)

<a id="sym-106125"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK_WITH_FIELDS

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 62 · function

```
UE_DECLARE_CAMERA_DEBUG_BLOCK_END () UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK_WITH_FIELDS(FBlueprintCameraDebugBlock)
```

Границы Ctags · строки 62–95

```
67 Вызывает SetNodeEvaluatorFlags(ECameraNodeEvaluatorFlags::None)
69 Объявляет — const UBlueprintCameraNode* BlueprintNode = GetCameraNodeAs<UBlueprintCameraNode>();
70 Если (!ensure(BlueprintNode))
72   Завершает вызов без значения
75 Ветка препроцессора — #if WITH_EDITOR
76   Если (!BlueprintNode->bRunInEditor && Params.Evaluator->GetRole() == ECameraSystemEvaluatorRole::EditorPreview)
78     Завершает вызов без значения
82 Если (const UBlueprintCameraNodeEvaluator* EvaluatorTemplate = BlueprintNode->GetCameraNodeEvaluatorTemplate())
84   Объявляет — UObject* Outer = Params.EvaluationContext->GetOwner();
85   Записывает в EvaluatorBlueprint значение CastChecked<UBlueprintCameraNodeEvaluator>(StaticDuplicateObject(EvaluatorTemplate, Outer, NAME_None))
87   Вызывает ApplyParameterOverrides(OutResult.VariableTable, OutResult.ContextDataTable)
89   Вызывает EvaluatorBlueprint->NativeInitializeCameraNode(BlueprintNode, Params, OutResult)
91 Иначе
93   Вызывает UE_LOGF(LogCameraSystem, Error, "No Blueprint class set on camera node '%ls'.", *GetNameSafe(BlueprintNode))
```

<a id="sym-106126"></a>

## UE::Cameras::FBlueprintCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 97 · function

```
void UE::Cameras::FBlueprintCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 97–105

```
99 Если (EvaluatorBlueprint)
101   Вызывает ApplyParameterOverrides(OutResult.VariableTable, OutResult.ContextDataTable)
103   Вызывает EvaluatorBlueprint->NativeRunCameraNode(Params, OutResult)
```

<a id="sym-106127"></a>

## UE::Cameras::FBlueprintCameraNodeEvaluator::OnAddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 107 · function

```
void UE::Cameras::FBlueprintCameraNodeEvaluator::OnAddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами EvaluatorBlueprint. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает Collector.AddReferencedObject(EvaluatorBlueprint)
```

<a id="sym-106128"></a>

## UE::Cameras::FBlueprintCameraNodeEvaluator::ApplyParameterOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 112 · function

```
void UE::Cameras::FBlueprintCameraNodeEvaluator::ApplyParameterOverrides(const FCameraVariableTable & VariableTable,const FCameraContextDataTable & ContextDataTable)
```

AST · строки 112–158

```
114 Объявляет — using namespace Internal;
116 Объявляет — const UClass* EvaluatorBlueprintClass = EvaluatorBlueprint->GetClass();
117 Объявляет — const UBlueprintCameraNode* BlueprintNode = GetCameraNodeAs<UBlueprintCameraNode>();
118 Объявляет — const FCustomCameraNodeParameters& Overrides = BlueprintNode->CameraNodeEvaluatorOverrides;
120 Перебор — for (const FCustomCameraNodeBlendableParameter& BlendableParameter : Overrides.BlendableParameters)
122   Объявляет — FProperty* Property = EvaluatorBlueprintClass->FindPropertyByName(BlendableParameter.ParameterName);
123   Если (ensure(Property))
125     Если (BlendableParameter.OverrideVariableID)
127       Объявляет — const uint8* ValuePtr = VariableTable.TryGetValue( BlendableParameter.OverrideVariableID, BlendableParameter.VariableType, BlendableParameter.BlendableStructType);
131       Если (ValuePtr)
133         Вызывает Property->SetValue_InContainer(EvaluatorBlueprint, ValuePtr)
140 Перебор — for (const FCustomCameraNodeDataParameter& DataParameter : Overrides.DataParameters)
142   Объявляет — FProperty* Property = EvaluatorBlueprintClass->FindPropertyByName(DataParameter.ParameterName);
143   Если (ensure(Property))
145     Если (DataParameter.OverrideDataID)
147       Объявляет — const uint8* DataPtr = ContextDataTable.TryGetData( DataParameter.OverrideDataID, DataParameter.DataType, DataParameter.DataTypeObject);
151       Если (DataPtr)
153         Вызывает Property->SetValue_InContainer(EvaluatorBlueprint, DataPtr)
```

<a id="sym-106129"></a>

## UE::Cameras::FBlueprintCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 162 · function

```
void UE::Cameras::FBlueprintCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

AST · строки 162–172

```
164 Объявляет — FBlueprintCameraDebugBlock& DebugBlock = Builder.AttachDebugBlock<FBlueprintCameraDebugBlock>();
166 Объявляет — const UBlueprintCameraNode* BlueprintNode = GetCameraNodeAs<UBlueprintCameraNode>();
167 Если (BlueprintNode->CameraNodeEvaluatorTemplate)
169   Объявляет — const UClass* BlueprintEvaluatorClass = BlueprintNode->CameraNodeEvaluatorTemplate->GetClass();
170   Записывает в DebugBlock.BlueprintEvaluatorName значение GetNameSafe(BlueprintEvaluatorClass)
```

<a id="sym-106130"></a>

## UE::Cameras::FBlueprintCameraDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 174 · function

```
void UE::Cameras::FBlueprintCameraDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

Передаёт управление Renderer.AddText с аргументами BlueprintEvaluatorName. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает Renderer.AddText(BlueprintEvaluatorName)
```

<a id="sym-106131"></a>

## UBlueprintCameraNodeEvaluator::NativeInitializeCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 184 · function

```
void UBlueprintCameraNodeEvaluator::NativeInitializeCameraNode(const UBlueprintCameraNode * InBlueprintNode,const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 184–198

```
186 Объявляет — using namespace UE::Cameras;
188 Вызывает ensure(BlueprintNode == nullptr)
189 Записывает в BlueprintNode значение InBlueprintNode
191 Вызывает SetupExecution(Params.EvaluationContext, OutResult)
193 Записывает в bIsFirstFrame значение true
195 Вызывает InitializeCameraNode()
197 Вызывает TeardownExecution()
```

<a id="sym-106132"></a>

## UBlueprintCameraNodeEvaluator::NativeRunCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 200 · function

```
void UBlueprintCameraNodeEvaluator::NativeRunCameraNode(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 200–212

```
202 Объявляет — using namespace UE::Cameras;
204 Вызывает SetupExecution(Params.EvaluationContext, OutResult)
206 Записывает в bIsFirstFrame значение Params.bIsFirstFrame
207 Записывает в bIsActiveCameraRig значение Params.bIsActiveCameraRig
209 Вызывает TickCameraNode(Params.DeltaTime)
211 Вызывает TeardownExecution()
```

<a id="sym-106133"></a>

## UBlueprintCameraNodeEvaluator::SetupExecution

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 214 · function

```
void UBlueprintCameraNodeEvaluator::SetupExecution(TSharedPtr<const FCameraEvaluationContext> EvaluationContext,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 214–224

```
216 Записывает в EvaluationContextOwner значение EvaluationContext->GetOwner()
218 Вызывает ensure(!CameraData.IsValid())
219 Записывает в CameraData значение FBlueprintCameraEvaluationDataRef::MakeExternalRef(&OutResult)
220 Записывает в VariableTable значение FBlueprintCameraEvaluationDataRef::MakeExternalRef(&OutResult)
220 Операция — ;
222 Вызывает ensure(!CurrentContext.IsValid())
223 Записывает в CurrentContext значение EvaluationContext
```

<a id="sym-106134"></a>

## UBlueprintCameraNodeEvaluator::TeardownExecution

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 226 · function

```
void UBlueprintCameraNodeEvaluator::TeardownExecution()
```

AST · строки 226–231

```
228 Записывает в VariableTable значение FBlueprintCameraEvaluationDataRef()
229 Записывает в CameraData значение FBlueprintCameraEvaluationDataRef()
230 Записывает в CurrentContext значение nullptr
```

<a id="sym-106135"></a>

## UBlueprintCameraNodeEvaluator::FindEvaluationContextOwnerActor

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 233 · function

```
AActor * UBlueprintCameraNodeEvaluator::FindEvaluationContextOwnerActor(TSubclassOf<AActor> ActorClass) const
```

AST · строки 233–261

```
235 Если (CurrentContext)
237   Объявляет — AActor* OwnerActor = nullptr;
239   Если (UActorComponent* ContextOwnerAsComponent = Cast<UActorComponent>(CurrentContext->GetOwner()))
241     Записывает в OwnerActor значение ContextOwnerAsComponent->GetOwner()
243   Иначе
243     Если (AActor* ContextOwnerAsActor = Cast<AActor>(CurrentContext->GetOwner()))
245       Записывает в OwnerActor значение ContextOwnerAsActor
248   Если (OwnerActor && (!ActorClass || OwnerActor->IsA(ActorClass)))
250     Возвращает OwnerActor
252   Возвращает nullptr
254 Иначе
256   Вызывает FFrame::KismetExecutionMessage( TEXT("Can't access evaluation context outside of RunCameraDirector"), ELogVerbosity::Error)
259   Возвращает nullptr
```

<a id="sym-106136"></a>

## UBlueprintCameraNodeEvaluator::GetCurrentCameraPose

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 263 · function

```
FBlueprintCameraPose UBlueprintCameraNodeEvaluator::GetCurrentCameraPose() const
```

Возвращает результат UBlueprintCameraEvaluationDataFunctionLibrary::GetCameraPose с аргументами CameraData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–266

```
265 Возвращает UBlueprintCameraEvaluationDataFunctionLibrary::GetCameraPose(CameraData)
```

<a id="sym-106137"></a>

## UBlueprintCameraNodeEvaluator::SetCurrentCameraPose

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 268 · function

```
void UBlueprintCameraNodeEvaluator::SetCurrentCameraPose(const FBlueprintCameraPose & InCameraPose)
```

Передаёт управление UBlueprintCameraEvaluationDataFunctionLibrary::SetCameraPose с аргументами CameraData, InCameraPose. Сам вызов записан как отдельная инструкция.

AST · строки 268–271

```
270 Вызывает UBlueprintCameraEvaluationDataFunctionLibrary::SetCameraPose(CameraData, InCameraPose)
```

<a id="sym-106138"></a>

## UBlueprintCameraNodeEvaluator::SetDefaultOwningCameraRigParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 273 · function

```
void UBlueprintCameraNodeEvaluator::SetDefaultOwningCameraRigParameters(FBlueprintCameraEvaluationDataRef TargetCameraData) const
```

AST · строки 273–283

```
275 Объявляет — using namespace UE::Cameras;
277 Если (FCameraNodeEvaluationResult* Result = TargetCameraData.GetResult())
279   Объявляет — const UCameraRigAsset* OwningCameraRig = BlueprintNode->GetTypedOuter<UCameraRigAsset>();
280   Объявляет — FCameraObjectInterfaceParameterOverrideHelper Helper(*Result);
281   Вызывает Helper.ApplyParameterDefaults(OwningCameraRig)
```

<a id="sym-106139"></a>

## UBlueprintCameraNodeEvaluator::GetCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 285 · function

```
UCameraRigAsset * UBlueprintCameraNodeEvaluator::GetCameraRig() const
```

AST · строки 285–288

```
287 Возвращает BlueprintNode->GetTypedOuter<UCameraRigAsset>()
```

<a id="sym-106140"></a>

## UBlueprintCameraNodeEvaluator::GetPlayerController

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 290 · function

```
APlayerController * UBlueprintCameraNodeEvaluator::GetPlayerController() const
```

AST · строки 290–298

```
292 Если (CurrentContext)
294   Возвращает CurrentContext->GetPlayerController()
297 Возвращает nullptr
```

<a id="sym-106141"></a>

## UBlueprintCameraNodeEvaluator::GetWorld

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 300 · function

```
UWorld * UBlueprintCameraNodeEvaluator::GetWorld() const
```

AST · строки 300–326

```
302 Если (UWorld* CachedWorld = WeakCachedWorld.Get())
304   Возвращает CachedWorld
307 Если (HasAllFlags(RF_ClassDefaultObject))
309   Возвращает nullptr
312 Объявляет — UObject* Outer = GetOuter();
313 Цикл с условием — while (Outer)
315   Объявляет — UWorld* World = Outer->GetWorld();
316   Если (World)
318     Записывает в WeakCachedWorld значение World
319     Возвращает World
322   Записывает в Outer значение Outer->GetOuter()
325 Возвращает nullptr
```

<a id="sym-106142"></a>

## UBlueprintCameraNode::UBlueprintCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 328 · function

```
UBlueprintCameraNode::UBlueprintCameraNode(const FObjectInitializer & ObjInit)
```

AST · строки 328–334

```
329 Инициализирует — : Super(ObjInit)
331 Ветка препроцессора — #if WITH_EDITOR
332   Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddUObject(this, &UBlueprintCameraNode::OnObjectsReplaced)
```

<a id="sym-106143"></a>

## UBlueprintCameraNode::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 336 · function

```
void UBlueprintCameraNode::PostLoad()
```

AST · строки 336–349

```
338 Вызывает Super::PostLoad()
340 Если (CameraNodeEvaluatorClass_DEPRECATED)
342   Записывает в CameraNodeEvaluatorTemplate значение NewObject<UBlueprintCameraNodeEvaluator>( this, CameraNodeEvaluatorClass_DEPRECATED, NAME_None, RF_Transactional)
345   Вызывает RebuildOverrides()
347   Записывает в CameraNodeEvaluatorClass_DEPRECATED значение nullptr
```

<a id="sym-106144"></a>

## UBlueprintCameraNode::BeginDestroy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 351 · function

```
void UBlueprintCameraNode::BeginDestroy()
```

AST · строки 351–358

```
353 Ветка препроцессора — #if WITH_EDITOR
354   Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
357 Вызывает Super::BeginDestroy()
```

<a id="sym-106145"></a>

## UBlueprintCameraNode::RebuildOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 360 · function

```
void UBlueprintCameraNode::RebuildOverrides()
```

AST · строки 360–596

```
362 Объявляет — using namespace UE::Cameras::Internal;
365 Если (!CameraNodeEvaluatorTemplate)
367   Если (CameraNodeEvaluatorOverrides.HasAnyParameters())
369     Вызывает Modify()
371     Вызывает CameraNodeEvaluatorOverrides.Reset()
373   Завершает вызов без значения
377 Объявляет — TMap<FName, UCameraVariableAsset*> OldOverrideVariableMap;
378 Объявляет — TMap<FName, FCameraVariableID> OldOverrideVariableIDMap;
379 Перебор — for (const FCustomCameraNodeBlendableParameter& OldOverride : CameraNodeEvaluatorOverrides.BlendableParameters)
381   Если (OldOverride.OverrideVariable)
383     Вызывает OldOverrideVariableMap.Add(OldOverride.ParameterName, OldOverride.OverrideVariable)
385   Если (OldOverride.OverrideVariableID)
387     Вызывает OldOverrideVariableIDMap.Add(OldOverride.ParameterName, OldOverride.OverrideVariableID)
390 Объявляет — TMap<FName, FCameraContextDataID> OldOverrideDataIDMap;
391 Перебор — for (const FCustomCameraNodeDataParameter& OldOverride : CameraNodeEvaluatorOverrides.DataParameters)
393   Если (OldOverride.OverrideDataID)
395     Вызывает OldOverrideDataIDMap.Add(OldOverride.ParameterName, OldOverride.OverrideDataID)
402 Объявляет — FCustomCameraNodeParameters NewOverrides;
404 Цикл — for (TFieldIterator<FProperty> PropertyIt(CameraNodeEvaluatorTemplate->GetClass()); PropertyIt; ++PropertyIt)
406   Операция — FProperty* Property(*PropertyIt)
408   Если (!Property->GetOwnerClass()->HasAnyClassFlags(CLASS_CompiledFromBlueprint))
410     Переходит к следующей итерации — continue;
412   Если (Property->HasAnyPropertyFlags(CPF_EditorOnly | CPF_Protected | CPF_DisableEditOnInstance))
414     Переходит к следующей итерации — continue;
416   Если (!Property->HasAnyPropertyFlags(CPF_Edit))
418     Переходит к следующей итерации — continue;
421   Объявляет — bool bIsBlendableProperty = false;
422   Объявляет — ECameraVariableType BlendablePropertyType = ECameraVariableType::Boolean;
424   Объявляет — bool bIsDataProperty = false;
425   Объявляет — ECameraContextDataType DataPropertyType = ECameraContextDataType::Name;
426   Объявляет — ECameraContextDataContainerType DataPropertyContainerType = ECameraContextDataContainerType::None;
427   Объявляет — const UObject* DataPropertyTypeObject = nullptr;
429   Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
431     Записывает в bIsBlendableProperty значение true
432     Записывает в BlendablePropertyType значение ECameraVariableType::Boolean
434   Иначе
434     Если (FIntProperty* Int32Property = CastField<FIntProperty>(Property))
436       Записывает в bIsBlendableProperty значение true
437       Записывает в BlendablePropertyType значение ECameraVariableType::Integer32
439     Иначе
439       Если (FFloatProperty* FloatProperty = CastField<FFloatProperty>(Property))
441         Записывает в bIsBlendableProperty значение true
442         Записывает в BlendablePropertyType значение ECameraVariableType::Float
444       Иначе
444         Если (FDoubleProperty* DoubleProperty = CastField<FDoubleProperty>(Property))
446           Записывает в bIsBlendableProperty значение true
447           Записывает в BlendablePropertyType значение ECameraVariableType::Double
449         Иначе
449           Если (FStructProperty* StructProperty = CastField<FStructProperty>(Property))
451             Если (StructProperty->Struct == TVariantStructure<FVector2f>::Get())
453               Записывает в bIsBlendableProperty значение true
454               Записывает в BlendablePropertyType значение ECameraVariableType::Vector2f
456             Иначе
456               Если (StructProperty->Struct == TBaseStructure<FVector2D>::Get())
458                 Записывает в bIsBlendableProperty значение true
459                 Записывает в BlendablePropertyType значение ECameraVariableType::Vector2d
461               Иначе
461                 Если (StructProperty->Struct == TVariantStructure<FVector3f>::Get())
463                   Записывает в bIsBlendableProperty значение true
464                   Записывает в BlendablePropertyType значение ECameraVariableType::Vector3f
466                 Иначе
466                   Если (StructProperty->Struct == TBaseStructure<FVector>::Get())
468                     Записывает в bIsBlendableProperty значение true
469                     Записывает в BlendablePropertyType значение ECameraVariableType::Vector3d
471                   Иначе
471                     Если (StructProperty->Struct == TVariantStructure<FVector4f>::Get())
473                       Записывает в bIsBlendableProperty значение true
474                       Записывает в BlendablePropertyType значение ECameraVariableType::Vector4f
476                     Иначе
476                       Если (StructProperty->Struct == TBaseStructure<FVector4>::Get())
478                         Записывает в bIsBlendableProperty значение true
479                         Записывает в BlendablePropertyType значение ECameraVariableType::Vector4d
481                       Иначе
481                         Если (StructProperty->Struct == TVariantStructure<FRotator3f>::Get())
483                           Записывает в bIsBlendableProperty значение true
484                           Записывает в BlendablePropertyType значение ECameraVariableType::Rotator3f
486                         Иначе
486                           Если (StructProperty->Struct == TBaseStructure<FRotator>::Get())
488                             Записывает в bIsBlendableProperty значение true
489                             Записывает в BlendablePropertyType значение ECameraVariableType::Rotator3d
491                           Иначе
491                             Если (StructProperty->Struct == TVariantStructure<FTransform3f>::Get())
493                               Записывает в bIsBlendableProperty значение true
494                               Записывает в BlendablePropertyType значение ECameraVariableType::Transform3f
496                             Иначе
496                               Если (StructProperty->Struct == TBaseStructure<FTransform>::Get())
498                                 Записывает в bIsBlendableProperty значение true
499                                 Записывает в BlendablePropertyType значение ECameraVariableType::Transform3d
502                               Иначе
504                                 Записывает в bIsDataProperty значение true
505                                 Записывает в DataPropertyType значение ECameraContextDataType::Struct
506                                 Записывает в DataPropertyTypeObject значение StructProperty->Struct
509           Иначе
509             Если (FNameProperty* NameProperty = CastField<FNameProperty>(Property))
511               Записывает в bIsDataProperty значение true
512               Записывает в DataPropertyType значение ECameraContextDataType::Name
514             Иначе
514               Если (FStrProperty* StringProperty = CastField<FStrProperty>(Property))
516                 Записывает в bIsDataProperty значение true
517                 Записывает в DataPropertyType значение ECameraContextDataType::String
519               Иначе
519                 Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
521                   Записывает в bIsDataProperty значение true
522                   Записывает в DataPropertyType значение ECameraContextDataType::Enum
523                   Записывает в DataPropertyTypeObject значение EnumProperty->GetEnum()
525                 Иначе
525                   Если (FClassProperty* ClassProperty = CastField<FClassProperty>(Property))
527                     Записывает в bIsDataProperty значение true
528                     Записывает в DataPropertyType значение ECameraContextDataType::Class
529                     Записывает в DataPropertyTypeObject значение ClassProperty->MetaClass
531                   Иначе
531                     Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
533                       Записывает в bIsDataProperty значение true
534                       Записывает в DataPropertyType значение ECameraContextDataType::Object
535                       Записывает в DataPropertyTypeObject значение ObjectProperty->PropertyClass
538   Если (bIsBlendableProperty)
540     Объявляет — FCustomCameraNodeBlendableParameter NewOverride;
541     Записывает в NewOverride.ParameterName значение Property->GetFName()
542     Записывает в NewOverride.VariableType значение BlendablePropertyType
546     Объявляет — UCameraVariableAsset* OldOverrideVariable = nullptr;
547     Вызывает OldOverrideVariableMap.RemoveAndCopyValue(NewOverride.ParameterName, OldOverrideVariable)
548     Если (OldOverrideVariable && OldOverrideVariable->GetVariableType() == BlendablePropertyType)
550       Записывает в NewOverride.OverrideVariable значение OldOverrideVariable
552     Объявляет — FCameraVariableID OldOverrideVariableID;
553     Вызывает OldOverrideVariableIDMap.RemoveAndCopyValue(NewOverride.ParameterName, OldOverrideVariableID)
554     Если (OldOverrideVariableID)
556       Записывает в NewOverride.OverrideVariableID значение OldOverrideVariableID
559     Вызывает NewOverrides.BlendableParameters.Add(NewOverride)
561   Иначе
561     Если (bIsDataProperty)
563       Объявляет — FCustomCameraNodeDataParameter NewOverride;
564       Записывает в NewOverride.ParameterName значение Property->GetFName()
565       Записывает в NewOverride.DataType значение DataPropertyType
566       Записывает в NewOverride.DataTypeObject значение DataPropertyTypeObject
570       Объявляет — FCameraContextDataID OldOverrideDataID;
571       Вызывает OldOverrideDataIDMap.RemoveAndCopyValue(NewOverride.ParameterName, OldOverrideDataID)
572       Если (OldOverrideDataID)
574         Записывает в NewOverride.OverrideDataID значение OldOverrideDataID
577       Вызывает NewOverrides.DataParameters.Add(NewOverride)
579     Иначе
581       Вызывает UE_LOGF( LogCameraSystem, Warning, "Property '%ls' on Blueprint camera node evaluator class '%ls' cannot be exposed as " "neither a blendable or data parameter. The property type is not (yet) supported.", *Property->GetName(), *CameraNodeEvaluatorTemplate->GetClass()->GetName())
590 Если (NewOverrides != CameraNodeEvaluatorOverrides)
592   Вызывает Modify()
594   Записывает в CameraNodeEvaluatorOverrides значение NewOverrides
```

<a id="sym-106146"></a>

## UBlueprintCameraNode::OnPreBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 598 · function

```
void UBlueprintCameraNode::OnPreBuild(FCameraBuildContext & BuildContext)
```

Передаёт управление RebuildOverrides без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 598–601

```
600 Вызывает RebuildOverrides()
```

<a id="sym-106147"></a>

## UBlueprintCameraNode::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 603 · function

```
void UBlueprintCameraNode::OnBuild(FCameraObjectBuildContext & BuildContext)
```

AST · строки 603–612

```
605 Если (!CameraNodeEvaluatorTemplate)
607   Вызывает BuildContext.BuildLog.AddMessage( EMessageSeverity::Error, this, LOCTEXT("MissingBlueprintEvaluatorTemplate", "No evaluator Blueprint is set."))
610   Завершает вызов без значения
```

<a id="sym-106148"></a>

## UBlueprintCameraNode::GetCustomCameraNodeParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 614 · function

```
void UBlueprintCameraNode::GetCustomCameraNodeParameters(FCameraNodeParameterInfos & OutParameterInfos)
```

AST · строки 614–648

```
616 Объявляет — using namespace UE::Cameras::Internal;
618 Если (!CameraNodeEvaluatorTemplate)
620   Завершает вызов без значения
623 Объявляет — const UClass* CameraNodeEvaluatorClass = CameraNodeEvaluatorTemplate->GetClass();
625 Перебор — for (FCustomCameraNodeBlendableParameter& BlendableParameter : CameraNodeEvaluatorOverrides.BlendableParameters)
627   Объявляет — FProperty* BlendableProperty = CameraNodeEvaluatorClass->FindPropertyByName(BlendableParameter.ParameterName);
628   Если (!BlendableProperty)
630     Переходит к следующей итерации — continue;
633   Объявляет — const void* DefaultValuePtr = BlendableProperty->ContainerPtrToValuePtr<void>(CameraNodeEvaluatorTemplate);
634   Вызывает OutParameterInfos.AddBlendableParameter(BlendableParameter, (const uint8*)DefaultValuePtr)
637 Перебор — for (FCustomCameraNodeDataParameter& DataParameter : CameraNodeEvaluatorOverrides.DataParameters)
639   Объявляет — FProperty* DataProperty = CameraNodeEvaluatorClass->FindPropertyByName(DataParameter.ParameterName);
640   Если (!DataProperty)
642     Переходит к следующей итерации — continue;
645   Объявляет — const void* DefaultValuePtr = DataProperty->ContainerPtrToValuePtr<void>(CameraNodeEvaluatorTemplate);
646   Вызывает OutParameterInfos.AddDataParameter(DataParameter, (const uint8*)DefaultValuePtr)
```

<a id="sym-106149"></a>

## UBlueprintCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 650 · function

```
FCameraNodeEvaluatorPtr UBlueprintCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 650–654

```
652 Объявляет — using namespace UE::Cameras;
653 Возвращает Builder.BuildEvaluator<FBlueprintCameraNodeEvaluator>()
```

<a id="sym-106150"></a>

## UBlueprintCameraNode::OnObjectsReplaced

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 658 · function

```
void UBlueprintCameraNode::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

AST · строки 658–669

```
660 Объявляет — UObject* NewEvaluatorTemplate = ReplacementMap.FindRef(CameraNodeEvaluatorTemplate);
661 Если (NewEvaluatorTemplate)
663   Записывает в CameraNodeEvaluatorTemplate значение CastChecked<UBlueprintCameraNodeEvaluator>(NewEvaluatorTemplate)
665   Вызывает RebuildOverrides()
667   Вызывает OnCustomCameraNodeParametersChanged(this)
```

<a id="sym-106151"></a>

## UBlueprintCameraNode::PostEditChangeProperty

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 671 · function

```
void UBlueprintCameraNode::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 671–681

```
673 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
675 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UBlueprintCameraNode, CameraNodeEvaluatorTemplate))
677   Вызывает RebuildOverrides()
679   Вызывает OnCustomCameraNodeParametersChanged(this)
```

<a id="sym-106152"></a>

## UBlueprintCameraNode::GetSupportFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 683 · function

```
EObjectTreeGraphObjectSupportFlags UBlueprintCameraNode::GetSupportFlags(FName InGraphName) const
```

AST · строки 683–686

```
685 Возвращает (Super::GetSupportFlags(InGraphName) | EObjectTreeGraphObjectSupportFlags::CustomTitle)
```

<a id="sym-106153"></a>

## UBlueprintCameraNode::GetGraphNodeName

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Nodes/Utility/BlueprintCameraNode.cpp, строка 688 · function

```
void UBlueprintCameraNode::GetGraphNodeName(FName InGraphName,FText & OutName) const
```

AST · строки 688–694

```
690 Объявляет — const UClass* EvaluatorBlueprintClass = CameraNodeEvaluatorTemplate ? CameraNodeEvaluatorTemplate->GetClass() : nullptr;
691 Объявляет — const FText EvaluatorBlueprintName = EvaluatorBlueprintClass ? EvaluatorBlueprintClass->GetDisplayNameText() : LOCTEXT("None", "None");
693 Записывает в OutName значение FText::Format(LOCTEXT("GraphNodeNameFormat", "Blueprint ({0})"), EvaluatorBlueprintName)
```

<a id="sym-106154"></a>

## UCameraAction::BuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraAction.cpp, строка 9 · function

```
FCameraActionEvaluatorPtr UCameraAction::BuildEvaluator(FCameraActionEvaluatorBuilder & Builder) const
```

AST · строки 9–15

```
11 Объявляет — using namespace UE::Cameras;
12 Объявляет — FCameraActionEvaluator* NewEvaluator = OnBuildEvaluator(Builder);
13 Вызывает NewEvaluator->SetPrivateCameraAction(this)
14 Возвращает NewEvaluator
```

<a id="sym-106155"></a>

## UE::Cameras::UE_GAMEPLAY_CAMERAS_DEFINE_RTTI

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionEvaluator.cpp, строка 10 · function

```
UE::Cameras::UE_GAMEPLAY_CAMERAS_DEFINE_RTTI(FCameraActionEvaluator)
```

Передаёт управление OnInitialize с аргументами Params, OutResult. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 10–15

```
14 Вызывает OnInitialize(Params, OutResult)
```

<a id="sym-106156"></a>

## UE::Cameras::FCameraActionEvaluator::Teardown

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionEvaluator.cpp, строка 17 · function

```
void UE::Cameras::FCameraActionEvaluator::Teardown(const FCameraActionEvaluatorTeardownParams & Params)
```

Передаёт управление OnTeardown с аргументами Params. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает OnTeardown(Params)
```

<a id="sym-106157"></a>

## UE::Cameras::FCameraActionEvaluator::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionEvaluator.cpp, строка 22 · function

```
void UE::Cameras::FCameraActionEvaluator::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 22–26

```
24 Вызывает Collector.AddReferencedObject(PrivateCameraAction)
25 Вызывает OnAddReferencedObjects(Collector)
```

<a id="sym-106158"></a>

## UE::Cameras::FCameraActionEvaluator::PreScopeRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionEvaluator.cpp, строка 28 · function

```
void UE::Cameras::FCameraActionEvaluator::PreScopeRun(const FCameraActionEvaluationParams & Params,FCameraActionEvaluationResult & OutResult)
```

Передаёт управление OnPreScopeRun с аргументами Params, OutResult. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает OnPreScopeRun(Params, OutResult)
```

<a id="sym-106159"></a>

## UE::Cameras::FCameraActionEvaluator::PostScopeRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionEvaluator.cpp, строка 33 · function

```
void UE::Cameras::FCameraActionEvaluator::PostScopeRun(const FCameraActionEvaluationParams & Params,FCameraActionEvaluationResult & OutResult)
```

Передаёт управление OnPostScopeRun с аргументами Params, OutResult. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает OnPostScopeRun(Params, OutResult)
```

<a id="sym-106160"></a>

## UE::Cameras::FCameraActionEvaluator::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionEvaluator.cpp, строка 38 · function

```
void UE::Cameras::FCameraActionEvaluator::Serialize(const FCameraActionEvaluatorSerializeParams & Params,FArchive & Ar)
```

Передаёт управление OnSerialize с аргументами Params, Ar. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает OnSerialize(Params, Ar)
```

<a id="sym-106161"></a>

## UE::Cameras::FCameraActionEvaluator::SetPrivateCameraAction

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionEvaluator.cpp, строка 43 · function

```
void UE::Cameras::FCameraActionEvaluator::SetPrivateCameraAction(TObjectPtr<const UCameraAction> InCameraAction)
```

Выполняет присваивание PrivateCameraAction из InCameraAction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в PrivateCameraAction значение InCameraAction
```

<a id="sym-106162"></a>

## UE::Cameras::FCameraActionEvaluator::SetActionEvaluatorFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionEvaluator.cpp, строка 48 · function

```
void UE::Cameras::FCameraActionEvaluator::SetActionEvaluatorFlags(ECameraActionEvaluatorFlags InFlags)
```

Выполняет присваивание PrivateFlags из InFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–51

```
50 Записывает в PrivateFlags значение InFlags
```

<a id="sym-106163"></a>

## UE::Cameras::FCameraActionEvaluator::AddActionEvaluatorFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionEvaluator.cpp, строка 53 · function

```
void UE::Cameras::FCameraActionEvaluator::AddActionEvaluatorFlags(ECameraActionEvaluatorFlags InFlags)
```

AST · строки 53–56

```
55 Обновляет PrivateFlags операцией |= с InFlags
```

<a id="sym-106164"></a>

## UE::Cameras::FCameraActionEvaluator::BuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionEvaluator.cpp, строка 60 · function

```
void UE::Cameras::FCameraActionEvaluator::BuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

Передаёт управление OnBuildDebugBlocks с аргументами Params, Builder. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает OnBuildDebugBlocks(Params, Builder)
```

<a id="sym-106165"></a>

## UE::Cameras::FCameraActionScope::StartAction

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionScope.cpp, строка 19 · function

```
FCameraActionInstanceID UE::Cameras::FCameraActionScope::StartAction(const UCameraAction * InCameraAction)
```

AST · строки 19–34

```
21 Если (InCameraAction)
23   Объявляет — FCameraActionEvaluatorBuilder Builder;
24   Вызывает InCameraAction->BuildEvaluator(Builder)
25   Если (TSharedPtr<FCameraActionEvaluator> Evaluator = Builder.BuiltEvaluator)
27     Объявляет — FActionInfo& NewAction = Actions.Emplace_GetRef();
28     Записывает в NewAction.Evaluator значение Evaluator
29     Записывает в NewAction.InstanceID значение FCameraActionInstanceID(NextActionID++)
30     Возвращает NewAction.InstanceID
33 Возвращает FCameraActionInstanceID()
```

<a id="sym-106166"></a>

## UE::Cameras::FCameraActionScope::IsActionRunning

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionScope.cpp, строка 36 · function

```
bool UE::Cameras::FCameraActionScope::IsActionRunning(const FCameraActionInstanceID InInstanceID) const
```

AST · строки 36–42

```
38 Возвращает Actions.ContainsByPredicate([InInstanceID](const FActionInfo& Item) { return Item.InstanceID == InInstanceID; })
```

<a id="sym-106167"></a>

## UE::Cameras::FCameraActionScope::IsActionRunning::__anon45b1d7860102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionScope.cpp, строка 39 · function

```
UE::Cameras::FCameraActionScope::IsActionRunning::__anon45b1d7860102(const FActionInfo& Item)
```

Лямбда AST · строки 39–41

```
38 Захват лямбды — [InInstanceID]
40 Возвращает Item.InstanceID == InInstanceID
```

<a id="sym-106168"></a>

## UE::Cameras::FCameraActionScope::GetAction

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionScope.cpp, строка 44 · function

```
FCameraActionEvaluator * UE::Cameras::FCameraActionScope::GetAction(const FCameraActionInstanceID InInstanceID) const
```

AST · строки 44–55

```
46 Объявляет — const FActionInfo* ActionInfo = Actions.FindByPredicate([InInstanceID](const FActionInfo& Item) { return Item.InstanceID == InInstanceID; });
50 Если (ActionInfo)
52   Возвращает ActionInfo->Evaluator.Get()
54 Возвращает nullptr
```

<a id="sym-106169"></a>

## UE::Cameras::FCameraActionScope::GetAction::__anon45b1d7860202

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionScope.cpp, строка 47 · function

```
UE::Cameras::FCameraActionScope::GetAction::__anon45b1d7860202(const FActionInfo& Item)
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — [InInstanceID]
48 Возвращает Item.InstanceID == InInstanceID
```

<a id="sym-106170"></a>

## UE::Cameras::FCameraActionScope::StopAction

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionScope.cpp, строка 57 · function

```
bool UE::Cameras::FCameraActionScope::StopAction(const FCameraActionInstanceID InInstanceID)
```

AST · строки 57–71

```
59 Объявляет — const int32 Index = Actions.IndexOfByPredicate([InInstanceID](const FActionInfo& Item) { return Item.InstanceID == InInstanceID; });
63 Если (Index != INDEX_NONE)
65   Объявляет — FActionInfo& ActionInfo = Actions[Index];
66   Вызывает StopAction(ActionInfo)
67   Вызывает Actions.RemoveAt(Index)
68   Возвращает true
70 Возвращает false
```

<a id="sym-106171"></a>

## UE::Cameras::FCameraActionScope::StopAction::__anon45b1d7860302

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionScope.cpp, строка 60 · function

```
UE::Cameras::FCameraActionScope::StopAction::__anon45b1d7860302(const FActionInfo& Item)
```

Лямбда AST · строки 60–62

```
59 Захват лямбды — [InInstanceID]
61 Возвращает Item.InstanceID == InInstanceID
```

<a id="sym-106172"></a>

## UE::Cameras::FCameraActionScope::StopAction

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionScope.cpp, строка 73 · function

```
void UE::Cameras::FCameraActionScope::StopAction(FActionInfo & ActionInfo)
```

AST · строки 73–84

```
76 Если (ActionInfo.State == EActionState::Running && ActionInfo.Evaluator.IsValid())
78   Объявляет — FCameraActionEvaluatorTeardownParams Params;
79   Записывает в Params.Scope значение SharedThis(this)
80   Вызывает ActionInfo.Evaluator->Teardown(Params)
82 Вызывает ActionInfo.Evaluator.Reset()
83 Записывает в ActionInfo.State значение EActionState::Finished
```

<a id="sym-106173"></a>

## UE::Cameras::FCameraActionScope::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionScope.cpp, строка 86 · function

```
void UE::Cameras::FCameraActionScope::Initialize(const FCameraRigEvaluationInfo & CameraRigInfo)
```

AST · строки 86–95

```
90 Записывает в CameraRigInstanceID значение CameraRigInfo.InstanceID
91 Записывает в EvaluationContext значение CameraRigInfo.EvaluationContext
92 Записывает в CameraRig значение CameraRigInfo.CameraRig
93 Записывает в ChildResult значение CameraRigInfo.LastResult
94 Записывает в ChildEvaluator значение CameraRigInfo.RootEvaluator
```

<a id="sym-106174"></a>

## UE::Cameras::FCameraActionScope::GetCameraRigEvaluationInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionScope.cpp, строка 97 · function

```
FCameraRigEvaluationInfo UE::Cameras::FCameraActionScope::GetCameraRigEvaluationInfo() const
```

AST · строки 97–106

```
99 Объявляет — FCameraRigEvaluationInfo CameraRigEvaluationInfo( CameraRigInstanceID, EvaluationContext.Pin(), CameraRig, ChildResult, ChildEvaluator);
105 Возвращает CameraRigEvaluationInfo
```

<a id="sym-106175"></a>

## UE::Cameras::FCameraActionScope::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionScope.cpp, строка 108 · function

```
void UE::Cameras::FCameraActionScope::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 108–116

```
110 Вызывает Collector.AddReferencedObject(CameraRig)
112 Перебор — for (FActionInfo& ActionInfo : Actions)
114   Вызывает ActionInfo.Evaluator->AddReferencedObjects(Collector)
```

<a id="sym-106176"></a>

## UE::Cameras::FCameraActionScope::PreScopeRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionScope.cpp, строка 118 · function

```
void UE::Cameras::FCameraActionScope::PreScopeRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 118–152

```
120 Объявляет — FCameraActionEvaluationParams ActionParams(Params);
121 Записывает в ActionParams.Scope значение SharedThis(this)
123 Цикл — for (auto It = Actions.CreateIterator(); It; ++It)
125   Операция — FActionInfo& ActionInfo(*It)
126   Объявляет — FCameraActionEvaluationResult ActionResult(OutResult);
127   Если (!PrepareActionForRun(ActionInfo, ActionResult))
129     Вызывает StopAction(ActionInfo)
130     Вызывает It.RemoveCurrent()
131     Переходит к следующей итерации — continue;
135   Если (HasActionTimedOut(Params.DeltaTime, ActionInfo))
137     Вызывает StopAction(ActionInfo)
138     Вызывает It.RemoveCurrent()
139     Переходит к следующей итерации — continue;
142   Вызывает ActionInfo.Evaluator->PreScopeRun(ActionParams, ActionResult)
143   Если (ActionResult.bIsActionFinished)
145     Записывает в ActionInfo.State значение EActionState::Finished
146     Если (!Params.IsStatelessEvaluation())
148       Вызывает It.RemoveCurrent()
```

<a id="sym-106177"></a>

## UE::Cameras::FCameraActionScope::PostScopeRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionScope.cpp, строка 154 · function

```
void UE::Cameras::FCameraActionScope::PostScopeRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 154–179

```
156 Объявляет — FCameraActionEvaluationParams ActionParams(Params);
158 Цикл — for (auto It = Actions.CreateIterator(); It; ++It)
160   Операция — FActionInfo& ActionInfo(*It)
161   Объявляет — FCameraActionEvaluationResult ActionResult(OutResult);
162   Если (!PrepareActionForRun(ActionInfo, ActionResult))
164     Вызывает StopAction(ActionInfo)
165     Вызывает It.RemoveCurrent()
166     Переходит к следующей итерации — continue;
169   Вызывает ActionInfo.Evaluator->PostScopeRun(ActionParams, ActionResult)
170   Если (ActionResult.bIsActionFinished)
172     Записывает в ActionInfo.State значение EActionState::Finished
173     Если (!Params.IsStatelessEvaluation())
175       Вызывает It.RemoveCurrent()
```

<a id="sym-106178"></a>

## UE::Cameras::FCameraActionScope::PrepareActionForRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionScope.cpp, строка 181 · function

```
bool UE::Cameras::FCameraActionScope::PrepareActionForRun(FActionInfo & ActionInfo,FCameraActionEvaluationResult & OutResult)
```

AST · строки 181–197

```
183 Если (!ensure(ActionInfo.Evaluator))
185   Возвращает false
188 Если (ActionInfo.State == EActionState::Uninitialized)
190   Объявляет — FCameraActionEvaluatorInitializeParams InitParams;
191   Записывает в InitParams.Scope значение SharedThis(this)
192   Вызывает ActionInfo.Evaluator->Initialize(InitParams, OutResult)
193   Записывает в ActionInfo.State значение EActionState::Running
196 Возвращает ActionInfo.State == EActionState::Running
```

<a id="sym-106179"></a>

## UE::Cameras::FCameraActionScope::HasActionTimedOut

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionScope.cpp, строка 199 · function

```
bool UE::Cameras::FCameraActionScope::HasActionTimedOut(float DeltaTime,FActionInfo & ActionInfo)
```

AST · строки 199–208

```
201 Обновляет ActionInfo.ElapsedTime операцией += с DeltaTime
202 Объявляет — const UCameraAction* ActionData = ActionInfo.Evaluator->GetCameraAction();
203 Если (ensure(ActionData))
205   Возвращает (ActionData->TimeOut > 0.f && ActionInfo.ElapsedTime >= ActionData->TimeOut)
207 Возвращает true
```

<a id="sym-106180"></a>

## UE::Cameras::FCameraActionScope::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionScope.cpp, строка 210 · function

```
void UE::Cameras::FCameraActionScope::Serialize(const FCameraActionEvaluatorSerializeParams & Params,FArchive & Ar)
```

AST · строки 210–240

```
212 Объявляет — int32 NumActionsToSerialize = Actions.Num();
214 Если (Ar.IsSaving())
216   Объявляет — int32 NumActions = Actions.Num();
217   Операция — Ar << NumActions
219 Иначе
219   Если (Ar.IsLoading())
221     Объявляет — int32 LoadedNumActions = 0;
222     Операция — Ar << LoadedNumActions
224     Вызывает ensureMsgf( LoadedNumActions == Actions.Num(), TEXT("The number of actions changed since this action scope was serialized!"))
227     Записывает в NumActionsToSerialize значение LoadedNumActions
230 Цикл — for (int32 Index = 0; Index < NumActionsToSerialize; ++Index)
232   Объявляет — FActionInfo& ActionInfo(Actions[Index]);
233   Вызывает ActionInfo.Evaluator->Serialize(Params, Ar)
234   Операция — Ar << ActionInfo.InstanceID
236   Объявляет — uint8 RawState = (uint8)ActionInfo.State;
237   Операция — Ar << RawState
238   Записывает в ActionInfo.State значение (EActionState)RawState
```

<a id="sym-106181"></a>

## UE::Cameras::FCameraActionScopeDebugBlock::FCameraActionScopeDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionScope.cpp, строка 250 · prototype

```
UE::Cameras::FCameraActionScopeDebugBlock::FCameraActionScopeDebugBlock()
```

Явное объявление · строки 250–250

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-106182"></a>

## UE::Cameras::FCameraActionScopeDebugBlock::FCameraActionScopeDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionScope.cpp, строка 251 · prototype

```
UE::Cameras::FCameraActionScopeDebugBlock::FCameraActionScopeDebugBlock(const FString & InScopeCameraRigName)
```

Реализация для этой записи пока не установлена.

<a id="sym-106183"></a>

## UE::Cameras::FCameraActionScopeDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionScope.cpp, строка 256 · prototype

```
void UE::Cameras::FCameraActionScopeDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

[Разбор связанной реализации](symbols-0107.md#sym-106191)

Комментарий исходника

```
FCameraDebugBlock interface.
```

<a id="sym-106184"></a>

## UE::Cameras::FCameraActionScopeDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionScope.cpp, строка 257 · prototype

```
void UE::Cameras::FCameraActionScopeDebugBlock::OnSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0107.md#sym-106192)

<a id="sym-106185"></a>

## UE::Cameras::FCameraActionDebugBlock::FCameraActionDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionScope.cpp, строка 270 · prototype

```
UE::Cameras::FCameraActionDebugBlock::FCameraActionDebugBlock()
```

Явное объявление · строки 270–270

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-106186"></a>

## UE::Cameras::FCameraActionDebugBlock::FCameraActionDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionScope.cpp, строка 271 · prototype

```
UE::Cameras::FCameraActionDebugBlock::FCameraActionDebugBlock(const UCameraAction * InCameraAction)
```

Реализация для этой записи пока не установлена.

<a id="sym-106187"></a>

## UE::Cameras::FCameraActionDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionScope.cpp, строка 276 · prototype

```
void UE::Cameras::FCameraActionDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

[Разбор связанной реализации](symbols-0107.md#sym-106194)

Комментарий исходника

```
FCameraDebugBlock interface.
```

<a id="sym-106188"></a>

## UE::Cameras::FCameraActionDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionScope.cpp, строка 277 · prototype

```
void UE::Cameras::FCameraActionDebugBlock::OnSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0107.md#sym-106195)

<a id="sym-106189"></a>

## UE::Cameras::FCameraActionScope::BuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionScope.cpp, строка 284 · function

```
void UE::Cameras::FCameraActionScope::BuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

AST · строки 284–303

```
286 Объявляет — const FString CameraRigName = GetNameSafe(CameraRig);
287 Объявляет — FCameraActionScopeDebugBlock& DebugBlock = Builder.StartChildDebugBlock<FCameraActionScopeDebugBlock>(CameraRigName);
289 Перебор — for (const FActionInfo& ActionInfo : Actions)
291   Если (ActionInfo.Evaluator)
293     Объявляет — const UCameraAction* ActionData = ActionInfo.Evaluator->GetCameraAction();
294     Вызывает Builder.StartChildDebugBlock<FCameraActionDebugBlock>(ActionData)
296     Вызывает ActionInfo.Evaluator->BuildDebugBlocks(Params, Builder)
298     Вызывает Builder.EndChildDebugBlock()
302 Вызывает Builder.EndChildDebugBlock()
```

<a id="sym-106190"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionScope.cpp, строка 305 · function

```
UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK(FCameraActionScopeDebugBlock)
```

Границы Ctags · строки 305–310

```
309 Пустое тело функции.
```

<a id="sym-106191"></a>

## UE::Cameras::FCameraActionScopeDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionScope.cpp, строка 312 · function

```
void UE::Cameras::FCameraActionScopeDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 312–315

```
314 Вызывает Renderer.AddText(TEXT("%d action(s) for {cam_notice}%s{cam_default}"), GetChildren().Num(), *ScopeCameraRigName)
```

<a id="sym-106192"></a>

## UE::Cameras::FCameraActionScopeDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionScope.cpp, строка 317 · function

```
void UE::Cameras::FCameraActionScopeDebugBlock::OnSerialize(FArchive & Ar)
```

AST · строки 317–320

```
319 Операция — Ar << ScopeCameraRigName
```

<a id="sym-106193"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionScope.cpp, строка 323 · function

```
UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK(FCameraActionDebugBlock)
```

Границы Ctags · строки 323–328

```
327 Записывает в ActionClassName значение (InCameraAction ? InCameraAction->GetClass()->GetName() : TEXT("<no action>"))
```

<a id="sym-106194"></a>

## UE::Cameras::FCameraActionDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionScope.cpp, строка 330 · function

```
void UE::Cameras::FCameraActionDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 330–333

```
332 Вызывает Renderer.AddText(TEXT("{cam_passive}[%s]{cam_default} "), *ActionClassName)
```

<a id="sym-106195"></a>

## UE::Cameras::FCameraActionDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionScope.cpp, строка 335 · function

```
void UE::Cameras::FCameraActionDebugBlock::OnSerialize(FArchive & Ar)
```

AST · строки 335–338

```
337 Операция — Ar << ActionClassName
```

<a id="sym-106196"></a>

## UE::Cameras::UE_DEFINE_CAMERA_EVALUATION_SERVICE

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionService.cpp, строка 23 · function

```
UE::Cameras::UE_DEFINE_CAMERA_EVALUATION_SERVICE(FCameraActionService)
```

Границы Ctags · строки 23–31

```
27 Если (RootNodeEvaluator)
29   Вызывает RootNodeEvaluator->OnCameraRigEvent().RemoveAll(this)
```

<a id="sym-106197"></a>

## UE::Cameras::FCameraActionService::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionService.cpp, строка 33 · function

```
void UE::Cameras::FCameraActionService::OnInitialize(const FCameraEvaluationServiceInitializeParams & Params)
```

AST · строки 33–44

```
35 Вызывает SetEvaluationServiceFlags( ECameraEvaluationServiceFlags::NeedsPostCameraDirectorUpdate | ECameraEvaluationServiceFlags::NeedsPostUpdate)
39 Записывает в RootNodeEvaluator значение Params.Evaluator->GetRootNodeEvaluator()
40 Если (ensure(RootNodeEvaluator))
42   Вызывает RootNodeEvaluator->OnCameraRigEvent().AddRaw(this, &FCameraActionService::OnRootNodeCameraRigEvent)
```

<a id="sym-106198"></a>

## UE::Cameras::FCameraActionService::OnPostCameraDirectorUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionService.cpp, строка 46 · function

```
void UE::Cameras::FCameraActionService::OnPostCameraDirectorUpdate(const FCameraEvaluationServiceUpdateParams & Params,FCameraEvaluationServiceUpdateResult & OutResult)
```

AST · строки 46–83

```
48 Перебор — for (FActionSetInfo& ActionSet : ActionSets)
50   Если (!ensure(ActionSet.Data))
52     Переходит к следующей итерации — continue;
55   Если (ActionSet.bIsPending)
59     Объявляет — TSharedPtr<FCameraActionScope> ActionScope = RootNodeEvaluator->GetActiveCameraRigActionScope(true);
60     Если (ensure(ActionScope))
62       Объявляет — FCameraActionInstanceID NewInstanceID = ActionScope->StartAction(ActionSet.Data);
63       Если (ensure(NewInstanceID.IsValid()))
65         Вызывает ActionSet.Actions.Add(FActionInfo{ ActionScope, NewInstanceID })
68     Записывает в ActionSet.bIsPending значение false
70   Иначе
70     Если (bHasAnyNewActiveCameraRigs && ActionSet.Data->bPropagateToNewCameraRigs)
74       Объявляет — TSharedPtr<FCameraActionScope> ActionScope = RootNodeEvaluator->GetActiveCameraRigActionScope(true);
75       Если (ensure(ActionScope))
77         Вызывает CloneAction(ActionSet, ActionScope.ToSharedRef())
82 Записывает в bHasAnyNewActiveCameraRigs значение false
```

<a id="sym-106199"></a>

## UE::Cameras::FCameraActionService::OnPostUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionService.cpp, строка 85 · function

```
void UE::Cameras::FCameraActionService::OnPostUpdate(const FCameraEvaluationServiceUpdateParams & Params,FCameraEvaluationServiceUpdateResult & OutResult)
```

AST · строки 85–91

```
87 Если (Params.EvaluationType == ECameraNodeEvaluationType::Standard)
89   Вызывает CleanUpActions()
```

<a id="sym-106200"></a>

## UE::Cameras::FCameraActionService::OnTeardown

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionService.cpp, строка 93 · function

```
void UE::Cameras::FCameraActionService::OnTeardown(const FCameraEvaluationServiceTeardownParams & Params)
```

AST · строки 93–102

```
95 Если (ensure(RootNodeEvaluator))
97   Вызывает RootNodeEvaluator->OnCameraRigEvent().RemoveAll(this)
100 Записывает в RootNodeEvaluator значение nullptr
101 Вызывает ActionSets.Reset()
```

<a id="sym-106201"></a>

## UE::Cameras::FCameraActionService::OnRootNodeCameraRigEvent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionService.cpp, строка 104 · function

```
void UE::Cameras::FCameraActionService::OnRootNodeCameraRigEvent(const FRootCameraNodeCameraRigEvent & InEvent)
```

AST · строки 104–110

```
106 Если (InEvent.EventType == ERootCameraNodeCameraRigEventType::Activated && InEvent.EventLayer == ECameraRigLayer::Main)
108   Записывает в bHasAnyNewActiveCameraRigs значение true
```

<a id="sym-106202"></a>

## UE::Cameras::FCameraActionService::StartAction

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionService.cpp, строка 112 · function

```
FCameraActionInstanceID UE::Cameras::FCameraActionService::StartAction(const UCameraAction * CameraAction)
```

AST · строки 112–125

```
114 Если (!CameraAction)
116   Возвращает FCameraActionInstanceID()
119 Объявляет — FActionSetInfo& NewActionSet = ActionSets.Emplace_GetRef();
120 Записывает в NewActionSet.Data значение CameraAction
121 Записывает в NewActionSet.InstanceID значение FCameraActionInstanceID(NextActionSetID++)
122 Записывает в NewActionSet.bIsPending значение true
124 Возвращает NewActionSet.InstanceID
```

<a id="sym-106203"></a>

## UE::Cameras::FCameraActionService::IsActionRunning

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionService.cpp, строка 127 · function

```
bool UE::Cameras::FCameraActionService::IsActionRunning(const FCameraActionInstanceID InInstanceID) const
```

AST · строки 127–137

```
129 Если (InInstanceID.IsValid())
131   Возвращает ActionSets.ContainsByPredicate([InInstanceID](const FActionSetInfo& Item) { return Item.InstanceID == InInstanceID; })
136 Возвращает false
```

<a id="sym-106204"></a>

## UE::Cameras::FCameraActionService::IsActionRunning::__anon1825777d0102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionService.cpp, строка 132 · function

```
UE::Cameras::FCameraActionService::IsActionRunning::__anon1825777d0102(const FActionSetInfo& Item)
```

Лямбда AST · строки 132–134

```
131 Захват лямбды — [InInstanceID]
133 Возвращает Item.InstanceID == InInstanceID
```

<a id="sym-106205"></a>

## UE::Cameras::FCameraActionService::StopAction

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionService.cpp, строка 139 · function

```
bool UE::Cameras::FCameraActionService::StopAction(const FCameraActionInstanceID InInstanceID)
```

AST · строки 139–161

```
141 Объявляет — const int32 Index = ActionSets.IndexOfByPredicate([InInstanceID](const FActionSetInfo& Item) { return Item.InstanceID == InInstanceID; });
145 Если (Index != INDEX_NONE)
147   Объявляет — FActionSetInfo& ActionSet = ActionSets[Index];
148   Перебор — for (FActionInfo& Action : ActionSet.Actions)
150     Объявляет — TSharedPtr<FCameraActionScope> ActionScope = Action.ActionScope.Pin();
151     Если (ensure(ActionScope && Action.ActionID.IsValid()))
153       Объявляет — const bool bStopped = ActionScope->StopAction(Action.ActionID);
154       Вызывает ensure(bStopped)
157   Вызывает ActionSets.RemoveAt(Index)
158   Возвращает true
160 Возвращает false
```

<a id="sym-106206"></a>

## UE::Cameras::FCameraActionService::StopAction::__anon1825777d0202

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionService.cpp, строка 142 · function

```
UE::Cameras::FCameraActionService::StopAction::__anon1825777d0202(const FActionSetInfo& Item)
```

Лямбда AST · строки 142–144

```
141 Захват лямбды — [InInstanceID]
143 Возвращает Item.InstanceID == InInstanceID
```

<a id="sym-106207"></a>

## UE::Cameras::FCameraActionService::StopAllActionsOfClass

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionService.cpp, строка 163 · function

```
bool UE::Cameras::FCameraActionService::StopAllActionsOfClass(TSubclassOf<UCameraAction> InActionClass)
```

AST · строки 163–184

```
165 Объявляет — bool bAnyStopped = false;
166 Цикл — for (auto It = ActionSets.CreateIterator(); It; ++It)
168   Операция — FActionSetInfo& ActionSet(*It)
169   Если (ActionSet.Data && ActionSet.Data->IsA(InActionClass))
171     Перебор — for (FActionInfo& Action : ActionSet.Actions)
173       Если (TSharedPtr<FCameraActionScope> ActionScope = Action.ActionScope.Pin())
175         Объявляет — const bool bStopped = ActionScope->StopAction(Action.ActionID);
176         Вызывает ensure(bStopped)
177         Записывает в bAnyStopped значение true
180     Вызывает It.RemoveCurrent()
183 Возвращает bAnyStopped
```

<a id="sym-106208"></a>

## UE::Cameras::FCameraActionService::GetNumScopeActions

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionService.cpp, строка 186 · function

```
int32 UE::Cameras::FCameraActionService::GetNumScopeActions(const FCameraActionInstanceID InInstanceID) const
```

AST · строки 186–198

```
188 Объявляет — const int32 Index = ActionSets.IndexOfByPredicate([InInstanceID](const FActionSetInfo& Item) { return Item.InstanceID == InInstanceID; });
192 Если (Index != INDEX_NONE)
194   Объявляет — const FActionSetInfo& ActionSet = ActionSets[Index];
195   Возвращает ActionSet.Actions.Num()
197 Возвращает 0
```

<a id="sym-106209"></a>

## UE::Cameras::FCameraActionService::GetNumScopeActions::__anon1825777d0302

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionService.cpp, строка 189 · function

```
UE::Cameras::FCameraActionService::GetNumScopeActions::__anon1825777d0302(const FActionSetInfo& Item)
```

Лямбда AST · строки 189–191

```
188 Захват лямбды — [InInstanceID]
190 Возвращает Item.InstanceID == InInstanceID
```

<a id="sym-106210"></a>

## UE::Cameras::FCameraActionService::CloneAction

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionService.cpp, строка 200 · function

```
void UE::Cameras::FCameraActionService::CloneAction(FActionSetInfo & ActionSet,TSharedRef<FCameraActionScope> NewActionScope)
```

AST · строки 200–236

```
202 Если (!ensure(ActionSet.Actions.Num() > 0))
204   Завершает вызов без значения
207 Объявляет — const FActionInfo& ActiveAction = ActionSet.Actions.Last();
208 Объявляет — TSharedPtr<FCameraActionScope> ActiveActionScope = ActiveAction.ActionScope.Pin();
209 Если (!ensure(ActiveActionScope))
211   Завершает вызов без значения
214 Объявляет — FCameraActionEvaluator* ActiveEvaluator = ActiveActionScope->GetAction(ActiveAction.ActionID);
215 Если (!ensure(ActiveEvaluator))
217   Завершает вызов без значения
220 Объявляет — TArray<uint8> EvaluatorSnapshot;
221 Объявляет — FCameraActionEvaluatorSerializeParams Params;
223 Объявляет — FMemoryWriter Writer(EvaluatorSnapshot);
224 Вызывает ActiveEvaluator->Serialize(Params, Writer)
227 Объявляет — const FCameraActionInstanceID NewInstanceID = NewActionScope->StartAction(ActionSet.Data);
228 Объявляет — FCameraActionEvaluator* NewEvaluator = NewActionScope->GetAction(NewInstanceID);
229 Если (ensure(NewEvaluator))
231   Объявляет — FMemoryReader Reader(EvaluatorSnapshot);
232   Вызывает NewEvaluator->Serialize(Params, Reader)
234   Вызывает ActionSet.Actions.Add(FActionInfo{ NewActionScope, NewInstanceID })
```

<a id="sym-106211"></a>

## UE::Cameras::FCameraActionService::CleanUpActions

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionService.cpp, строка 238 · function

```
void UE::Cameras::FCameraActionService::CleanUpActions()
```

AST · строки 238–280

```
240 Цикл — for (auto SetIt = ActionSets.CreateIterator(); SetIt; ++SetIt)
242   Операция — FActionSetInfo& ActionSet(*SetIt)
244   Вызывает ensure(!ActionSet.bIsPending)
246   Цикл — for (auto ActionIt = ActionSet.Actions.CreateIterator(); ActionIt; ++ActionIt)
250     Операция — FActionInfo& ActionInfo(*ActionIt)
251     Если (TSharedPtr<FCameraActionScope> ActionScope = ActionInfo.ActionScope.Pin())
253       Если (!ActionScope->IsActionRunning(ActionInfo.ActionID))
255         Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,8,0)
256           Вызывает ActionIt.RemoveCurrent(EAllowShrinking::No)
257           Ветка препроцессора — #else
258             Вызывает ActionIt.RemoveCurrent()
262     Иначе
264       Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,8,0)
265         Вызывает ActionIt.RemoveCurrent(EAllowShrinking::No)
266         Ветка препроцессора — #else
267           Вызывает ActionIt.RemoveCurrent()
271   Если (ActionSet.Actions.IsEmpty())
273     Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,8,0)
274       Вызывает SetIt.RemoveCurrent(EAllowShrinking::No)
275       Ветка препроцессора — #else
276         Вызывает SetIt.RemoveCurrent()
```

<a id="sym-106212"></a>

## UE::Cameras::FCameraActionServiceDebugBlock::FCameraActionServiceDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionService.cpp, строка 290 · prototype

```
UE::Cameras::FCameraActionServiceDebugBlock::FCameraActionServiceDebugBlock()
```

Явное объявление · строки 290–290

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-106213"></a>

## UE::Cameras::FCameraActionServiceDebugBlock::FCameraActionServiceDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionService.cpp, строка 291 · prototype

```
UE::Cameras::FCameraActionServiceDebugBlock::FCameraActionServiceDebugBlock(const FCameraActionService & InService)
```

Реализация для этой записи пока не установлена.

<a id="sym-106214"></a>

## UE::Cameras::FCameraActionServiceDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionService.cpp, строка 296 · prototype

```
void UE::Cameras::FCameraActionServiceDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

[Разбор связанной реализации](symbols-0107.md#sym-106219)

Комментарий исходника

```
FCameraDebugBlock interface.
```

<a id="sym-106215"></a>

## UE::Cameras::FCameraActionServiceDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionService.cpp, строка 297 · prototype

```
void UE::Cameras::FCameraActionServiceDebugBlock::OnSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0107.md#sym-106220)

<a id="sym-106216"></a>

## UE::Cameras::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionService.cpp, строка 320 · function

```
FArchive & UE::Cameras::operator <<(FArchive & Ar,FCameraActionServiceDebugBlock::FActionDebugInfo & Item)
```

Границы Ctags · строки 320–325

```
322 Операция — Ar << Item.ScopeCameraRigName
323 Операция — Ar << Item.ActionID
324 Возвращает Ar
```

<a id="sym-106217"></a>

## UE::Cameras::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionService.cpp, строка 327 · function

```
FArchive & UE::Cameras::operator <<(FArchive & Ar,FCameraActionServiceDebugBlock::FActionSetDebugInfo & Item)
```

Границы Ctags · строки 327–333

```
329 Операция — Ar << Item.ActionName
330 Операция — Ar << Item.Actions
331 Операция — Ar << Item.InstanceID
332 Возвращает Ar
```

<a id="sym-106218"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionService.cpp, строка 335 · function

```
UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK(FCameraActionServiceDebugBlock)
```

Границы Ctags · строки 335–359

```
339 Перебор — for (const FCameraActionService::FActionSetInfo& ActionSet : InService.ActionSets)
341   Объявляет — FActionSetDebugInfo& ActionSetDebugInfo = ActionSets.Emplace_GetRef();
342   Записывает в ActionSetDebugInfo.ActionName значение GetNameSafe(ActionSet.Data)
343   Записывает в ActionSetDebugInfo.InstanceID значение ActionSet.InstanceID
345   Перебор — for (const FCameraActionService::FActionInfo& Action : ActionSet.Actions)
347     Объявляет — FActionDebugInfo& ActionDebugInfo = ActionSetDebugInfo.Actions.Emplace_GetRef();
348     Записывает в ActionDebugInfo.ActionID значение Action.ActionID
349     Если (TSharedPtr<const FCameraActionScope> ActionScope = Action.ActionScope.Pin())
351       Записывает в ActionDebugInfo.ScopeCameraRigName значение GetNameSafe(ActionScope->GetCameraRig())
353     Иначе
355       Записывает в ActionDebugInfo.ScopeCameraRigName значение TEXT("None")
```

<a id="sym-106219"></a>

## UE::Cameras::FCameraActionServiceDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionService.cpp, строка 361 · function

```
void UE::Cameras::FCameraActionServiceDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 361–375

```
363 Перебор — for (const FActionSetDebugInfo& ActionSet : ActionSets)
365   Вызывает Renderer.AddText(TEXT("Action Set: {cam_notice}%s{cam_default}\n"), *ActionSet.ActionName)
366   Вызывает Renderer.AddIndent()
368   Перебор — for (const FActionDebugInfo& Action : ActionSet.Actions)
370     Вызывает Renderer.AddText(TEXT("Action Scope {cam_notice2}%s{cam_default}\n"), *Action.ScopeCameraRigName)
373   Вызывает Renderer.RemoveIndent()
```

<a id="sym-106220"></a>

## UE::Cameras::FCameraActionServiceDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionService.cpp, строка 377 · function

```
void UE::Cameras::FCameraActionServiceDebugBlock::OnSerialize(FArchive & Ar)
```

AST · строки 377–380

```
379 Операция — Ar << ActionSets
```

<a id="sym-106221"></a>

## UE::Cameras::FCameraActionService::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraActionService.cpp, строка 382 · function

```
void UE::Cameras::FCameraActionService::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

AST · строки 382–385

```
384 Вызывает Builder.AttachDebugBlock<FCameraActionServiceDebugBlock>(*this)
```

<a id="sym-106222"></a>

## UE::Cameras::UE_DEFINE_CAMERA_EVALUATION_SERVICE

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraModifierService.cpp, строка 13 · function

```
UE::Cameras::UE_DEFINE_CAMERA_EVALUATION_SERVICE(FCameraModifierService)
```

Границы Ctags · строки 13–21

```
17 Вызывает SetEvaluationServiceFlags(ECameraEvaluationServiceFlags::None)
19 Вызывает ensure(Evaluator == nullptr)
20 Записывает в Evaluator значение Params.Evaluator
```

<a id="sym-106223"></a>

## UE::Cameras::FCameraModifierService::OnTeardown

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraModifierService.cpp, строка 23 · function

```
void UE::Cameras::FCameraModifierService::OnTeardown(const FCameraEvaluationServiceTeardownParams & Params)
```

AST · строки 23–27

```
25 Вызывает ensure(Evaluator != nullptr)
26 Записывает в Evaluator значение nullptr
```

<a id="sym-106224"></a>

## UE::Cameras::FCameraModifierService::StartCameraModifierRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraModifierService.cpp, строка 29 · function

```
FCameraRigInstanceID UE::Cameras::FCameraModifierService::StartCameraModifierRig(const UCameraRigAsset * CameraRig,ECameraRigLayer Layer,int32 OrderKey)
```

AST · строки 29–34

```
31 Вызывает EnsureModifierContextCreated()
33 Возвращает StartCameraModifierRig(CameraRig, ModifierContext.ToSharedRef(), Layer, OrderKey)
```

<a id="sym-106225"></a>

## UE::Cameras::FCameraModifierService::StartCameraModifierRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraModifierService.cpp, строка 36 · function

```
FCameraRigInstanceID UE::Cameras::FCameraModifierService::StartCameraModifierRig(const UCameraRigAsset * CameraRig,TSharedRef<FCameraEvaluationContext> EvaluationContext,ECameraRigLayer Layer,int32 OrderKey)
```

AST · строки 36–48

```
38 Если (ensure(Evaluator))
40   Объявляет — FActivateCameraRigParams ActivateParams;
41   Записывает в ActivateParams.EvaluationContext значение EvaluationContext
42   Записывает в ActivateParams.CameraRig значение CameraRig
43   Записывает в ActivateParams.Layer значение Layer
44   Записывает в ActivateParams.OrderKey значение FirstBlendStackOrderKey + OrderKey
45   Возвращает Evaluator->GetRootNodeEvaluator()->ActivateCameraRig(ActivateParams)
47 Возвращает FCameraRigInstanceID()
```

<a id="sym-106226"></a>

## UE::Cameras::FCameraModifierService::StopCameraModifierRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraModifierService.cpp, строка 50 · function

```
void UE::Cameras::FCameraModifierService::StopCameraModifierRig(FCameraRigInstanceID CameraRigID,bool bImmediately)
```

AST · строки 50–59

```
52 Если (ensure(Evaluator))
54   Объявляет — FDeactivateCameraRigParams DeactivateParams;
55   Записывает в DeactivateParams.InstanceID значение CameraRigID
56   Записывает в DeactivateParams.bDeactiveImmediately значение bImmediately
57   Вызывает Evaluator->GetRootNodeEvaluator()->DeactivateCameraRig(DeactivateParams)
```

<a id="sym-106227"></a>

## UE::Cameras::FCameraModifierService::EnsureModifierContextCreated

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraModifierService.cpp, строка 61 · function

```
void UE::Cameras::FCameraModifierService::EnsureModifierContextCreated()
```

AST · строки 61–67

```
63 Если (!ModifierContext)
65   Записывает в ModifierContext значение MakeShared<FCameraEvaluationContext>()
```

<a id="sym-106228"></a>

## UE::Cameras::UE_DEFINE_CAMERA_EVALUATION_SERVICE

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraParameterSetterService.cpp, строка 8 · function

```
UE::Cameras::UE_DEFINE_CAMERA_EVALUATION_SERVICE(FCameraParameterSetterService)
```

Передаёт управление SetEvaluationServiceFlags с аргументами ECameraEvaluationServiceFlags::NeedsPreUpdate. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 8–13

```
12 Вызывает SetEvaluationServiceFlags(ECameraEvaluationServiceFlags::NeedsPreUpdate)
```

<a id="sym-106229"></a>

## UE::Cameras::FCameraParameterSetterService::OnPreUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraParameterSetterService.cpp, строка 15 · function

```
void UE::Cameras::FCameraParameterSetterService::OnPreUpdate(const FCameraEvaluationServiceUpdateParams & Params,FCameraEvaluationServiceUpdateResult & OutResult)
```

Передаёт управление UpdateCameraVariableSetters с аргументами Params.DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает UpdateCameraVariableSetters(Params.DeltaTime)
```

<a id="sym-106230"></a>

## UE::Cameras::FCameraParameterSetterService::StopCameraVariableSetter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraParameterSetterService.cpp, строка 20 · function

```
void UE::Cameras::FCameraParameterSetterService::StopCameraVariableSetter(const FCameraVariableSetterHandle & InHandle,bool bImmediately)
```

AST · строки 20–30

```
22 Если (VariableSetters.IsValidIndex(InHandle.Value))
24   Объявляет — FVariableSetterEntry& Entry(VariableSetters[InHandle.Value]);
25   Если (Entry.ThisHandle.SerialNumber == InHandle.SerialNumber)
27     Вызывает Entry.Setter->Stop(bImmediately)
```

<a id="sym-106231"></a>

## UE::Cameras::FCameraParameterSetterService::UpdateCameraVariableSetters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraParameterSetterService.cpp, строка 32 · function

```
void UE::Cameras::FCameraParameterSetterService::UpdateCameraVariableSetters(float DeltaTime)
```

AST · строки 32–50

```
34 Цикл — for (auto It = VariableSetters.CreateIterator(); It; ++It)
36   Операция — FVariableSetterEntry& Entry(*It)
37   Если (!Entry.Setter.IsValid())
39     Вызывает It.RemoveCurrent()
40     Переходит к следующей итерации — continue;
43   Вызывает Entry.Setter->Update(DeltaTime)
45   Если (!Entry.Setter->IsActive())
47     Вызывает It.RemoveCurrent()
```

<a id="sym-106232"></a>

## UE::Cameras::FCameraParameterSetterService::ApplyCameraVariableSetters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraParameterSetterService.cpp, строка 52 · function

```
void UE::Cameras::FCameraParameterSetterService::ApplyCameraVariableSetters(FCameraVariableTable & OutVariableTable)
```

AST · строки 52–58

```
54 Перебор — for (FVariableSetterEntry& Entry : VariableSetters)
56   Вызывает Entry.Setter->Apply(OutVariableTable)
```

<a id="sym-106233"></a>

## UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::StartCameraShake

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraShakeService.cpp, строка 29 · prototype

```
FCameraShakeInstanceID UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::StartCameraShake(const FStartCameraShakeParams & Params)
```

[Разбор связанной реализации](symbols-0107.md#sym-106245)

<a id="sym-106234"></a>

## UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::IsCameraShakePlaying

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraShakeService.cpp, строка 30 · prototype

```
bool UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::IsCameraShakePlaying(FCameraShakeInstanceID InInstanceID) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106246)

<a id="sym-106235"></a>

## UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::StopCameraShake

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraShakeService.cpp, строка 31 · prototype

```
bool UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::StopCameraShake(FCameraShakeInstanceID InInstanceID,bool bImmediately)
```

[Разбор связанной реализации](symbols-0107.md#sym-106248)

<a id="sym-106236"></a>

## UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::RequestCameraShakeThisFrame

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraShakeService.cpp, строка 32 · prototype

```
void UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::RequestCameraShakeThisFrame(const FStartCameraShakeParams & Params)
```

[Разбор связанной реализации](symbols-0107.md#sym-106250)

<a id="sym-106237"></a>

## UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraShakeService.cpp, строка 37 · prototype

```
FCameraNodeEvaluatorChildrenView UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::OnGetChildren()
```

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-106238"></a>

## UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraShakeService.cpp, строка 38 · prototype

```
void UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106252)

<a id="sym-106239"></a>

## UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraShakeService.cpp, строка 39 · prototype

```
void UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106253)

<a id="sym-106240"></a>

## UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::AddCameraShake

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraShakeService.cpp, строка 45 · prototype

```
FShakeEntry * UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::AddCameraShake(const FStartCameraShakeParams & Params)
```

[Разбор связанной реализации](symbols-0107.md#sym-106251)

<a id="sym-106241"></a>

## UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::InitializeEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraShakeService.cpp, строка 47 · prototype

```
void UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::InitializeEntry(FShakeEntry & NewEntry,const UCameraShakeAsset * CameraShake,TSharedPtr<const FCameraEvaluationContext> EvaluationContext)
```

[Разбор связанной реализации](symbols-0107.md#sym-106254)

<a id="sym-106242"></a>

## UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::InitializeEntryBlendOut

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraShakeService.cpp, строка 52 · prototype

```
bool UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::InitializeEntryBlendOut(FShakeEntry & Entry)
```

[Разбор связанной реализации](symbols-0107.md#sym-106255)

<a id="sym-106243"></a>

## UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::PopEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraShakeService.cpp, строка 54 · prototype

```
void UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::PopEntry(int32 EntryIndex)
```

[Разбор связанной реализации](symbols-0107.md#sym-106256)

<a id="sym-106244"></a>

## UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraShakeService.cpp, строка 96 · function

```
UE::Cameras::UE_DEFINE_CAMERA_NODE_EVALUATOR(FCameraShakeServiceCameraNodeEvaluator)
```

Границы Ctags · строки 96–106

```
100 Объявляет — FCameraNodeEvaluatorChildrenView ChildrenView;
101 Перебор — for (FShakeEntry& Entry : Entries)
103   Вызывает ChildrenView.Add(Entry.RootEvaluator)
105 Возвращает ChildrenView
```

<a id="sym-106245"></a>

## UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::StartCameraShake

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraShakeService.cpp, строка 108 · function

```
FCameraShakeInstanceID UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::StartCameraShake(const FStartCameraShakeParams & Params)
```

AST · строки 108–143

```
110 Если (!Params.CameraShake)
112   Возвращает FCameraShakeInstanceID()
117 Если (Params.CameraShake->bIsSingleInstance)
119   Объявляет — FShakeEntry* ExistingEntry = nullptr;
120   Перебор — for (FShakeEntry& Entry : Entries)
122     Если (Entry.CameraShake == Params.CameraShake)
124       Записывает в ExistingEntry значение &Entry
125       Выходит из ближайшего цикла или switch — break;
128   Если (ExistingEntry && ensure(ExistingEntry->RootEvaluator))
130     Объявляет — FCameraNodeShakeRestartParams RestartParams;
131     Вызывает ExistingEntry->RootEvaluator->RestartShake(RestartParams)
132     Возвращает ExistingEntry->EntryID
136 Объявляет — FShakeEntry* NewEntry = AddCameraShake(Params);
137 Если (NewEntry)
139   Записывает в NewEntry->bPersistentRequest значение true
140   Возвращает NewEntry->EntryID
142 Возвращает FCameraShakeInstanceID()
```

<a id="sym-106246"></a>

## UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::IsCameraShakePlaying

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraShakeService.cpp, строка 145 · function

```
bool UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::IsCameraShakePlaying(FCameraShakeInstanceID InInstanceID) const
```

AST · строки 145–152

```
147 Возвращает Entries.ContainsByPredicate( [InInstanceID](const FShakeEntry& Entry) { return Entry.EntryID == InInstanceID; })
```

<a id="sym-106247"></a>

## UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::IsCameraShakePlaying::__anonbcd9470b0102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraShakeService.cpp, строка 149 · function

```
UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::IsCameraShakePlaying::__anonbcd9470b0102(const FShakeEntry& Entry)
```

Лямбда AST · строки 149–151

```
148 Захват лямбды — [InInstanceID]
150 Возвращает Entry.EntryID == InInstanceID
```

<a id="sym-106248"></a>

## UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::StopCameraShake

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraShakeService.cpp, строка 154 · function

```
bool UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::StopCameraShake(FCameraShakeInstanceID InInstanceID,bool bImmediately)
```

AST · строки 154–178

```
156 Объявляет — const int32 EntryIndex = Entries.IndexOfByPredicate( [InInstanceID](const FShakeEntry& Entry) { return Entry.EntryID == InInstanceID; });
161 Если (EntryIndex != INDEX_NONE)
163   Если (bImmediately)
165     Вызывает PopEntry(EntryIndex)
167   Иначе
169     Объявляет — const bool bHasBlendOut = InitializeEntryBlendOut(Entries[EntryIndex]);
170     Если (!bHasBlendOut)
172       Вызывает PopEntry(EntryIndex)
175   Возвращает true
177 Возвращает false
```

<a id="sym-106249"></a>

## UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::StopCameraShake::__anonbcd9470b0202

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraShakeService.cpp, строка 158 · function

```
UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::StopCameraShake::__anonbcd9470b0202(const FShakeEntry& Entry)
```

Лямбда AST · строки 158–160

```
157 Захват лямбды — [InInstanceID]
159 Возвращает Entry.EntryID == InInstanceID
```

<a id="sym-106250"></a>

## UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::RequestCameraShakeThisFrame

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraShakeService.cpp, строка 180 · function

```
void UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::RequestCameraShakeThisFrame(const FStartCameraShakeParams & Params)
```

AST · строки 180–211

```
182 Если (!Params.CameraShake)
184   Завершает вызов без значения
188 Объявляет — bool bFoundShake = false;
189 Перебор — for (FShakeEntry& Entry : Entries)
191   Если (Entry.CameraShake == Params.CameraShake && !Entry.bPersistentRequest)
193     Операция — ++Entry.NumRequests
194     Записывает в bFoundShake значение true
195     Выходит из ближайшего цикла или switch — break;
199 Если (bFoundShake)
201   Завершает вызов без значения
205 Объявляет — FShakeEntry* NewEntry = AddCameraShake(Params);
206 Если (NewEntry)
208   Записывает в NewEntry->bPersistentRequest значение false
209   Записывает в NewEntry->NumRequests значение 1
```

<a id="sym-106251"></a>

## UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::AddCameraShake

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraShakeService.cpp, строка 213 · function

```
FCameraShakeServiceCameraNodeEvaluator::FShakeEntry * UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::AddCameraShake(const FStartCameraShakeParams & Params)
```

AST · строки 213–230

```
215 Вызывает ensure(Params.CameraShake)
217 Объявляет — FShakeEntry NewEntry;
218 Вызывает InitializeEntry(NewEntry, Params.CameraShake, ShakeContext)
220 Записывает в NewEntry.ShakeScale значение Params.ShakeScale
221 Записывает в NewEntry.PlaySpace значение Params.PlaySpace
222 Записывает в NewEntry.UserPlaySpaceMatrix значение FMatrix::Identity
223 Если (Params.PlaySpace == ECameraShakePlaySpace::UserDefined)
225   Записывает в NewEntry.UserPlaySpaceMatrix значение FRotationMatrix(Params.UserPlaySpaceRotation)
228 Объявляет — const int32 AddedIndex = Entries.Add(MoveTemp(NewEntry));
229 Возвращает &Entries[AddedIndex]
```

<a id="sym-106252"></a>

## UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraShakeService.cpp, строка 232 · function

```
void UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST · строки 232–237

```
234 Записывает в OwningEvaluator значение Params.Evaluator
235 Записывает в ShakeContext значение Params.EvaluationContext
236 Записывает в BlendedParameters значение OwningEvaluator->GetRootNodeEvaluator()->GetBlendedParameters()
```

<a id="sym-106253"></a>

## UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraShakeService.cpp, строка 239 · function

```
void UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

AST с фрагментами · строки 239–373

```
241 Объявляет — TArray<int32> EntriesToRemove;
243 Цикл — for (int32 Index = 0; Index < Entries.Num(); ++Index)
245   Объявляет — FShakeEntry& Entry(Entries[Index]);
248   Если (!Entry.bPersistentRequest && Entry.NumRequests == 0)
250     Вызывает EntriesToRemove.Add(Index)
251     Переходит к следующей итерации — continue;
255   Объявляет — TSharedPtr<const FCameraEvaluationContext> CurContext = Entry.EvaluationContext.Pin();
257   Объявляет — FCameraNodeEvaluationParams CurParams(Params);
258   Записывает в CurParams.EvaluationContext значение CurContext
259   Записывает в CurParams.bIsFirstFrame значение Entry.bIsFirstFrame
261   Операция — FCameraNodeEvaluationResult& CurResult(Entry.Result)
265   Записывает в CurResult.CameraPose значение OutResult.CameraPose
266   Вызывает CurResult.VariableTable.OverrideAll(OutResult.VariableTable)
267   Вызывает CurResult.ContextDataTable.OverrideAll(OutResult.ContextDataTable)
268   Вызывает CurResult.CameraRigJoints.OverrideAll(OutResult.CameraRigJoints)
269   Вызывает CurResult.PostProcessSettings.OverrideAll(OutResult.PostProcessSettings)
271   Объявляет — const FCameraNodeEvaluationResult& ContextResult(CurContext->GetInitialResult());
272   Записывает в CurResult.bIsCameraCut значение OutResult.bIsCameraCut || ContextResult.bIsCameraCut
273   Записывает в CurResult.bIsValid значение true
277   Если (BlendedParameters)
279     Вызывает CurResult.VariableTable.Override(*BlendedParameters, ECameraVariableTableFilter::KnownOnly)
283   Обновляет Entry.CurrentTime операцией += с Params.DeltaTime
286   Если (Entry.BlendEvaluator)
288     Вызывает Entry.BlendEvaluator->Run(CurParams, CurResult)
292   Объявляет — float CurTimeLeft = 0.f;
293   Если (Entry.RootEvaluator)
295     Вызывает Entry.RootEvaluator->Run(CurParams, CurResult)
297     Объявляет — FCameraNodeShakeParams ShakeParams(CurParams);
298     Записывает в ShakeParams.ShakeScale значение Entry.ShakeScale
299     Записывает в ShakeParams.PlaySpace значение Entry.PlaySpace
300     Записывает в ShakeParams.UserPlaySpaceMatrix значение Entry.UserPlaySpaceMatrix
302     Объявляет — FCameraNodeShakeResult ShakeResult(CurResult);
304     Вызывает Entry.RootEvaluator->ShakeResult(ShakeParams, ShakeResult)
306     Вызывает ShakeResult.ApplyDelta(ShakeParams)
308     Записывает в CurTimeLeft значение ShakeResult.ShakeTimeLeft
312   Записывает в Entry.NumRequests значение 0
316   Если (CurTimeLeft == 0)
318     Вызывает EntriesToRemove.Add(Index)
319     Переходит к следующей итерации — continue;
323   Если (Entry.BlendStatus != EBlendStatus::BlendOut && Entry.CameraShake->BlendOut && CurTimeLeft >= 0.f && CurTimeLeft < Entry.CameraShake->BlendOut->BlendTime.GetValue(CurResult.VariableTable))
328     Объявляет — const bool bHasBlendOut = InitializeEntryBlendOut(Entry);
329     Если (!bHasBlendOut)
331       Вызывает EntriesToRemove.Add(Index)
332       Переходит к следующей итерации — continue;
337   Если (Entry.BlendEvaluator)
339     Объявляет — FCameraNodeBlendParams BlendParams(Params, CurResult);
340     Объявляет — FCameraNodeBlendResult BlendResult(OutResult);
341     Вызывает Entry.BlendEvaluator->BlendResults(BlendParams, BlendResult)
343     Записывает в Entry.bIsBlendFull значение BlendResult.bIsBlendFull
344     Записывает в Entry.bIsBlendFinished значение BlendResult.bIsBlendFinished
346   Иначе
348     Вызывает OutResult.OverrideAll(CurResult)
352   Если (Entry.BlendStatus == EBlendStatus::BlendIn)
354     Если (Entry.bIsBlendFull && Entry.bIsBlendFinished)
356       Записывает в Entry.BlendStatus значение EBlendStatus::None
359   Иначе
359     Если (Entry.BlendStatus == EBlendStatus::BlendOut)
361       Если (Entry.bIsBlendFull && Entry.bIsBlendFinished)
363         Вызывает EntriesToRemove.Add(Index)
369 Цикл — for (int32 Index = EntriesToRemove.Num() - 1; Index >= 0; --Index)
371   Вызывает PopEntry(EntriesToRemove[Index])
```

<a id="sym-106254"></a>

## UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::InitializeEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraShakeService.cpp, строка 375 · function

```
void UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::InitializeEntry(FShakeEntry & NewEntry,const UCameraShakeAsset * CameraShake,TSharedPtr<const FCameraEvaluationContext> EvaluationContext)
```

AST · строки 375–435

```
381 Объявляет — FCameraNodeEvaluatorTreeBuildParams BuildParams;
382 Записывает в BuildParams.RootCameraNode значение CameraShake->RootNode
383 Записывает в BuildParams.AllocationInfo значение &CameraShake->AllocationInfo.EvaluatorInfo
384 Объявляет — FCameraNodeEvaluator* RootEvaluator = NewEntry.EvaluatorStorage.BuildEvaluatorTree(BuildParams);
387 Объявляет — FBlendCameraNodeEvaluator* BlendInEvaluator = nullptr;
388 Если (CameraShake->BlendIn)
390   Объявляет — FCameraNodeEvaluatorTreeBuildParams BlendBuildParams;
391   Записывает в BlendBuildParams.RootCameraNode значение CameraShake->BlendIn
392   Записывает в BlendInEvaluator значение NewEntry.EvaluatorStorage.BuildEvaluatorTree(BlendBuildParams)->CastThis<FBlendCameraNodeEvaluator>()
396 Вызывает NewEntry.Result.VariableTable.Initialize(CameraShake->AllocationInfo.VariableTableInfo)
397 Вызывает NewEntry.Result.ContextDataTable.Initialize(CameraShake->AllocationInfo.ContextDataTableInfo)
400 Объявляет — const FCameraNodeEvaluationResult& ContextResult = EvaluationContext->GetInitialResult();
401 Вызывает NewEntry.Result.VariableTable.OverrideAll(ContextResult.VariableTable, true)
402 Вызывает NewEntry.Result.ContextDataTable.OverrideAll(ContextResult.ContextDataTable)
405 Если (BlendInEvaluator)
407   Объявляет — FCameraNodeEvaluatorInitializeParams BlendInInitParams;
408   Записывает в BlendInInitParams.Evaluator значение OwningEvaluator
409   Записывает в BlendInInitParams.EvaluationContext значение EvaluationContext
410   Записывает в BlendInInitParams.Layer значение ECameraRigLayer::Visual
411   Вызывает BlendInEvaluator->Initialize(BlendInInitParams, NewEntry.Result)
413 Если (RootEvaluator)
415   Объявляет — FCameraNodeEvaluatorInitializeParams InitParams(&NewEntry.EvaluatorHierarchy);
416   Записывает в InitParams.Evaluator значение OwningEvaluator
417   Записывает в InitParams.EvaluationContext значение EvaluationContext
418   Записывает в InitParams.Layer значение ECameraRigLayer::Visual
419   Вызывает RootEvaluator->Initialize(InitParams, NewEntry.Result)
423 Записывает в NewEntry.EntryID значение FCameraShakeInstanceID(NextEntryID++)
424 Записывает в NewEntry.EvaluationContext значение EvaluationContext
425 Записывает в NewEntry.CameraShake значение CameraShake
426 Записывает в NewEntry.BlendEvaluator значение BlendInEvaluator
427 Записывает в NewEntry.BlendStatus значение (BlendInEvaluator != nullptr ? EBlendStatus::BlendIn : EBlendStatus::None)
428 Записывает в NewEntry.bIsBlendFull значение (BlendInEvaluator == nullptr)
429 Записывает в NewEntry.bIsBlendFinished значение (BlendInEvaluator == nullptr)
430 Записывает в NewEntry.bIsFirstFrame значение true
431 Если (RootEvaluator)
433   Записывает в NewEntry.RootEvaluator значение RootEvaluator->CastThisChecked<FShakeCameraNodeEvaluator>()
```

<a id="sym-106255"></a>

## UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::InitializeEntryBlendOut

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraShakeService.cpp, строка 437 · function

```
bool UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::InitializeEntryBlendOut(FShakeEntry & Entry)
```

AST · строки 437–494

```
439 Если (const USimpleFixedTimeBlendCameraNode* BlendOut = Entry.CameraShake->BlendOut)
442   Если (Entry.BlendStatus != EBlendStatus::BlendOut)
444     Объявляет — FCameraNodeEvaluatorBuilder BlendOutBuilder(Entry.EvaluatorStorage);
445     Объявляет — FCameraNodeEvaluatorBuildParams BlendOutBuildParams(BlendOutBuilder);
446     Объявляет — FBlendCameraNodeEvaluator* BlendOutEvaluator = BlendOutBuildParams.BuildEvaluatorAs<FBlendCameraNodeEvaluator>(BlendOut);
448     Объявляет — FCameraNodeEvaluatorInitializeParams BlendOutInitParams;
449     Записывает в BlendOutInitParams.Evaluator значение OwningEvaluator
450     Записывает в BlendOutInitParams.EvaluationContext значение Entry.EvaluationContext.Pin()
451     Записывает в BlendOutInitParams.Layer значение ECameraRigLayer::Visual
452     Вызывает BlendOutEvaluator->Initialize(BlendOutInitParams, Entry.Result)
457     Если (!BlendOutEvaluator->SetReversed(true))
459       Записывает в BlendOutEvaluator значение Entry.EvaluatorStorage.BuildEvaluator<FReverseBlendCameraNodeEvaluator>(BlendOutEvaluator)
461     Если (Entry.BlendStatus == EBlendStatus::BlendIn && ensure(Entry.BlendEvaluator))
463       Объявляет — FBlendCameraNodeEvaluator* OngoingBlend = Entry.BlendEvaluator;
465       Объявляет — FCameraNodeBlendInterruptionParams InterruptionParams;
466       Записывает в InterruptionParams.InterruptedBlend значение OngoingBlend
467       Если (!BlendOutEvaluator->InitializeFromInterruption(InterruptionParams))
469         Записывает в BlendOutEvaluator значение Entry.EvaluatorStorage.BuildEvaluator<FInterruptedBlendCameraNodeEvaluator>(BlendOutEvaluator, OngoingBlend)
474     Записывает в Entry.BlendEvaluator значение BlendOutEvaluator
476     Записывает в Entry.BlendStatus значение EBlendStatus::BlendOut
477     Записывает в Entry.bIsBlendFinished значение false
478     Записывает в Entry.bIsBlendFull значение false
482   Возвращает true
484 Иначе
487   Записывает в Entry.BlendEvaluator значение nullptr
488   Записывает в Entry.BlendStatus значение EBlendStatus::BlendOut
489   Записывает в Entry.bIsBlendFull значение true
490   Записывает в Entry.bIsBlendFinished значение true
492   Возвращает false
```

<a id="sym-106256"></a>

## UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::PopEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraShakeService.cpp, строка 496 · function

```
void UE::Cameras::FCameraShakeServiceCameraNodeEvaluator::PopEntry(int32 EntryIndex)
```

AST · строки 496–504

```
498 Если (!ensure(Entries.IsValidIndex(EntryIndex)))
500   Завершает вызов без значения
503 Вызывает Entries.RemoveAt(EntryIndex)
```

<a id="sym-106257"></a>

## UE::Cameras::UE_DEFINE_CAMERA_EVALUATION_SERVICE

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraShakeService.cpp, строка 506 · function

```
UE::Cameras::UE_DEFINE_CAMERA_EVALUATION_SERVICE(FCameraShakeService)
```

Границы Ctags · строки 506–514

```
510 Вызывает SetEvaluationServiceFlags(ECameraEvaluationServiceFlags::None)
512 Вызывает ensure(Evaluator == nullptr)
513 Записывает в Evaluator значение Params.Evaluator
```

<a id="sym-106258"></a>

## UE::Cameras::FCameraShakeService::OnTeardown

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraShakeService.cpp, строка 516 · function

```
void UE::Cameras::FCameraShakeService::OnTeardown(const FCameraEvaluationServiceTeardownParams & Params)
```

AST · строки 516–520

```
518 Вызывает ensure(Evaluator != nullptr)
519 Записывает в Evaluator значение nullptr
```

<a id="sym-106259"></a>

## UE::Cameras::FCameraShakeService::StartCameraShake

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraShakeService.cpp, строка 522 · function

```
FCameraShakeInstanceID UE::Cameras::FCameraShakeService::StartCameraShake(const FStartCameraShakeParams & Params)
```

AST · строки 522–532

```
524 Вызывает EnsureShakeContextCreated()
526 Если (ensure(ShakeEvaluator))
528   Возвращает ShakeEvaluator->StartCameraShake(Params)
531 Возвращает FCameraShakeInstanceID()
```

<a id="sym-106260"></a>

## UE::Cameras::FCameraShakeService::IsCameraShakePlaying

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraShakeService.cpp, строка 534 · function

```
bool UE::Cameras::FCameraShakeService::IsCameraShakePlaying(FCameraShakeInstanceID InInstanceID) const
```

AST · строки 534–541

```
536 Если (ShakeEvaluator)
538   Возвращает ShakeEvaluator->IsCameraShakePlaying(InInstanceID)
540 Возвращает false
```

<a id="sym-106261"></a>

## UE::Cameras::FCameraShakeService::StopCameraShake

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraShakeService.cpp, строка 543 · function

```
bool UE::Cameras::FCameraShakeService::StopCameraShake(FCameraShakeInstanceID InInstanceID,bool bImmediately)
```

AST · строки 543–550

```
545 Если (ShakeEvaluator)
547   Возвращает ShakeEvaluator->StopCameraShake(InInstanceID, bImmediately)
549 Возвращает false
```

<a id="sym-106262"></a>

## UE::Cameras::FCameraShakeService::RequestCameraShakeThisFrame

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraShakeService.cpp, строка 552 · function

```
void UE::Cameras::FCameraShakeService::RequestCameraShakeThisFrame(const FStartCameraShakeParams & Params)
```

AST · строки 552–560

```
554 Вызывает EnsureShakeContextCreated()
556 Если (ensure(ShakeEvaluator))
558   Вызывает ShakeEvaluator->RequestCameraShakeThisFrame(Params)
```

<a id="sym-106263"></a>

## UE::Cameras::FCameraShakeService::EnsureShakeContextCreated

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraShakeService.cpp, строка 562 · function

```
void UE::Cameras::FCameraShakeService::EnsureShakeContextCreated()
```

AST · строки 562–599

```
565 Если (!ShakeContext)
567   Записывает в ShakeContext значение MakeShared<FCameraEvaluationContext>()
568   Записывает в ShakeContext->GetInitialResult().bIsValid значение true
572 Если (!ShakeContainerRig)
574   Записывает в ShakeContainerRig значение NewObject<UCameraRigAsset>(GetTransientPackage(), TEXT("CameraShakeContainerRig"), RF_Transient)
575   Записывает в ShakeContainerRig->RootNode значение NewObject<UCameraShakeServiceCameraNode>(ShakeContainerRig, NAME_None, RF_Transient)
576   Вызывает ShakeContainerRig->BuildCameraRig()
580 Если (!ShakeEvaluator)
582   Объявляет — FRootCameraNodeEvaluator* RootEvaluator = Evaluator->GetRootNodeEvaluator();
584   Объявляет — FActivateCameraRigParams ActivateParams;
585   Записывает в ActivateParams.EvaluationContext значение ShakeContext
586   Записывает в ActivateParams.CameraRig значение ShakeContainerRig
587   Записывает в ActivateParams.Layer значение ECameraRigLayer::Visual
588   Объявляет — FCameraRigInstanceID InstanceID = RootEvaluator->ActivateCameraRig(ActivateParams);
590   Объявляет — FCameraRigEvaluationInfo ShakeContainerRigInfo;
591   Вызывает RootEvaluator->GetCameraRigInfo(InstanceID, ShakeContainerRigInfo)
593   Если (ShakeContainerRigInfo.RootEvaluator)
595     Записывает в ShakeEvaluator значение ShakeContainerRigInfo.RootEvaluator->CastThis<FCameraShakeServiceCameraNodeEvaluator>()
597   Вызывает ensure(ShakeEvaluator)
```

<a id="sym-106264"></a>

## UCameraShakeServiceCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/CameraShakeService.cpp, строка 603 · function

```
FCameraNodeEvaluatorPtr UCameraShakeServiceCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 603–607

```
605 Объявляет — using namespace UE::Cameras;
606 Возвращает Builder.BuildEvaluator<FCameraShakeServiceCameraNodeEvaluator>()
```

<a id="sym-106265"></a>

## UE::Cameras::UE_DEFINE_CAMERA_EVALUATION_SERVICE

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/OrientationInitializationService.cpp, строка 27 · function

```
UE::Cameras::UE_DEFINE_CAMERA_EVALUATION_SERVICE(FOrientationInitializationService)
```

Выполняет присваивание YawPitchPreservationOverride из InOrientation. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 27–32

```
31 Записывает в YawPitchPreservationOverride значение InOrientation
```

<a id="sym-106266"></a>

## UE::Cameras::FOrientationInitializationService::SetTargetPreservationOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/OrientationInitializationService.cpp, строка 34 · function

```
void UE::Cameras::FOrientationInitializationService::SetTargetPreservationOverride(const FVector3d & InTarget)
```

Выполняет присваивание TargetPreservationOverride из InTarget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–37

```
36 Записывает в TargetPreservationOverride значение InTarget
```

<a id="sym-106267"></a>

## UE::Cameras::FOrientationInitializationService::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/OrientationInitializationService.cpp, строка 39 · function

```
void UE::Cameras::FOrientationInitializationService::OnInitialize(const FCameraEvaluationServiceInitializeParams & Params)
```

AST · строки 39–46

```
41 Вызывает SetEvaluationServiceFlags( ECameraEvaluationServiceFlags::NeedsRootCameraNodeEvents | ECameraEvaluationServiceFlags::NeedsPostUpdate)
45 Записывает в Evaluator значение Params.Evaluator
```

<a id="sym-106268"></a>

## UE::Cameras::FOrientationInitializationService::OnPostUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/OrientationInitializationService.cpp, строка 48 · function

```
void UE::Cameras::FOrientationInitializationService::OnPostUpdate(const FCameraEvaluationServiceUpdateParams & Params,FCameraEvaluationServiceUpdateResult & OutResult)
```

AST · строки 48–65

```
50 Объявляет — TSharedPtr<FCameraEvaluationContext> ActiveContext = Params.Evaluator->GetEvaluationContextStack().GetActiveContext();
52 Записывает в bHasPreviousContextTransform значение false
53 Если (ActiveContext)
55   Объявляет — const FCameraNodeEvaluationResult& InitialResult = ActiveContext->GetInitialResult();
56   Записывает в PreviousContextLocation значение InitialResult.CameraPose.GetLocation()
57   Записывает в PreviousContextRotation значение InitialResult.CameraPose.GetRotation()
58   Записывает в bHasPreviousContextTransform значение true
61 Записывает в PreviousEvaluationContext значение ActiveContext
63 Вызывает YawPitchPreservationOverride.Reset()
64 Вызывает TargetPreservationOverride.Reset()
```

<a id="sym-106269"></a>

## UE::Cameras::FOrientationInitializationService::OnRootCameraNodeEvent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/OrientationInitializationService.cpp, строка 67 · function

```
void UE::Cameras::FOrientationInitializationService::OnRootCameraNodeEvent(const FRootCameraNodeCameraRigEvent & InEvent)
```

AST · строки 67–112

```
69 Если (InEvent.EventType == ERootCameraNodeCameraRigEventType::Activated && InEvent.EventLayer == ECameraRigLayer::Main)
71   Объявляет — ECameraRigInitialOrientation InitialOrientation = ECameraRigInitialOrientation::None;
73   Если (const UCameraRigAsset* NewCameraRig = InEvent.CameraRigInfo.CameraRig)
77     Объявляет — TArray<const UCameraRigAsset*> NewCombinedCameraRigs;
78     Вызывает UCombinedCameraRigsCameraNode::GetAllCombinationCameraRigs(NewCameraRig, NewCombinedCameraRigs)
79     Перебор — for (const UCameraRigAsset* NewCombinedCameraRig : NewCombinedCameraRigs)
81       Если (NewCombinedCameraRig->InitialOrientation != ECameraRigInitialOrientation::None)
83         Записывает в InitialOrientation значение NewCombinedCameraRig->InitialOrientation
84         Выходит из ближайшего цикла или switch — break;
89   Если (InEvent.Transition && InEvent.Transition->bOverrideInitialOrientation)
91     Записывает в InitialOrientation значение InEvent.Transition->InitialOrientation
94   Выбор ветви — switch (InitialOrientation)
96     Ветка ECameraRigInitialOrientation::ContextYawPitch
97       Вызывает TryInitializeContextYawPitch(InEvent.CameraRigInfo)
98       Выходит из ближайшего цикла или switch — break;
99     Ветка ECameraRigInitialOrientation::PreviousYawPitch
100       Вызывает TryPreserveYawPitch(InEvent.CameraRigInfo)
101       Выходит из ближайшего цикла или switch — break;
102     Ветка ECameraRigInitialOrientation::PreviousAbsoluteTarget
103       Вызывает TryPreserveTarget(InEvent.CameraRigInfo, false)
104       Выходит из ближайшего цикла или switch — break;
105     Ветка ECameraRigInitialOrientation::PreviousRelativeTarget
106       Вызывает TryPreserveTarget(InEvent.CameraRigInfo, true)
107       Выходит из ближайшего цикла или switch — break;
108     Ветка default
109       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-106270"></a>

## UE::Cameras::FOrientationInitializationService::TryInitializeContextYawPitch

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/OrientationInitializationService.cpp, строка 114 · function

```
void UE::Cameras::FOrientationInitializationService::TryInitializeContextYawPitch(const FCameraRigEvaluationInfo & CameraRigInfo)
```

AST · строки 114–139

```
116 Если (!CameraRigInfo.CameraRig)
118   Вызывает UE_LOGF(LogCameraSystem, Error, "Can't initialize orientation on invalid camera rig.")
119   Завершает вызов без значения
122 Если (!CameraRigInfo.EvaluationContext)
124   Вызывает UE_LOGF(LogCameraSystem, Error, "Can't initialize orientation on camera rig '%ls' with invalid evaluation context.", *CameraRigInfo.CameraRig->GetPathName())
126   Завершает вызов без значения
129 Объявляет — const FCameraNodeEvaluationResult& InitialResult = CameraRigInfo.EvaluationContext->GetInitialResult();
130 Если (!InitialResult.bIsValid)
132   Вызывает UE_LOGF(LogCameraSystem, Error, "Can't initialize orientation on camera rig '%ls' with invalid initial context result.", *CameraRigInfo.CameraRig->GetPathName())
134   Завершает вызов без значения
137 Объявляет — const FRotator3d& InitialRotation = InitialResult.CameraPose.GetRotation();
138 Вызывает TryInitializeYawPitch(CameraRigInfo, InitialRotation.Yaw, InitialRotation.Pitch)
```

<a id="sym-106271"></a>

## UE::Cameras::FOrientationInitializationService::TryPreserveYawPitch

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/OrientationInitializationService.cpp, строка 141 · function

```
void UE::Cameras::FOrientationInitializationService::TryPreserveYawPitch(const FCameraRigEvaluationInfo & CameraRigInfo)
```

AST · строки 141–162

```
143 Объявляет — const FCameraSystemEvaluationResult& LastResult = Evaluator->GetEvaluatedResult();
144 Если (!LastResult.bIsValid)
146   Вызывает UE_LOGF(LogCameraSystem, Error, "Can't initialize camera rig orientation when previous camera result is invalid.")
147   Завершает вызов без значения
150 Если (!CameraRigInfo.CameraRig)
152   Вызывает UE_LOGF(LogCameraSystem, Error, "Can't initialize camera rig orientation with invalid camera rig.")
153   Завершает вызов без значения
156 Объявляет — FRotator3d LastOrientation = LastResult.CameraPose.GetRotation();
157 Если (YawPitchPreservationOverride.IsSet())
159   Записывает в LastOrientation значение YawPitchPreservationOverride.GetValue()
161 Вызывает TryInitializeYawPitch(CameraRigInfo, LastOrientation.Yaw, LastOrientation.Pitch)
```

<a id="sym-106272"></a>

## UE::Cameras::FOrientationInitializationService::TryInitializeYawPitch

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/OrientationInitializationService.cpp, строка 164 · function

```
void UE::Cameras::FOrientationInitializationService::TryInitializeYawPitch(const FCameraRigEvaluationInfo & CameraRigInfo,TOptional<double> Yaw,TOptional<double> Pitch)
```

AST · строки 164–189

```
166 Если (!CameraRigInfo.RootEvaluator)
168   Вызывает UE_LOGF(LogCameraSystem, Error, "Can't initialize orientation on camera rig '%ls' because it has no evaluator.", *CameraRigInfo.CameraRig->GetPathName())
170   Завершает вызов без значения
173 Объявляет — FCameraOperationParams OperationParams;
174 Записывает в OperationParams.Evaluator значение Evaluator
175 Записывает в OperationParams.EvaluationContext значение CameraRigInfo.EvaluationContext
177 Объявляет — FYawPitchCameraOperation Operation;
178 Если (Yaw.IsSet())
180   Записывает в Operation.Yaw значение FConsumableDouble::Absolute(Yaw.GetValue())
182 Если (Pitch.IsSet())
184   Записывает в Operation.Pitch значение FConsumableDouble::Absolute(Pitch.GetValue())
187 Объявляет — FCameraNodeEvaluatorHierarchy CameraRigHierarchy(CameraRigInfo.RootEvaluator);
188 Вызывает CameraRigHierarchy.CallExecuteOperation(OperationParams, Operation)
```

<a id="sym-106273"></a>

## UE::Cameras::FOrientationInitializationService::TryPreserveTarget

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/OrientationInitializationService.cpp, строка 191 · function

```
void UE::Cameras::FOrientationInitializationService::TryPreserveTarget(const FCameraRigEvaluationInfo & CameraRigInfo,bool bUseRelativeTarget)
```

AST · строки 191–251

```
193 Объявляет — const FCameraSystemEvaluationResult& LastResult = Evaluator->GetEvaluatedResult();
194 Если (!LastResult.bIsValid)
198   Завершает вызов без значения
201 Если (!CameraRigInfo.CameraRig)
203   Вызывает UE_LOGF(LogCameraSystem, Error, "Can't initialize camera rig orientation with invalid camera rig.")
204   Завершает вызов без значения
207 Если (!CameraRigInfo.RootEvaluator)
209   Вызывает UE_LOGF(LogCameraSystem, Error, "Can't initialize orientation on camera rig '%ls' because it has no evaluator.", *CameraRigInfo.CameraRig->GetPathName())
211   Завершает вызов без значения
214 Объявляет — FVector3d TargetToPreserve = LastResult.CameraPose.GetTarget();
216 Если (TargetPreservationOverride.IsSet())
218   Записывает в TargetToPreserve значение TargetPreservationOverride.GetValue()
220 Иначе
224   Если (bUseRelativeTarget && bHasPreviousContextTransform && (PreviousEvaluationContext == nullptr || CameraRigInfo.EvaluationContext == PreviousEvaluationContext))
227     Объявляет — const FRotator3d PreviousInverseContextRotation = PreviousContextRotation.GetInverse();
228     Объявляет — const FVector3d LastRelativeTarget = PreviousInverseContextRotation.RotateVector(TargetToPreserve - PreviousContextLocation);
230     Объявляет — const FCameraNodeEvaluationResult& InitialResult = CameraRigInfo.EvaluationContext->GetInitialResult();
231     Объявляет — const FVector3d& InitialLocation = InitialResult.CameraPose.GetLocation();
232     Объявляет — const FRotator3d& InitialRotation = InitialResult.CameraPose.GetRotation();
233     Записывает в TargetToPreserve значение InitialRotation.RotateVector(LastRelativeTarget) + InitialLocation
237 Объявляет — FCameraIKAimParams AimParams;
238 Записывает в AimParams.bIsFirstFrame значение true
239 Записывает в AimParams.bIsActiveCameraRig значение true
240 Записывает в AimParams.DeltaTime значение 0.f
241 Записывает в AimParams.Evaluator значение Evaluator
242 Записывает в AimParams.TargetLocation значение TargetToPreserve
244 Объявляет — FCameraIKAim CameraAim;
245 Вызывает CameraAim.Run(AimParams, CameraRigInfo)
247 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
248   Записывает в DebugLastEvaluatedTarget значение LastResult.CameraPose.GetTarget()
249   Вызывает CameraAim.GetLastRunDebugInfo(LastAimDebugInfo)
```

<a id="sym-106274"></a>

## UE::Cameras::FOrientationInitializationDebugBlock::FOrientationInitializationDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/OrientationInitializationService.cpp, строка 261 · prototype

```
UE::Cameras::FOrientationInitializationDebugBlock::FOrientationInitializationDebugBlock()
```

Явное объявление · строки 261–261

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-106275"></a>

## UE::Cameras::FOrientationInitializationDebugBlock::FOrientationInitializationDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/OrientationInitializationService.cpp, строка 262 · prototype

```
UE::Cameras::FOrientationInitializationDebugBlock::FOrientationInitializationDebugBlock(const FOrientationInitializationService & InService)
```

[Разбор связанной реализации](symbols-0107.md#sym-106279)

<a id="sym-106276"></a>

## UE::Cameras::FOrientationInitializationDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/OrientationInitializationService.cpp, строка 267 · prototype

```
void UE::Cameras::FOrientationInitializationDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

[Разбор связанной реализации](symbols-0107.md#sym-106280)

Комментарий исходника

```
FCameraDebugBlock interface.
```

<a id="sym-106277"></a>

## UE::Cameras::FOrientationInitializationDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/OrientationInitializationService.cpp, строка 268 · prototype

```
void UE::Cameras::FOrientationInitializationDebugBlock::OnSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0107.md#sym-106281)

<a id="sym-106278"></a>

## UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/OrientationInitializationService.cpp, строка 276 · function

```
UE::Cameras::UE_DEFINE_CAMERA_DEBUG_BLOCK(FOrientationInitializationDebugBlock)
```

Границы Ctags · строки 276–281

```
280 Вызывает Builder.AttachDebugBlock<FOrientationInitializationDebugBlock>(*this)
```

<a id="sym-106279"></a>

## UE::Cameras::FOrientationInitializationDebugBlock::FOrientationInitializationDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/OrientationInitializationService.cpp, строка 283 · function

```
UE::Cameras::FOrientationInitializationDebugBlock::FOrientationInitializationDebugBlock(const FOrientationInitializationService & InService)
```

AST · строки 283–287

```
285 Записывает в LastEvaluatedTarget значение InService.DebugLastEvaluatedTarget
286 Записывает в AimDebugInfo значение InService.LastAimDebugInfo
```

<a id="sym-106280"></a>

## UE::Cameras::FOrientationInitializationDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/OrientationInitializationService.cpp, строка 289 · function

```
void UE::Cameras::FOrientationInitializationDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 289–299

```
291 Если (GGameplayCamerasDebugOrientationInitializationShowLastTargetPreservation)
293   Вызывает AimDebugInfo.DebugDraw(Params, Renderer)
295   Объявляет — const FVector2d TextOffset(20, -10);
296   Вызывает Renderer.DrawPoint(LastEvaluatedTarget, 10.f, FLinearColor::Green, 0.f)
297   Вызывает Renderer.DrawTextView(LastEvaluatedTarget, TextOffset, TEXT("Preserved Target"), FLinearColor::Green, nullptr)
```

<a id="sym-106281"></a>

## UE::Cameras::FOrientationInitializationDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/OrientationInitializationService.cpp, строка 301 · function

```
void UE::Cameras::FOrientationInitializationDebugBlock::OnSerialize(FArchive & Ar)
```

AST · строки 301–305

```
303 Операция — Ar << LastEvaluatedTarget
304 Операция — Ar << AimDebugInfo
```

<a id="sym-106282"></a>

## UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/PlayerControlRotationService.cpp, строка 31 · function

```
UE::Cameras::UE_DECLARE_CAMERA_DEBUG_BLOCK_FIELD(FTransform,PawnTransform)
```

Передаёт управление SetEvaluationServiceFlags с аргументами ECameraEvaluationServiceFlags::NeedsPostUpdate. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 31–46

```
45 Вызывает SetEvaluationServiceFlags(ECameraEvaluationServiceFlags::NeedsPostUpdate)
```

<a id="sym-106283"></a>

## UE::Cameras::FPlayerControlRotationEvaluationService::FPlayerControlRotationEvaluationService

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/PlayerControlRotationService.cpp, строка 48 · function

```
UE::Cameras::FPlayerControlRotationEvaluationService::FPlayerControlRotationEvaluationService(const FPlayerControlRotationParams & InParams)
```

AST · строки 48–53

```
49 Инициализирует — : ServiceParams(InParams) , PreviousAxisBindingValue(EForceInit::ForceInit)
52 Вызывает SetEvaluationServiceFlags(ECameraEvaluationServiceFlags::NeedsPostUpdate)
```

<a id="sym-106284"></a>

## UE::Cameras::FPlayerControlRotationEvaluationService::OnAddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/PlayerControlRotationService.cpp, строка 55 · function

```
void UE::Cameras::FPlayerControlRotationEvaluationService::OnAddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами ServiceParams.AxisActions. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает Collector.AddReferencedObjects(ServiceParams.AxisActions)
```

<a id="sym-106285"></a>

## UE::Cameras::FPlayerControlRotationEvaluationService::MonitorActiveContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/PlayerControlRotationService.cpp, строка 60 · function

```
void UE::Cameras::FPlayerControlRotationEvaluationService::MonitorActiveContext(TSharedPtr<const FCameraEvaluationContext> ActiveContext)
```

AST · строки 60–96

```
64 Если (!ActiveContext)
66   Вызывает UnbindActionValues()
67   Завершает вызов без значения
70 Объявляет — APlayerController* PlayerController = ActiveContext->GetPlayerController();
71 Если (!PlayerController)
73   Вызывает UnbindActionValues()
74   Завершает вызов без значения
77 Объявляет — APawn* Pawn = PlayerController->GetPawn();
78 Если (!Pawn)
80   Вызывает UnbindActionValues()
81   Завершает вызов без значения
84 Объявляет — UEnhancedInputComponent* InputComponent = Cast<UEnhancedInputComponent>(Pawn->InputComponent);
85 Если (!InputComponent)
87   Вызывает UnbindActionValues()
88   Завершает вызов без значения
92 Если (InputComponent != WeakInputComponent)
94   Вызывает BindActionValues(InputComponent)
```

<a id="sym-106286"></a>

## UE::Cameras::FPlayerControlRotationEvaluationService::BindActionValues

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/PlayerControlRotationService.cpp, строка 98 · function

```
void UE::Cameras::FPlayerControlRotationEvaluationService::BindActionValues(UEnhancedInputComponent * InputComponent)
```

AST · строки 98–111

```
100 Вызывает UE_LOGF(LogCameraSystem, Verbose, "FPlayerControlRotationEvaluationService: binding to input actions on '%ls'", *GetNameSafe(InputComponent))
102 Записывает в WeakInputComponent значение InputComponent
104 Вызывает AxisBindings.Reset()
106 Перебор — for (TObjectPtr<UInputAction> AxisAction : ServiceParams.AxisActions)
108   Объявляет — FEnhancedInputActionValueBinding& AxisBinding = InputComponent->BindActionValue(AxisAction);
109   Вызывает AxisBindings.Add(&AxisBinding)
```

<a id="sym-106287"></a>

## UE::Cameras::FPlayerControlRotationEvaluationService::UnbindActionValues

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/PlayerControlRotationService.cpp, строка 113 · function

```
void UE::Cameras::FPlayerControlRotationEvaluationService::UnbindActionValues()
```

AST · строки 113–118

```
115 Вызывает UE_LOGF(LogCameraSystem, Verbose, "FPlayerControlRotationEvaluationService: unbinding from input actions")
116 Вызывает WeakInputComponent.Reset()
117 Вызывает AxisBindings.Reset()
```

<a id="sym-106288"></a>

## UE::Cameras::FPlayerControlRotationEvaluationService::OnPostUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/PlayerControlRotationService.cpp, строка 120 · function

```
void UE::Cameras::FPlayerControlRotationEvaluationService::OnPostUpdate(const FCameraEvaluationServiceUpdateParams & Params,FCameraEvaluationServiceUpdateResult & OutResult)
```

AST · строки 120–187

```
123 Записывает в CameraRotation значение OutResult.EvaluationResult.CameraPose.GetRotation()
124 Записывает в CurrentControlRotation значение CameraRotation
125 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
126   Записывает в bDebugDidApplyControlRotation значение false
130 Объявляет — FCameraEvaluationContextStack& EvaluationContextStack = Params.Evaluator->GetEvaluationContextStack();
131 Объявляет — TSharedPtr<const FCameraEvaluationContext> ActiveContext = EvaluationContextStack.GetActiveContext();
134 Вызывает MonitorActiveContext(ActiveContext)
137 Если (!ActiveContext.IsValid())
139   Записывает в bIsFrozen значение false
140   Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
141     Записывает в DebugFreezeReason значение TEXT("no active context")
143   Завершает вызов без значения
147 Объявляет — APlayerController* PlayerController = ActiveContext->GetPlayerController();
148 Если (!PlayerController)
150   Записывает в bIsFrozen значение false
151   Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
152     Записывает в DebugFreezeReason значение TEXT("no player controller on active context")
154   Завершает вызов без значения
158 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
160   Объявляет — APawn* PlayerPawn = PlayerController->GetPawn();
161   Если (PlayerPawn)
163     Записывает в DebugPawnTransform значение PlayerPawn->GetActorTransform()
169 Если (!AxisBindings.IsEmpty())
171   Вызывает UpdateControlRotation(Params, OutResult)
173 Иначе
175   Записывает в bIsFrozen значение false
176   Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
177     Записывает в DebugFreezeReason значение TEXT("no input bindings defined")
180 Если (ServiceParams.bApplyControlRotation)
182   Вызывает PlayerController->SetControlRotation(CurrentControlRotation)
184 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
185   Записывает в bDebugDidApplyControlRotation значение ServiceParams.bApplyControlRotation
```

<a id="sym-106289"></a>

## UE::Cameras::FPlayerControlRotationEvaluationService::UpdateControlRotation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/PlayerControlRotationService.cpp, строка 189 · function

```
void UE::Cameras::FPlayerControlRotationEvaluationService::UpdateControlRotation(const FCameraEvaluationServiceUpdateParams & Params,FCameraEvaluationServiceUpdateResult & OutResult)
```

AST · строки 189–280

```
192 Объявляет — const FBuiltInCameraVariables& BuiltInVariables = FBuiltInCameraVariables::Get();
193 Объявляет — FCameraVariableTable& OutVariableTable = OutResult.EvaluationResult.VariableTable;
194 Если (!bIsFrozen)
196   Объявляет — const bool bFreezeControlRotation = OutVariableTable.GetValue<bool>( BuiltInVariables.FreezeControlRotationDefinition, false);
198   Объявляет — const bool bHasCustomControlRotation = OutVariableTable.TryGetValue<FRotator3d>( BuiltInVariables.ControlRotationDefinition, FrozenControlRotation);
201   Записывает в bIsFrozen значение (bFreezeControlRotation && bHasCustomControlRotation)
205 Объявляет — FVector2d MaxAxisBindingValue(EForceInit::ForceInit);
206 Объявляет — double MaxAxisBindingValueSquaredLength = 0.0;
207 Перебор — for (FEnhancedInputActionValueBinding* AxisBinding : AxisBindings)
209   Объявляет — const FVector2d Value = AxisBinding->GetValue().Get<FVector2D>();
210   Объявляет — const double ValueSquaredLength = Value.SquaredLength();
211   Если (ValueSquaredLength > MaxAxisBindingValueSquaredLength)
213     Записывает в MaxAxisBindingValue значение Value
214     Записывает в MaxAxisBindingValueSquaredLength значение ValueSquaredLength
219 Объявляет — const FVector2d PreviousAxisDir = PreviousAxisBindingValue.GetSafeNormal();
220 Объявляет — const FVector2d CurrentAxisDir = MaxAxisBindingValue.GetSafeNormal();
221 Объявляет — const double AxisActionAngleChange = (!PreviousAxisDir.IsZero() && !CurrentAxisDir.IsZero()) ? FMath::RadiansToDegrees(FMath::Acos(PreviousAxisDir.Dot(CurrentAxisDir))) : 0.0;
224 Объявляет — const double AxisActionAngularSpeed = AxisActionAngleChange / (Params.DeltaTime > 0 ? Params.DeltaTime : 1.f);
225 Записывает в PreviousAxisBindingValue значение MaxAxisBindingValue
227 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
228   Вызывает AxisActionAngularSpeedGraph.Add(Params.DeltaTime, (float)AxisActionAngularSpeed)
229   Вызывает AxisActionValueClock.Update(MaxAxisBindingValue)
234 Если (!bIsFrozen)
236   Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
237     Записывает в DebugFreezeReason значение FString::Printf( TEXT("no freeze request (input speed %7.2fdeg/s)"), AxisActionAngularSpeed)
241   Завершает вызов без значения
246 Объявляет — const double SquaredThreshold = FMath::Square(ServiceParams.AxisActionMagnitudeThreshold);
247 Если (MaxAxisBindingValueSquaredLength <= SquaredThreshold)
249   Записывает в bIsFrozen значение false
250   Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
251     Записывает в DebugFreezeReason значение FString::Printf( TEXT("no input (magnitude squared %7.2f < %7.f)"), MaxAxisBindingValueSquaredLength, SquaredThreshold)
255   Завершает вызов без значения
261 Если (AxisActionAngularSpeed >= ServiceParams.AxisActionAngularSpeedThreshold)
263   Записывает в bIsFrozen значение false
264   Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
265     Записывает в DebugFreezeReason значение FString::Printf( TEXT("changed input (%7.2fdeg/s > %7.2fdeg/s)"), AxisActionAngularSpeed, ServiceParams.AxisActionAngularSpeedThreshold)
269   Завершает вызов без значения
273 Вызывает ensure(bIsFrozen)
274 Записывает в CurrentControlRotation значение FrozenControlRotation
275 Ветка препроцессора — #if UE_GAMEPLAY_CAMERAS_DEBUG
276   Записывает в DebugFreezeReason значение FString::Printf( TEXT("unchanged input (%7.2fdeg/s < %7.2fdeg/s)"), AxisActionAngularSpeed, ServiceParams.AxisActionAngularSpeedThreshold)
```

<a id="sym-106290"></a>

## UE::Cameras::FPlayerControlRotationEvaluationService::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/PlayerControlRotationService.cpp, строка 284 · function

```
void UE::Cameras::FPlayerControlRotationEvaluationService::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

AST · строки 284–295

```
286 Объявляет — FPlayerControlRotationDebugBlock& DebugBlock = Builder.AttachDebugBlock<FPlayerControlRotationDebugBlock>();
288 Записывает в DebugBlock.PawnTransform значение DebugPawnTransform
289 Записывает в DebugBlock.ControlRotation значение CurrentControlRotation
290 Записывает в DebugBlock.CameraRotation значение CameraRotation
291 Записывает в DebugBlock.bIsFrozen значение bIsFrozen
292 Записывает в DebugBlock.FreezeReason значение DebugFreezeReason
293 Записывает в DebugBlock.AxisActionAngularSpeedGraph значение AxisActionAngularSpeedGraph
294 Записывает в DebugBlock.AxisActionValueClock значение AxisActionValueClock
```

<a id="sym-106291"></a>

## UE::Cameras::FPlayerControlRotationDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Services/PlayerControlRotationService.cpp, строка 297 · function

```
void UE::Cameras::FPlayerControlRotationDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

AST · строки 297–342

```
299 Объявляет — const FVector3d PawnLocation = PawnTransform.GetLocation();
301 Объявляет — const FRotator3d CameraYaw(0, CameraRotation.Yaw, 0);
302 Объявляет — const FRotator3d ControlYaw(0, ControlRotation.Yaw, 0);
304 Объявляет — const FVector3d ForwardArrowEnd = FVector3d::ForwardVector * GGameplayCamerasControlRotationDebugArrowLength;
307 Вызывает Renderer.DrawDirectionalArrow( PawnLocation, PawnLocation + PawnTransform.TransformVectorNoScale(ForwardArrowEnd), 5.f, FColorList::MandarianOrange, 1.f)
312 Вызывает Renderer.DrawDirectionalArrow( PawnLocation, PawnLocation + CameraYaw.RotateVector(ForwardArrowEnd), 5.f, FColorList::PaleGreen, 1.f)
317 Объявляет — FVector3d ControlYawArrowEnd = PawnLocation + ControlYaw.RotateVector(ForwardArrowEnd);
318 Вызывает Renderer.DrawDirectionalArrow( PawnLocation, ControlYawArrowEnd, 5.f, FColorList::Green, 2.f)
322 Объявляет — const FColor TextColor(255, 255, 255, 192);
323 Объявляет — const FVector2d TextOffset(5.f, 5.f);
324 Если (bIsFrozen)
326   Объявляет — FString DebugText = FString::Printf( TEXT("camera: %+7.2f, frozen: %+7.2f\n%s"), CameraRotation.Yaw, ControlRotation.Yaw, *FreezeReason);
329   Вызывает Renderer.DrawText(ControlYawArrowEnd, TextOffset, DebugText, TextColor)
331 Иначе
333   Объявляет — FString DebugText = FString::Printf( TEXT("camera: %+7.2f\n%s"), CameraRotation.Yaw, *FreezeReason);
336   Вызывает Renderer.DrawText(ControlYawArrowEnd, TextOffset, DebugText, TextColor)
340 Вызывает Renderer.DrawClock(AxisActionValueClock, LOCTEXT("AxisBindingValue", "AxisBindingValue"))
341 Вызывает Renderer.DrawGraph(AxisActionAngularSpeedGraph, LOCTEXT("AxisBindingAngularSpeed", "AxisBindingAngularSpeed"))
```

<a id="sym-106292"></a>

## FInstancedOverridablePropertyBag::IsPropertyOverriden

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/StructUtils/OverridablePropertyBag.cpp, строка 14 · function

```
bool FInstancedOverridablePropertyBag::IsPropertyOverriden(const FGuid & InPropertyID) const
```

Возвращает результат OverridenPropertyIDs.Contains с аргументами InPropertyID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает OverridenPropertyIDs.Contains(InPropertyID)
```

<a id="sym-106293"></a>

## FInstancedOverridablePropertyBag::SetPropertyOverriden

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/StructUtils/OverridablePropertyBag.cpp, строка 19 · function

```
void FInstancedOverridablePropertyBag::SetPropertyOverriden(const FGuid & InPropertyID,bool bIsOverriden)
```

AST · строки 19–29

```
21 Если (bIsOverriden)
23   Вызывает OverridenPropertyIDs.AddUnique(InPropertyID)
25 Иначе
27   Вызывает OverridenPropertyIDs.Remove(InPropertyID)
```

<a id="sym-106294"></a>

## FInstancedOverridablePropertyBag::IsPropertyOverriden

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/StructUtils/OverridablePropertyBag.cpp, строка 31 · function

```
bool FInstancedOverridablePropertyBag::IsPropertyOverriden(const FName InPropertyName) const
```

AST · строки 31–38

```
33 Если (const FPropertyBagPropertyDesc* PropertyDesc = FindPropertyDescByName(InPropertyName))
35   Возвращает IsPropertyOverriden(PropertyDesc->ID)
37 Возвращает false
```

<a id="sym-106295"></a>

## FInstancedOverridablePropertyBag::SetPropertyOverriden

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/StructUtils/OverridablePropertyBag.cpp, строка 40 · function

```
void FInstancedOverridablePropertyBag::SetPropertyOverriden(const FName InPropertyName,bool bIsOverriden)
```

AST · строки 40–46

```
42 Если (const FPropertyBagPropertyDesc* PropertyDesc = FindPropertyDescByName(InPropertyName))
44   Возвращает SetPropertyOverriden(PropertyDesc->ID, bIsOverriden)
```

<a id="sym-106296"></a>

## FInstancedOverridablePropertyBag::MigrateToNewBagInstanceWithOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/StructUtils/OverridablePropertyBag.cpp, строка 48 · function

```
void FInstancedOverridablePropertyBag::MigrateToNewBagInstanceWithOverrides(const FInstancedPropertyBag & NewBagInstance)
```

AST · строки 48–63

```
50 Вызывает FInstancedPropertyBag::MigrateToNewBagInstanceWithOverrides(NewBagInstance, OverridenPropertyIDs)
53 Если (const UPropertyBag* ParametersType = GetPropertyBagStruct())
55   Цикл — for (TArray<FGuid>::TIterator It = OverridenPropertyIDs.CreateIterator(); It; ++It)
57     Если (!ParametersType->FindPropertyDescByID(*It))
59       Вызывает It.RemoveCurrentSwap()
```

<a id="sym-106297"></a>

## FInstancedOverridablePropertyBag::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/StructUtils/OverridablePropertyBag.cpp, строка 65 · function

```
bool FInstancedOverridablePropertyBag::SerializeFromMismatchedTag(FPropertyTag const & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 65–76

```
67 Объявляет — static const FName NAME_InstancedPropertyBag = FInstancedPropertyBag::StaticStruct()->GetFName();
68 Если (Tag.GetType().IsStruct(NAME_InstancedPropertyBag))
72   Вызывает FInstancedPropertyBag::Serialize(Slot.GetUnderlyingArchive())
73   Возвращает true
75 Возвращает false
```

<a id="sym-106298"></a>

## FInstancedOverridablePropertyBag::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/StructUtils/OverridablePropertyBag.cpp, строка 78 · function

```
bool FInstancedOverridablePropertyBag::Serialize(FArchive & Ar)
```

AST · строки 78–102

```
80 Вызывает Ar.UsingCustomVersion(FOverridablePropertyBagCustomVersion::GUID)
82 Если (Ar.IsLoading() && Ar.CustomVer(FOverridablePropertyBagCustomVersion::GUID) < FOverridablePropertyBagCustomVersion::FixSerializer)
87   Объявляет — static const FInstancedOverridablePropertyBag ThisDefaults;
89   Объявляет — UScriptStruct* ThisStruct = FInstancedOverridablePropertyBag::StaticStruct();
90   Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,7,0)
91     Вызывает ThisStruct->SerializeTaggedProperties(Ar, (uint8*)this, ThisStruct, (const uint8*)&ThisDefaults)
92     Ветка препроцессора — #else
93       Вызывает ThisStruct->SerializeTaggedProperties(Ar, (uint8*)this, ThisStruct, (uint8*)&ThisDefaults)
96   Возвращает true
99 Вызывает FInstancedPropertyBag::Serialize(Ar)
100 Операция — Ar << OverridenPropertyIDs
101 Возвращает true
```

<a id="sym-106299"></a>

## UE::Cameras::Test::FCameraActionTestData::UpdateEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/CameraActionTests.cpp, строка 23 · prototype

```
void UE::Cameras::Test::FCameraActionTestData::UpdateEvaluator(float DeltaTime=0.3f)
```

[Разбор связанной реализации](symbols-0107.md#sym-106305)

<a id="sym-106300"></a>

## UE::Cameras::Test::FCameraActionTestData::ForceReactivateTestCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/CameraActionTests.cpp, строка 24 · prototype

```
void UE::Cameras::Test::FCameraActionTestData::ForceReactivateTestCameraRig(const UCameraRigTransition * TransitionOverride=nullptr)
```

[Разбор связанной реализации](symbols-0107.md#sym-106306)

<a id="sym-106301"></a>

## UE::Cameras::Test::FCameraActionTestData::GetActiveActionScope

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/CameraActionTests.cpp, строка 26 · prototype

```
TSharedPtr<FCameraActionScope> UE::Cameras::Test::FCameraActionTestData::GetActiveActionScope()
```

[Разбор связанной реализации](symbols-0107.md#sym-106307)

<a id="sym-106302"></a>

## UE::Cameras::Test::FCameraActionTestData::StartAction

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/CameraActionTests.cpp, строка 27 · prototype

```
FCameraActionInstanceID UE::Cameras::Test::FCameraActionTestData::StartAction(const UCameraAction * Action)
```

[Разбор связанной реализации](symbols-0107.md#sym-106308)

<a id="sym-106303"></a>

## UE::Cameras::Test::CreateCameraActionTestData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/CameraActionTests.cpp, строка 30 · function

```
FCameraActionTestData UE::Cameras::Test::CreateCameraActionTestData()
```

AST · строки 30–68

```
32 Объявляет — FCameraActionTestData TestData;
35 Записывает в TestData.Evaluator значение MakeShared<FCameraSystemEvaluator>()
36 Вызывает TestData.Evaluator->Initialize()
38 Записывает в TestData.TestEvaluationContext значение FCameraEvaluationContextAssembler() .CreateCameraRig(TEXT("TestRig")) .MakeRootNode<UOffsetCameraNode>() .Done() .Pin(TestData.TestCameraRig) .Done() .MakeSingleDirector() .Setup([](USingleCameraDirector* Director, FNamedObjectRegistry* NamedObjectRegistry) { Director->CameraRig = NamedObjectRegistry->Get<UCameraRigAsset>(TEXT("TestRig")); }) .Done() .BuildCameraAsset() .Get()
52 Вызывает ensure(TestData.TestCameraRig)
55 Вызывает TestData.Evaluator->PushEvaluationContext(TestData.TestEvaluationContext.ToSharedRef())
58 Записывает в TestData.ActionService значение TestData.Evaluator->FindEvaluationService<FCameraActionService>()
59 Вызывает ensure(TestData.ActionService.IsValid())
61 Записывает в TestData.RootEvaluator значение TestData.Evaluator->GetRootNodeEvaluator()
62 Вызывает ensure(TestData.RootEvaluator)
65 Вызывает TestData.UpdateEvaluator()
67 Возвращает TestData
```

<a id="sym-106304"></a>

## UE::Cameras::Test::CreateCameraActionTestData::__anon37d6ba4e0102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/CameraActionTests.cpp, строка 46 · function

```
UE::Cameras::Test::CreateCameraActionTestData::__anon37d6ba4e0102(USingleCameraDirector* Director, FNamedObjectRegistry* NamedObjectRegistry)
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — []
47 Записывает в Director->CameraRig значение NamedObjectRegistry->Get<UCameraRigAsset>(TEXT("TestRig"))
```

<a id="sym-106305"></a>

## UE::Cameras::Test::FCameraActionTestData::UpdateEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/CameraActionTests.cpp, строка 70 · function

```
void UE::Cameras::Test::FCameraActionTestData::UpdateEvaluator(float DeltaTime)
```

AST · строки 70–75

```
72 Объявляет — FCameraSystemEvaluationParams Params;
73 Записывает в Params.DeltaTime значение DeltaTime
74 Вызывает Evaluator->Update(Params)
```

<a id="sym-106306"></a>

## UE::Cameras::Test::FCameraActionTestData::ForceReactivateTestCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/CameraActionTests.cpp, строка 77 · function

```
void UE::Cameras::Test::FCameraActionTestData::ForceReactivateTestCameraRig(const UCameraRigTransition * TransitionOverride)
```

AST · строки 77–85

```
79 Объявляет — FActivateCameraRigParams NewRigParams;
80 Записывает в NewRigParams.EvaluationContext значение TestEvaluationContext
81 Записывает в NewRigParams.CameraRig значение TestCameraRig
82 Записывает в NewRigParams.TransitionOverride значение TransitionOverride
83 Записывает в NewRigParams.bForceActivate значение true
84 Вызывает RootEvaluator->ActivateCameraRig(NewRigParams)
```

<a id="sym-106307"></a>

## UE::Cameras::Test::FCameraActionTestData::GetActiveActionScope

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/CameraActionTests.cpp, строка 87 · function

```
TSharedPtr<FCameraActionScope> UE::Cameras::Test::FCameraActionTestData::GetActiveActionScope()
```

Возвращает результат RootEvaluator->GetActiveCameraRigActionScope с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает RootEvaluator->GetActiveCameraRigActionScope(false)
```

<a id="sym-106308"></a>

## UE::Cameras::Test::FCameraActionTestData::StartAction

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/CameraActionTests.cpp, строка 92 · function

```
FCameraActionInstanceID UE::Cameras::Test::FCameraActionTestData::StartAction(const UCameraAction * Action)
```

Возвращает результат ActionService->StartAction с аргументами Action. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает ActionService->StartAction(Action)
```

<a id="sym-106309"></a>

## FCameraActionSimpleTest::RunTest

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/CameraActionTests.cpp, строка 100 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCameraActionSimpleTest,"System.Engine.GameplayCameras.CameraAction.Simple",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FCameraActionSimpleTest::RunTest(const FString & Parameters)
```

AST · строки 100–123

```
102 Объявляет — using namespace UE::Cameras;
103 Объявляет — using namespace UE::Cameras::Test;
105 Объявляет — FCameraActionTestData TestData = CreateCameraActionTestData();
107 Объявляет — TSharedPtr<FCameraActionScope> ActiveActionScope = TestData.GetActiveActionScope();
108 Вызывает UTEST_NULL("No initial action scope", ActiveActionScope.Get())
111 Объявляет — UUpdateTrackerCameraAction* NewAction = NewObject<UUpdateTrackerCameraAction>();
112 Записывает в NewAction->NumUpdates значение 2
113 Объявляет — FCameraActionInstanceID NewInstanceID = TestData.StartAction(NewAction);
116 Вызывает TestData.UpdateEvaluator()
117 Вызывает UTEST_TRUE("Action is running", TestData.ActionService->IsActionRunning(NewInstanceID))
119 Вызывает TestData.UpdateEvaluator()
120 Вызывает UTEST_FALSE("Action has finished", TestData.ActionService->IsActionRunning(NewInstanceID))
122 Возвращает true
```

<a id="sym-106310"></a>

## FCameraActionCloningTest::RunTest

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/CameraActionTests.cpp, строка 126 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCameraActionCloningTest,"System.Engine.GameplayCameras.CameraAction.Cloning",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FCameraActionCloningTest::RunTest(const FString & Parameters)
```

AST · строки 126–158

```
128 Объявляет — using namespace UE::Cameras;
129 Объявляет — using namespace UE::Cameras::Test;
131 Объявляет — FCameraActionTestData TestData = CreateCameraActionTestData();
134 Объявляет — UUpdateTrackerCameraAction* NewAction = NewObject<UUpdateTrackerCameraAction>();
135 Записывает в NewAction->bPropagateToNewCameraRigs значение true
136 Записывает в NewAction->NumUpdates значение 3
137 Объявляет — FCameraActionInstanceID NewInstanceID = TestData.StartAction(NewAction);
140 Вызывает TestData.UpdateEvaluator()
141 Вызывает UTEST_TRUE("Action is running", TestData.ActionService->IsActionRunning(NewInstanceID))
142 Вызывает UTEST_EQUAL("One action active", TestData.ActionService->GetNumScopeActions(NewInstanceID), 1)
145 Объявляет — UCameraRigTransition* NewTransition = NewObject<UCameraRigTransition>();
146 Записывает в NewTransition->Blend значение NewObject<ULinearBlendCameraNode>()
147 Вызывает TestData.ForceReactivateTestCameraRig(NewTransition)
148 Вызывает TestData.UpdateEvaluator()
151 Вызывает UTEST_TRUE("Action is running", TestData.ActionService->IsActionRunning(NewInstanceID))
152 Вызывает UTEST_EQUAL("Two actions active", TestData.ActionService->GetNumScopeActions(NewInstanceID), 2)
154 Вызывает TestData.UpdateEvaluator()
155 Вызывает UTEST_FALSE("Action has finished", TestData.ActionService->IsActionRunning(NewInstanceID))
157 Возвращает true
```

<a id="sym-106311"></a>

## FCameraActionPendingTest::RunTest

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/CameraActionTests.cpp, строка 161 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCameraActionPendingTest,"System.Engine.GameplayCameras.CameraAction.StartAndActivateOnSameFrame",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FCameraActionPendingTest::RunTest(const FString & Parameters)
```

AST · строки 161–186

```
163 Объявляет — using namespace UE::Cameras;
164 Объявляет — using namespace UE::Cameras::Test;
166 Объявляет — FCameraActionTestData TestData = CreateCameraActionTestData();
169 Объявляет — UUpdateTrackerCameraAction* NewAction = NewObject<UUpdateTrackerCameraAction>();
170 Записывает в NewAction->NumUpdates значение 2
171 Объявляет — FCameraActionInstanceID NewInstanceID = TestData.StartAction(NewAction);
173 Вызывает TestData.ForceReactivateTestCameraRig()
174 Вызывает TestData.UpdateEvaluator()
177 Вызывает UTEST_TRUE("Action is running", TestData.ActionService->IsActionRunning(NewInstanceID))
178 Вызывает UTEST_EQUAL("One action active", TestData.ActionService->GetNumScopeActions(NewInstanceID), 1)
181 Вызывает TestData.UpdateEvaluator()
182 Вызывает UTEST_FALSE("Action has finished", TestData.ActionService->IsActionRunning(NewInstanceID))
183 Вызывает UTEST_EQUAL("No more action active", TestData.ActionService->GetNumScopeActions(NewInstanceID), 0)
185 Возвращает true
```

<a id="sym-106312"></a>

## UE::Cameras::Test::CheckDefaultParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/CameraAssetBuilderTests.cpp, строка 20 · function

```
bool UE::Cameras::Test::CheckDefaultParameter(const FInstancedPropertyBag & PropertyBag,const FName ParameterName,typename TCallTraits<typename ParameterType::ValueType>::ParamType ExpectedValue)
```

AST · строки 20–29

```
22 Объявляет — TValueOrError<ParameterType*, EPropertyBagResult> ValueOrError = PropertyBag.GetValueStruct<ParameterType>(ParameterName);
23 Если (!ValueOrError.HasError() || ValueOrError.HasValue())
25   Объявляет — const ParameterType* Value = ValueOrError.GetValue();
26   Возвращает Value->Value == ExpectedValue
28 Возвращает false
```

<a id="sym-106313"></a>

## FCameraAssetBuilderDefaultParametersTest::RunTest

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/CameraAssetBuilderTests.cpp, строка 34 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCameraAssetBuilderDefaultParametersTest,"System.Engine.GameplayCameras.CameraAssetBuilder.DefaultParameters",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FCameraAssetBuilderDefaultParametersTest::RunTest(const FString & Parameters)
```

AST · строки 34–82

```
36 Объявляет — using namespace UE::Cameras;
37 Объявляет — using namespace UE::Cameras::Test;
39 Объявляет — UCameraRigAsset* CameraRigOne = FCameraRigAssetAssembler(TEXT("One")) .MakeRootNode<UOffsetCameraNode>().Named(TEXT("Offset")) .Done() .AddBlendableParameter(TEXT("TranslationOffset"), ECameraVariableType::Vector3d, TEXT("Offset"), GET_MEMBER_NAME_CHECKED(UOffsetCameraNode, TranslationOffset)) .BuildCameraRig() .SetDefaultParameterValue<FVector3d>(TEXT("TranslationOffset"), FVector3d(10.0, 20.0, 0.0)) .Get();
47 Объявляет — UCameraRigAsset* CameraRigTwo = FCameraRigAssetAssembler(TEXT("Two")) .MakeRootNode<ULensParametersCameraNode>().Named(TEXT("Lens")) .Done() .AddBlendableParameter(TEXT("FocalLength"), ECameraVariableType::Float, TEXT("Lens"), GET_MEMBER_NAME_CHECKED(ULensParametersCameraNode, FocalLength)) .BuildCameraRig() .SetDefaultParameterValue<float>(TEXT("FocalLength"), 55.0f) .Get();
55 Объявляет — UFixedTestCameraDirector* CameraDirector = nullptr;
56 Объявляет — UCameraAsset* Camera = FCameraAssetAssembler() .MakeDirector<UFixedTestCameraDirector>() .Pin(CameraDirector) .Done() .AddInterfaceParameter(CameraRigOne, TEXT("TranslationOffset")) .AddInterfaceParameter(CameraRigTwo, TEXT("FocalLength")) .Get();
63 Вызывает CameraDirector->AddCameraRig(CameraRigOne, TEXT("One"))
64 Вызывает CameraDirector->AddCameraRig(CameraRigTwo, TEXT("Two"))
66 Вызывает Camera->BuildCamera()
68 Объявляет — TConstArrayView<FCameraObjectInterfaceParameterDefinition> ParameterDefinitions = Camera->GetParameterDefinitions();
69 Вызывает UTEST_EQUAL("NumParameters", ParameterDefinitions.Num(), 2)
70 Вызывает UTEST_EQUAL("Parameter_Name", ParameterDefinitions[0].ParameterName, FName("TranslationOffset"))
71 Вызывает UTEST_EQUAL("Parameter_Type", ParameterDefinitions[0].ParameterType, ECameraObjectInterfaceParameterType::Blendable)
72 Вызывает UTEST_EQUAL("Parameter_VariableType", ParameterDefinitions[0].VariableType, ECameraVariableType::Vector3d)
73 Вызывает UTEST_EQUAL("Parameter_Name", ParameterDefinitions[1].ParameterName, FName("FocalLength"))
74 Вызывает UTEST_EQUAL("Parameter_Type", ParameterDefinitions[1].ParameterType, ECameraObjectInterfaceParameterType::Blendable)
75 Вызывает UTEST_EQUAL("Parameter_VariableType", ParameterDefinitions[1].VariableType, ECameraVariableType::Float)
77 Объявляет — const FInstancedPropertyBag& DefaultParameters = Camera->GetDefaultParameters();
78 Вызывает UTEST_TRUE("Parameter_Default", CheckDefaultParameter<FVector3dCameraParameter>(DefaultParameters, TEXT("TranslationOffset"), FVector3d(10.0, 20.0, 0.0)))
79 Вызывает UTEST_TRUE("Parameter_Default", CheckDefaultParameter<FFloatCameraParameter>(DefaultParameters, TEXT("FocalLength"), 55.f))
81 Возвращает true
```

<a id="sym-106314"></a>

## FCameraAssetBuilderDefaultParametersCollisionTest::RunTest

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/CameraAssetBuilderTests.cpp, строка 85 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCameraAssetBuilderDefaultParametersCollisionTest,"System.Engine.GameplayCameras.CameraAssetBuilder.DefaultParametersCollision",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FCameraAssetBuilderDefaultParametersCollisionTest::RunTest(const FString & Parameters)
```

AST · строки 85–170

```
87 Объявляет — using namespace UE::Cameras;
88 Объявляет — using namespace UE::Cameras::Test;
90 Объявляет — UCameraRigAsset* CameraRigOne = FCameraRigAssetAssembler(TEXT("One")) .MakeRootNode<UOffsetCameraNode>().Named(TEXT("Offset")) .Done() .AddBlendableParameter(TEXT("TranslationOffset"), ECameraVariableType::Vector3d, TEXT("Offset"), GET_MEMBER_NAME_CHECKED(UOffsetCameraNode, TranslationOffset)) .AddBlendableParameter(TEXT("RotationOffset"), ECameraVariableType::Rotator3d, TEXT("Offset"), GET_MEMBER_NAME_CHECKED(UOffsetCameraNode, RotationOffset)) .BuildCameraRig() .SetDefaultParameterValue<FVector3d>(TEXT("TranslationOffset"), FVector3d(10.0, 20.0, 0.0)) .Get();
99 Объявляет — UCameraRigAsset* CameraRigTwo = FCameraRigAssetAssembler(TEXT("Two")) .MakeRootNode<ULensParametersCameraNode>().Named(TEXT("Lens")) .Done() .AddBlendableParameter(TEXT("FocalLength"), ECameraVariableType::Float, TEXT("Lens"), GET_MEMBER_NAME_CHECKED(ULensParametersCameraNode, FocalLength)) .AddBlendableParameter(TEXT("Aperture"), ECameraVariableType::Float, TEXT("Lens"), GET_MEMBER_NAME_CHECKED(ULensParametersCameraNode, Aperture)) .BuildCameraRig() .SetDefaultParameterValue<float>(TEXT("FocalLength"), 55.0f) .Get();
108 Объявляет — UCameraRigAsset* CameraRigThree = FCameraRigAssetAssembler(TEXT("Three")) .MakeArrayRootNode() .AddChild<UOffsetCameraNode>(&UArrayCameraNode::Children).Named(TEXT("Offset2")) .Done() .AddChild<ULensParametersCameraNode>(&UArrayCameraNode::Children).Named(TEXT("Lens2")) .Done() .Done() .AddBlendableParameter(TEXT("TranslationOffset"), ECameraVariableType::Vector3d, TEXT("Offset2"), GET_MEMBER_NAME_CHECKED(UOffsetCameraNode, TranslationOffset)) .AddBlendableParameter(TEXT("FocalLength"), ECameraVariableType::Float, TEXT("Lens2"), GET_MEMBER_NAME_CHECKED(ULensParametersCameraNode, FocalLength)) .BuildCameraRig() .SetDefaultParameterValue<FVector3d>(TEXT("TranslationOffset"), FVector3d(0.0, 10.0, 20.0)) .SetDefaultParameterValue<float>(TEXT("FocalLength"), 35.0f) .Get();
122 Объявляет — UFixedTestCameraDirector* CameraDirector = nullptr;
123 Объявляет — UCameraAsset* Camera = FCameraAssetAssembler() .MakeDirector<UFixedTestCameraDirector>() .Pin(CameraDirector) .Done() .AddInterfaceParameter(CameraRigOne, TEXT("TranslationOffset"), TEXT("One_TranslationOffset")) .AddInterfaceParameter(CameraRigOne, TEXT("RotationOffset")) .AddInterfaceParameter(CameraRigTwo, TEXT("FocalLength"), TEXT("Two_FocalLength")) .AddInterfaceParameter(CameraRigTwo, TEXT("Aperture")) .AddInterfaceParameter(CameraRigThree, TEXT("TranslationOffset"), TEXT("Three_TranslationOffset")) .AddInterfaceParameter(CameraRigThree, TEXT("FocalLength"), TEXT("Three_FocalLength")) .Get();
134 Вызывает CameraDirector->AddCameraRig(CameraRigOne, TEXT("One"))
135 Вызывает CameraDirector->AddCameraRig(CameraRigTwo, TEXT("Two"))
136 Вызывает CameraDirector->AddCameraRig(CameraRigThree, TEXT("Three"))
138 Вызывает Camera->BuildCamera()
140 Объявляет — TConstArrayView<FCameraObjectInterfaceParameterDefinition> ParameterDefinitions = Camera->GetParameterDefinitions();
141 Вызывает UTEST_EQUAL("NumParameters", ParameterDefinitions.Num(), 6)
142 Вызывает UTEST_EQUAL("Parameter_Name", ParameterDefinitions[0].ParameterName, FName("One_TranslationOffset"))
143 Вызывает UTEST_EQUAL("Parameter_Type", ParameterDefinitions[0].ParameterType, ECameraObjectInterfaceParameterType::Blendable)
144 Вызывает UTEST_EQUAL("Parameter_VariableType", ParameterDefinitions[0].VariableType, ECameraVariableType::Vector3d)
145 Вызывает UTEST_EQUAL("Parameter_Name", ParameterDefinitions[1].ParameterName, FName("RotationOffset"))
146 Вызывает UTEST_EQUAL("Parameter_Type", ParameterDefinitions[1].ParameterType, ECameraObjectInterfaceParameterType::Blendable)
147 Вызывает UTEST_EQUAL("Parameter_VariableType", ParameterDefinitions[1].VariableType, ECameraVariableType::Rotator3d)
148 Вызывает UTEST_EQUAL("Parameter_Name", ParameterDefinitions[2].ParameterName, FName("Two_FocalLength"))
149 Вызывает UTEST_EQUAL("Parameter_Type", ParameterDefinitions[2].ParameterType, ECameraObjectInterfaceParameterType::Blendable)
150 Вызывает UTEST_EQUAL("Parameter_VariableType", ParameterDefinitions[2].VariableType, ECameraVariableType::Float)
151 Вызывает UTEST_EQUAL("Parameter_Name", ParameterDefinitions[3].ParameterName, FName("Aperture"))
152 Вызывает UTEST_EQUAL("Parameter_Type", ParameterDefinitions[3].ParameterType, ECameraObjectInterfaceParameterType::Blendable)
153 Вызывает UTEST_EQUAL("Parameter_VariableType", ParameterDefinitions[3].VariableType, ECameraVariableType::Float)
154 Вызывает UTEST_EQUAL("Parameter_Name", ParameterDefinitions[4].ParameterName, FName("Three_TranslationOffset"))
155 Вызывает UTEST_EQUAL("Parameter_Type", ParameterDefinitions[4].ParameterType, ECameraObjectInterfaceParameterType::Blendable)
156 Вызывает UTEST_EQUAL("Parameter_VariableType", ParameterDefinitions[4].VariableType, ECameraVariableType::Vector3d)
157 Вызывает UTEST_EQUAL("Parameter_Name", ParameterDefinitions[5].ParameterName, FName("Three_FocalLength"))
158 Вызывает UTEST_EQUAL("Parameter_Type", ParameterDefinitions[5].ParameterType, ECameraObjectInterfaceParameterType::Blendable)
159 Вызывает UTEST_EQUAL("Parameter_VariableType", ParameterDefinitions[5].VariableType, ECameraVariableType::Float)
161 Объявляет — const FInstancedPropertyBag& DefaultParameters = Camera->GetDefaultParameters();
162 Вызывает UTEST_TRUE("Parameter_Default", CheckDefaultParameter<FVector3dCameraParameter>(DefaultParameters, TEXT("One_TranslationOffset"), FVector3d(10.0, 20.0, 0.0)))
163 Вызывает UTEST_TRUE("Parameter_Default", CheckDefaultParameter<FRotator3dCameraParameter>(DefaultParameters, TEXT("RotationOffset"), FRotator(0.0, 0.0, 0.0)))
164 Вызывает UTEST_TRUE("Parameter_Default", CheckDefaultParameter<FFloatCameraParameter>(DefaultParameters, TEXT("Two_FocalLength"), 55.f))
165 Вызывает UTEST_TRUE("Parameter_Default", CheckDefaultParameter<FFloatCameraParameter>(DefaultParameters, TEXT("Aperture"), 0.f))
166 Вызывает UTEST_TRUE("Parameter_Default", CheckDefaultParameter<FVector3dCameraParameter>(DefaultParameters, TEXT("Three_TranslationOffset"), FVector3d(0.0, 10.0, 20.0)))
167 Вызывает UTEST_TRUE("Parameter_Default", CheckDefaultParameter<FFloatCameraParameter>(DefaultParameters, TEXT("Three_FocalLength"), 35.f))
169 Возвращает true
```

<a id="sym-106315"></a>

## UE::Cameras::Test::CreatePrefabTestCameraRigs

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/CameraPrefabTests.cpp, строка 19 · function

```
TSharedRef<UE::Cameras::FNamedObjectRegistry> UE::Cameras::Test::CreatePrefabTestCameraRigs()
```

AST · строки 19–106

```
21 Объявляет — TSharedRef<FNamedObjectRegistry> NamedObjectRegistry = MakeShared<FNamedObjectRegistry>();
26 Объявляет — UCameraRigAsset* InnerRig = FCameraRigAssetAssembler(NamedObjectRegistry, TEXT("InnerRig")) .MakeRootNode<ULensParametersCameraNode>() .Named(TEXT("InnerLensNode")) .Setup([](ULensParametersCameraNode* Node) { // Note: Only bEnableFocusDistance defaults to false, but set all of them to be explicit about the functionality we need. Node->bEnableAperture = true; Node->bEnableFocalLength = true; Node->bEnableFocusDistance = true; }) .Done() .AddBlendableParameter( TEXT("InnerFocalLength"), ECameraVariableType::Float, TEXT("InnerLensNode"), TEXT("FocalLength")) .AddBlendableParameter( TEXT("InnerAperture"), ECameraVariableType::Float, TEXT("InnerLensNode"), TEXT("Aperture")) .AddBlendableParameter( TEXT("InnerFocusDistance"), ECameraVariableType::Float, TEXT("InnerLensNode"), TEXT("FocusDistance")) .BuildCameraRig() .SetDefaultParameterValue<float>(TEXT("InnerFocalLength"), 22.f) .SetDefaultParameterValue<float>(TEXT("InnerAperture"), 3.f) .SetDefaultParameterValue<float>(TEXT("InnerFocusDistance"), 500.f) .Named(TEXT("InnerRig")) .Get();
57 Объявляет — UCameraRigAsset* FirstLevelRig = FCameraRigAssetAssembler(NamedObjectRegistry, TEXT("FirstLevelRig")) .MakeRootNode<UCameraRigCameraNode>() .Named(TEXT("FirstLevelPrefabNode")) .Setup([InnerRig](UCameraRigCameraNode* Node) { Node->CameraRigReference.SetCameraRig(InnerRig); }) .Done() .AddBlendableParameter( TEXT("FirstLevelFocalLength"), ECameraVariableType::Float, TEXT("FirstLevelPrefabNode"), TEXT("InnerFocalLength")) .AddBlendableParameter( TEXT("FirstLevelAperture"), ECameraVariableType::Float, TEXT("FirstLevelPrefabNode"), TEXT("InnerAperture")) .BuildCameraRig() .SetDefaultParameterValue<float>(TEXT("FirstLevelFocalLength"), 18.f) .SetDefaultParameterValue<float>(TEXT("FirstLevelAperture"), 4.5f) .Setup([](UCameraRigAsset* CameraRig, FNamedObjectRegistry* NamedObjectRegistry) { UCameraRigCameraNode* FirstLevelPrefabNode = NamedObjectRegistry->Get<UCameraRigCameraNode>(TEXT("FirstLevelPrefabNode")); FInstancedOverridablePropertyBag& Parameters = FirstLevelPrefabNode->CameraRigReference.GetParameters(); Parameters.SetPropertyOverriden(TEXT("InnerFocusDistance"), true); Parameters.GetValueStruct<FFloatCameraParameter>(TEXT("InnerFocusDistance")).GetValue()->Value = 600.f; }) .Named(TEXT("FirstLevelRig")) .Get();
86 Вызывает FCameraRigAssetAssembler(NamedObjectRegistry, TEXT("SecondLevelRig")) .MakeRootNode<UCameraRigCameraNode>() .Named(TEXT("SecondLevelPrefabNode")) .Setup([FirstLevelRig](UCameraRigCameraNode* Node) { Node->CameraRigReference.SetCameraRig(FirstLevelRig); }) .Done() .BuildCameraRig() .Setup([](UCameraRigAsset* CameraRig, FNamedObjectRegistry* NamedObjectRegistry) { UCameraRigCameraNode* SecondLevelPrefabNode = NamedObjectRegistry->Get<UCameraRigCameraNode>(TEXT("SecondLevelPrefabNode")); FInstancedOverridablePropertyBag& Parameters = SecondLevelPrefabNode->CameraRigReference.GetParameters(); Parameters.SetPropertyOverriden(TEXT("FirstLevelFocalLength"), true); Parameters.GetValueStruct<FFloatCameraParameter>(TEXT("FirstLevelFocalLength")).GetValue()->Value = 16.f; }) .Named(TEXT("SecondLevelRig")) .Get()
105 Возвращает NamedObjectRegistry
```

<a id="sym-106316"></a>

## UE::Cameras::Test::CreatePrefabTestCameraRigs::__anon8ccd2b400102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/CameraPrefabTests.cpp, строка 30 · function

```
UE::Cameras::Test::CreatePrefabTestCameraRigs::__anon8ccd2b400102(ULensParametersCameraNode* Node)
```

Лямбда AST · строки 30–35

```
29 Захват лямбды — []
32 Записывает в Node->bEnableAperture значение true
33 Записывает в Node->bEnableFocalLength значение true
34 Записывает в Node->bEnableFocusDistance значение true
```

<a id="sym-106317"></a>

## UE::Cameras::Test::CreatePrefabTestCameraRigs::__anon8ccd2b400202

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/CameraPrefabTests.cpp, строка 61 · function

```
UE::Cameras::Test::CreatePrefabTestCameraRigs::__anon8ccd2b400202(UCameraRigCameraNode* Node)
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — [InnerRig]
62 Вызывает Node->CameraRigReference.SetCameraRig(InnerRig)
```

<a id="sym-106318"></a>

## UE::Cameras::Test::CreatePrefabTestCameraRigs::__anon8ccd2b400302

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/CameraPrefabTests.cpp, строка 75 · function

```
UE::Cameras::Test::CreatePrefabTestCameraRigs::__anon8ccd2b400302(UCameraRigAsset* CameraRig, FNamedObjectRegistry* NamedObjectRegistry)
```

Лямбда AST · строки 75–80

```
74 Захват лямбды — []
76 Объявляет — UCameraRigCameraNode* FirstLevelPrefabNode = NamedObjectRegistry->Get<UCameraRigCameraNode>(TEXT("FirstLevelPrefabNode"));
77 Объявляет — FInstancedOverridablePropertyBag& Parameters = FirstLevelPrefabNode->CameraRigReference.GetParameters();
78 Вызывает Parameters.SetPropertyOverriden(TEXT("InnerFocusDistance"), true)
79 Записывает в Parameters.GetValueStruct<FFloatCameraParameter>(TEXT("InnerFocusDistance")).GetValue()->Value значение 600.f
```

<a id="sym-106319"></a>

## UE::Cameras::Test::CreatePrefabTestCameraRigs::__anon8ccd2b400402

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/CameraPrefabTests.cpp, строка 90 · function

```
UE::Cameras::Test::CreatePrefabTestCameraRigs::__anon8ccd2b400402(UCameraRigCameraNode* Node)
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — [FirstLevelRig]
91 Вызывает Node->CameraRigReference.SetCameraRig(FirstLevelRig)
```

<a id="sym-106320"></a>

## UE::Cameras::Test::CreatePrefabTestCameraRigs::__anon8ccd2b400502

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/CameraPrefabTests.cpp, строка 96 · function

```
UE::Cameras::Test::CreatePrefabTestCameraRigs::__anon8ccd2b400502(UCameraRigAsset* CameraRig, FNamedObjectRegistry* NamedObjectRegistry)
```

Лямбда AST · строки 96–101

```
95 Захват лямбды — []
97 Объявляет — UCameraRigCameraNode* SecondLevelPrefabNode = NamedObjectRegistry->Get<UCameraRigCameraNode>(TEXT("SecondLevelPrefabNode"));
98 Объявляет — FInstancedOverridablePropertyBag& Parameters = SecondLevelPrefabNode->CameraRigReference.GetParameters();
99 Вызывает Parameters.SetPropertyOverriden(TEXT("FirstLevelFocalLength"), true)
100 Записывает в Parameters.GetValueStruct<FFloatCameraParameter>(TEXT("FirstLevelFocalLength")).GetValue()->Value значение 16.f
```

<a id="sym-106321"></a>

## UE::Cameras::Test::RunCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/CameraPrefabTests.cpp, строка 108 · function

```
void UE::Cameras::Test::RunCameraRig(UCameraRigAsset * InCameraRig,FCameraPose & OutCameraPose)
```

AST · строки 108–127

```
110 Объявляет — TSharedRef<FCameraEvaluationContext> EvaluationContext = FCameraEvaluationContextAssembler() .MakeSingleDirector(InCameraRig) .Done() .BuildCameraAsset() .Get();
116 Объявляет — TSharedRef<FCameraSystemEvaluator> Evaluator = FCameraSystemEvaluatorAssembler::Build();
117 Вызывает Evaluator->PushEvaluationContext(EvaluationContext)
119 Записывает в EvaluationContext->GetInitialResult().bIsValid значение true
121 Объявляет — FCameraSystemEvaluationParams Params;
122 Записывает в Params.DeltaTime значение 0.3f
123 Вызывает Evaluator->Update(Params)
125 Объявляет — const FCameraSystemEvaluationResult& EvaluatedResult = Evaluator->GetEvaluatedResult();
126 Записывает в OutCameraPose значение EvaluatedResult.CameraPose
```

<a id="sym-106322"></a>

## FCameraRigPrefabDefaultsTest::RunTest

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/CameraPrefabTests.cpp, строка 132 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCameraRigPrefabDefaultsTest,"System.Engine.GameplayCameras.Prefab.Defaults",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FCameraRigPrefabDefaultsTest::RunTest(const FString & Parameters)
```

AST · строки 132–164

```
134 Объявляет — using namespace UE::Cameras;
135 Объявляет — using namespace UE::Cameras::Test;
137 Объявляет — TSharedRef<FNamedObjectRegistry> NamedObjectRegistry = CreatePrefabTestCameraRigs();
140 Объявляет — FCameraPose CameraPose;
141 Вызывает RunCameraRig(NamedObjectRegistry->Get<UCameraRigAsset>("InnerRig"), CameraPose)
142 Вызывает UTEST_EQUAL(TEXT("FocalLength"), CameraPose.GetFocalLength(), 22.f)
143 Вызывает UTEST_EQUAL(TEXT("Aperture"), CameraPose.GetAperture(), 3.f)
144 Вызывает UTEST_EQUAL(TEXT("FocusDistance"), CameraPose.GetFocusDistance(), 500.f)
148 Объявляет — FCameraPose CameraPose;
149 Вызывает RunCameraRig(NamedObjectRegistry->Get<UCameraRigAsset>("FirstLevelRig"), CameraPose)
150 Вызывает UTEST_EQUAL(TEXT("FocalLength"), CameraPose.GetFocalLength(), 18.f)
151 Вызывает UTEST_EQUAL(TEXT("Aperture"), CameraPose.GetAperture(), 4.5f)
152 Вызывает UTEST_EQUAL(TEXT("FocusDistance"), CameraPose.GetFocusDistance(), 600.f)
156 Объявляет — FCameraPose CameraPose;
157 Вызывает RunCameraRig(NamedObjectRegistry->Get<UCameraRigAsset>("SecondLevelRig"), CameraPose)
158 Вызывает UTEST_EQUAL(TEXT("FocalLength"), CameraPose.GetFocalLength(), 16.f)
159 Вызывает UTEST_EQUAL(TEXT("Aperture"), CameraPose.GetAperture(), 4.5f)
160 Вызывает UTEST_EQUAL(TEXT("FocusDistance"), CameraPose.GetFocusDistance(), 600.f)
163 Возвращает true
```

<a id="sym-106323"></a>

## UE::Cameras::Test::BuildCameraRigAsIfCooking

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/CameraRigAssetBuilderTests.cpp, строка 17 · function

```
void UE::Cameras::Test::BuildCameraRigAsIfCooking(UCameraRigAsset * CameraRig)
```

AST · строки 17–23

```
19 Объявляет — FCameraBuildLog BuildLog;
20 Вызывает BuildLog.SetForwardMessagesToLogging(true)
21 Объявляет — FCameraBuildContext BuildContext(BuildLog, ECameraBuildReason::Cooking);
22 Вызывает CameraRig->BuildCameraRig(BuildContext)
```

<a id="sym-106324"></a>

## FCameraRigAssetBuilderNullTest::RunTest

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/CameraRigAssetBuilderTests.cpp, строка 28 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCameraRigAssetBuilderNullTest,"System.Engine.GameplayCameras.CameraRigAssetBuilder.Null",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FCameraRigAssetBuilderNullTest::RunTest(const FString & Parameters)
```

AST · строки 28–40

```
30 Объявляет — using namespace UE::Cameras;
31 Объявляет — using namespace UE::Cameras::Test;
33 Объявляет — UCameraRigAsset* CameraRig = FCameraRigAssetAssembler(TEXT("EmptyTest")).Get();
34 Вызывает UTEST_EQUAL("Dirty status", CameraRig->BuildStatus, ECameraBuildStatus::Dirty)
36 Вызывает UE::Cameras::Test::BuildCameraRigAsIfCooking(CameraRig)
37 Вызывает UTEST_EQUAL("Clean status", CameraRig->BuildStatus, ECameraBuildStatus::Clean)
39 Возвращает true
```

<a id="sym-106325"></a>

## FCameraRigAssetBuilderSimpleAllocationTest::RunTest

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/CameraRigAssetBuilderTests.cpp, строка 43 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCameraRigAssetBuilderSimpleAllocationTest,"System.Engine.GameplayCameras.CameraRigAssetBuilder.SimpleAllocation",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FCameraRigAssetBuilderSimpleAllocationTest::RunTest(const FString & Parameters)
```

AST · строки 43–63

```
45 Объявляет — using namespace UE::Cameras;
46 Объявляет — using namespace UE::Cameras::Test;
48 Объявляет — UCameraRigAsset* CameraRig = FCameraRigAssetAssembler() .MakeRootNode<UArrayCameraNode>() .AddChild<UOffsetCameraNode>(&UArrayCameraNode::Children).Done() .Done() .Get();
54 Вызывает UTEST_EQUAL("No evaluator allocation info", CameraRig->AllocationInfo.EvaluatorInfo.TotalSizeof, 0)
55 Вызывает UE::Cameras::Test::BuildCameraRigAsIfCooking(CameraRig)
57 Объявляет — int32 TotalSizeof = UArrayCameraNode::GetEvaluatorAllocationInfo().Key;
58 Объявляет — const TTuple<int32, int32> OffsetEvaluatorInfo = UOffsetCameraNode::GetEvaluatorAllocationInfo();
59 Записывает в TotalSizeof значение Align(TotalSizeof, OffsetEvaluatorInfo.Value) + OffsetEvaluatorInfo.Key
60 Вызывает UTEST_EQUAL("Evaluator allocation info", CameraRig->AllocationInfo.EvaluatorInfo.TotalSizeof, TotalSizeof)
62 Возвращает true
```

<a id="sym-106326"></a>

## FCameraRigAssetBuilderSimpleParameterTest::RunTest

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/CameraRigAssetBuilderTests.cpp, строка 66 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCameraRigAssetBuilderSimpleParameterTest,"System.Engine.GameplayCameras.CameraRigAssetBuilder.SimpleParameter",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FCameraRigAssetBuilderSimpleParameterTest::RunTest(const FString & Parameters)
```

AST · строки 66–89

```
68 Объявляет — using namespace UE::Cameras;
69 Объявляет — using namespace UE::Cameras::Test;
71 Объявляет — UOffsetCameraNode* OffsetNode = nullptr;
72 Объявляет — UCameraRigAsset* CameraRig = FCameraRigAssetAssembler(TEXT("SimpleTest")) .MakeRootNode<UArrayCameraNode>() .AddChild<UOffsetCameraNode>(&UArrayCameraNode::Children) .Pin(OffsetNode) .Done() .Done() .AddBlendableParameter(TEXT("Test"), ECameraVariableType::Vector3d, OffsetNode, GET_MEMBER_NAME_CHECKED(UOffsetCameraNode, TranslationOffset)) .Get();
81 Вызывает UE::Cameras::Test::BuildCameraRigAsIfCooking(CameraRig)
83 Объявляет — UCameraObjectInterfaceBlendableParameter* Parameter = CameraRig->Interface.BlendableParameters[0];
84 Вызывает UTEST_EQUAL("Test parameter", Parameter->InterfaceParameterName, TEXT("Test"))
85 Вызывает UTEST_TRUE("Test parameter variable ID", Parameter->PrivateVariableID.IsValid())
86 Вызывает UTEST_EQUAL("Test node parameter", OffsetNode->TranslationOffset.VariableID, Parameter->PrivateVariableID)
88 Возвращает true
```

<a id="sym-106327"></a>

## FCameraRigAssetBuilderDrivenOverridesTest::RunTest

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/CameraRigAssetBuilderTests.cpp, строка 92 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCameraRigAssetBuilderDrivenOverridesTest,"System.Engine.GameplayCameras.CameraRigAssetBuilder.DrivenOverrides",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FCameraRigAssetBuilderDrivenOverridesTest::RunTest(const FString & Parameters)
```

AST · строки 92–228

```
94 Объявляет — using namespace UE::Cameras;
95 Объявляет — using namespace UE::Cameras::Test;
97 Объявляет — TSharedRef<FNamedObjectRegistry> Registry = MakeShared<FNamedObjectRegistry>();
101 Объявляет — UCameraRigAsset* InnerCameraRig = FCameraRigAssetAssembler(Registry, TEXT("InnerCameraRig")) .MakeArrayRootNode() .AddArrayChild<UOffsetCameraNode>().Named(TEXT("Offset")) .SetParameter(&UOffsetCameraNode::TranslationOffset, FVector3d(10, 20, 30)) .Done() .AddArrayChild<ULensParametersCameraNode>().Named(TEXT("Lens")) .SetParameter(&ULensParametersCameraNode::FocalLength, 20.f) .Done() .Done() .AddBlendableParameter(TEXT("OffsetParam"), ECameraVariableType::Vector3d, TEXT("Offset"), GET_MEMBER_NAME_CHECKED(UOffsetCameraNode, TranslationOffset)) .AddBlendableParameter(TEXT("FocalLengthParam"), ECameraVariableType::Float, TEXT("Lens"), GET_MEMBER_NAME_CHECKED(ULensParametersCameraNode, FocalLength)) .Get();
114 Вызывает UE::Cameras::Test::BuildCameraRigAsIfCooking(InnerCameraRig)
118 Объявляет — UCameraRigCameraNode* MiddlePrefabNode = nullptr;
120 Объявляет — UCameraRigAsset* MiddleCameraRig = FCameraRigAssetAssembler(Registry, TEXT("MiddleCameraRig")) .MakeRootNode<UCameraRigCameraNode>() .Pin(MiddlePrefabNode) .Setup([InnerCameraRig](UCameraRigCameraNode* Node, FNamedObjectRegistry* Registry) { Node->CameraRigReference.SetCameraRig(InnerCameraRig); FInstancedPropertyBag& ParameterOverrides = Node->CameraRigReference.GetParameters(); auto OffsetParamOverride = ParameterOverrides.GetValueStruct<FVector3dCameraParameter>("OffsetParam"); if (ensure(OffsetParamOverride.HasValue())) { OffsetParamOverride.GetValue()->Value = FVector3d(15, 25, 35); } auto FocalLengthParamOverride = ParameterOverrides.GetValueStruct<FFloatCameraParameter>("FocalLengthParam"); if (ensure(FocalLengthParamOverride.HasValue())) { FocalLengthParamOverride.GetValue()->Value = 25.f; } }) .Done() .AddBlendableParameter(TEXT("MiddleOffsetParam"), ECameraVariableType::Vector3d, MiddlePrefabNode, TEXT("OffsetParam")) .Get();
145 Вызывает UE::Cameras::Test::BuildCameraRigAsIfCooking(MiddleCameraRig)
149 Объявляет — UCameraRigCameraNode* OuterPrefabNode = nullptr;
151 Объявляет — UCameraRigAsset* OuterCameraRig = FCameraRigAssetAssembler(Registry, TEXT("OuterCameraRig")) .MakeRootNode<UCameraRigCameraNode>() .Pin(OuterPrefabNode) .Setup([MiddleCameraRig](UCameraRigCameraNode* Node, FNamedObjectRegistry* Registry) { Node->CameraRigReference.SetCameraRig(MiddleCameraRig); FInstancedPropertyBag& ParameterOverrides = Node->CameraRigReference.GetParameters(); auto MiddleOffsetParamOverride = ParameterOverrides.GetValueStruct<FVector3dCameraParameter>("MiddleOffsetParam"); if (ensure(MiddleOffsetParamOverride.HasValue())) { MiddleOffsetParamOverride.GetValue()->Value = FVector3d(20, 50, 70); } }) .Done() .Get();
169 Вызывает UE::Cameras::Test::BuildCameraRigAsIfCooking(OuterCameraRig)
171 Объявляет — UCameraObjectInterfaceBlendableParameter* OffsetParam = InnerCameraRig->Interface.BlendableParameters[0];
172 Объявляет — UCameraObjectInterfaceBlendableParameter* FocalLengthParam = InnerCameraRig->Interface.BlendableParameters[1];
176 Объявляет — UOffsetCameraNode* OffsetNode = Registry->Get<UOffsetCameraNode>("Offset");
177 Вызывает UTEST_EQUAL_EXPR(OffsetNode->TranslationOffset.VariableID, OffsetParam->PrivateVariableID)
179 Объявляет — ULensParametersCameraNode* LensNode = Registry->Get<ULensParametersCameraNode>("Lens");
180 Вызывает UTEST_EQUAL_EXPR(LensNode->FocalLength.VariableID, FocalLengthParam->PrivateVariableID)
186 Объявляет — FInstancedPropertyBag& ParameterOverrides = MiddlePrefabNode->CameraRigReference.GetParameters();
188 Объявляет — const FPropertyBagPropertyDesc* OffsetParamDesc = ParameterOverrides.FindPropertyDescByName("OffsetParam");
189 Объявляет — FVector3dCameraParameter* OffsetParamOverride = ParameterOverrides.GetValueStruct<FVector3dCameraParameter>("OffsetParam").GetValue();
190 Вызывает UTEST_NOT_NULL("OffsetParamDesc", OffsetParamDesc)
191 Вызывает UTEST_NOT_NULL("OffsetParamOverride", OffsetParamOverride)
193 Вызывает UTEST_EQUAL_EXPR(OffsetParamDesc->ID, OffsetParam->GetGuid())
194 Вызывает UTEST_EQUAL_EXPR(OffsetParamOverride->Value, FVector3d(15, 25, 35))
196 Объявляет — const FPropertyBagPropertyDesc* FocalLengthParamDesc = ParameterOverrides.FindPropertyDescByName("FocalLengthParam");
197 Объявляет — FFloatCameraParameter* FocalLengthParamOverride = ParameterOverrides.GetValueStruct<FFloatCameraParameter>("FocalLengthParam").GetValue();
198 Вызывает UTEST_NOT_NULL("FocalLengthParamDesc", FocalLengthParamDesc)
199 Вызывает UTEST_NOT_NULL("FocalLengthParamOverride", FocalLengthParamOverride)
201 Вызывает UTEST_EQUAL_EXPR(FocalLengthParamDesc->ID, FocalLengthParam->GetGuid())
202 Вызывает UTEST_EQUAL_EXPR(FocalLengthParamOverride->Value, 25.f)
205 Объявляет — UCameraObjectInterfaceBlendableParameter* MiddleOffsetParam = MiddleCameraRig->Interface.BlendableParameters[0];
207 Объявляет — FInstancedPropertyBag& ParameterOverrides = MiddlePrefabNode->CameraRigReference.GetParameters();
209 Объявляет — const FPropertyBagPropertyDesc* OffsetParamDesc = ParameterOverrides.FindPropertyDescByName("OffsetParam");
210 Объявляет — FVector3dCameraParameter* OffsetParamOverride = ParameterOverrides.GetValueStruct<FVector3dCameraParameter>("OffsetParam").GetValue();
211 Вызывает UTEST_EQUAL_EXPR(OffsetParamOverride->VariableID, MiddleOffsetParam->PrivateVariableID)
216 Объявляет — FInstancedPropertyBag& ParameterOverrides = OuterPrefabNode->CameraRigReference.GetParameters();
218 Объявляет — const FPropertyBagPropertyDesc* OffsetParamDesc = ParameterOverrides.FindPropertyDescByName("MiddleOffsetParam");
219 Объявляет — FVector3dCameraParameter* OffsetParamOverride = ParameterOverrides.GetValueStruct<FVector3dCameraParameter>("MiddleOffsetParam").GetValue();
220 Вызывает UTEST_NOT_NULL("OffsetParamDesc", OffsetParamDesc)
221 Вызывает UTEST_NOT_NULL("OffsetParamOverride", OffsetParamOverride)
223 Вызывает UTEST_EQUAL_EXPR(OffsetParamDesc->ID, MiddleOffsetParam->GetGuid())
224 Вызывает UTEST_EQUAL_EXPR(OffsetParamOverride->Value, FVector3d(20, 50, 70))
227 Возвращает true
```

<a id="sym-106328"></a>

## FCameraRigAssetBuilderDrivenOverridesTest::RunTest::__anon200cc0d90102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/CameraRigAssetBuilderTests.cpp, строка 124 · function

```
FCameraRigAssetBuilderDrivenOverridesTest::RunTest::__anon200cc0d90102(UCameraRigCameraNode* Node, FNamedObjectRegistry* Registry)
```

Лямбда AST · строки 124–140

```
123 Захват лямбды — [InnerCameraRig]
125 Вызывает Node->CameraRigReference.SetCameraRig(InnerCameraRig)
127 Объявляет — FInstancedPropertyBag& ParameterOverrides = Node->CameraRigReference.GetParameters();
129 Объявляет — auto OffsetParamOverride = ParameterOverrides.GetValueStruct<FVector3dCameraParameter>("OffsetParam");
130 Если (ensure(OffsetParamOverride.HasValue()))
132   Записывает в OffsetParamOverride.GetValue()->Value значение FVector3d(15, 25, 35)
135 Объявляет — auto FocalLengthParamOverride = ParameterOverrides.GetValueStruct<FFloatCameraParameter>("FocalLengthParam");
136 Если (ensure(FocalLengthParamOverride.HasValue()))
138   Записывает в FocalLengthParamOverride.GetValue()->Value значение 25.f
```

<a id="sym-106329"></a>

## FCameraRigAssetBuilderDrivenOverridesTest::RunTest::__anon200cc0d90202

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/CameraRigAssetBuilderTests.cpp, строка 155 · function

```
FCameraRigAssetBuilderDrivenOverridesTest::RunTest::__anon200cc0d90202(UCameraRigCameraNode* Node, FNamedObjectRegistry* Registry)
```

Лямбда AST · строки 155–165

```
154 Захват лямбды — [MiddleCameraRig]
156 Вызывает Node->CameraRigReference.SetCameraRig(MiddleCameraRig)
158 Объявляет — FInstancedPropertyBag& ParameterOverrides = Node->CameraRigReference.GetParameters();
160 Объявляет — auto MiddleOffsetParamOverride = ParameterOverrides.GetValueStruct<FVector3dCameraParameter>("MiddleOffsetParam");
161 Если (ensure(MiddleOffsetParamOverride.HasValue()))
163   Записывает в MiddleOffsetParamOverride.GetValue()->Value значение FVector3d(20, 50, 70)
```

<a id="sym-106330"></a>

## FCameraSystemFrameFlagsTest::RunTest

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/CameraSystemUpdateTests.cpp, строка 13 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCameraSystemFrameFlagsTest,"System.Engine.GameplayCameras.CameraSystem.FrameFlags",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FCameraSystemFrameFlagsTest::RunTest(const FString & Parameters)
```

AST · строки 13–80

```
15 Объявляет — using namespace UE::Cameras;
16 Объявляет — using namespace UE::Cameras::Test;
18 Объявляет — TSharedRef<FCameraEvaluationContext> EvaluationContext = FCameraEvaluationContextAssembler() .CreateCameraRig(TEXT("TestRig")) .MakeRootNode<UUpdateTrackerCameraNode>() .Done() .Done() .MakeSingleDirector() .Setup([](USingleCameraDirector* Director, FNamedObjectRegistry* NamedObjectRegistry) { Director->CameraRig = NamedObjectRegistry->Get<UCameraRigAsset>(TEXT("TestRig")); }) .Done() .BuildCameraAsset() .Get();
32 Объявляет — TSharedRef<FCameraSystemEvaluator> Evaluator = FCameraSystemEvaluatorAssembler::Build();
33 Вызывает Evaluator->PushEvaluationContext(EvaluationContext)
35 Записывает в EvaluationContext->GetInitialResult().bIsValid значение true
37 Объявляет — FCameraSystemEvaluationParams Params;
38 Записывает в Params.DeltaTime значение 0.3f
39 Вызывает Evaluator->Update(Params)
41 Объявляет — FCameraRigEvaluationInfo CameraRigInfo;
42 Объявляет — FRootCameraNodeEvaluator* RootEvaluator = Evaluator->GetRootNodeEvaluator();
43 Вызывает RootEvaluator->GetActiveCameraRigInfo(CameraRigInfo)
44 Вызывает UTEST_NOT_NULL("RootEvaluator", CameraRigInfo.RootEvaluator)
46 Объявляет — FUpdateTrackerCameraNodeEvaluator* UpdateTracker = CameraRigInfo.RootEvaluator->CastThis<FUpdateTrackerCameraNodeEvaluator>();
47 Вызывает UTEST_NOT_NULL("UpdateTracker", UpdateTracker)
50 Вызывает UTEST_EQUAL("NumReceivedUpdates", UpdateTracker->ReceivedUpdates.Num(), 1)
51 Объявляет — FTrackedUpdateInfo Update = UpdateTracker->ReceivedUpdates[0];
52 Вызывает UTEST_EQUAL("DeltaTime", Update.DeltaTime, 0.3f)
53 Вызывает UTEST_FALSE("IsCameraCut", Update.bIsCameraCut)
54 Вызывает UTEST_TRUE("IsFirstFrame", Update.bIsFirstFrame)
57 Вызывает Evaluator->Update(Params)
60 Вызывает UTEST_EQUAL("NumReceivedUpdates", UpdateTracker->ReceivedUpdates.Num(), 2)
61 Объявляет — FTrackedUpdateInfo Update = UpdateTracker->ReceivedUpdates[1];
62 Вызывает UTEST_EQUAL("DeltaTime", Update.DeltaTime, 0.3f)
63 Вызывает UTEST_FALSE("IsCameraCut", Update.bIsCameraCut)
64 Вызывает UTEST_FALSE("IsFirstFrame", Update.bIsFirstFrame)
67 Записывает в EvaluationContext->GetInitialResult().bIsCameraCut значение true
69 Вызывает Evaluator->Update(Params)
72 Вызывает UTEST_EQUAL("NumReceivedUpdates", UpdateTracker->ReceivedUpdates.Num(), 3)
73 Объявляет — FTrackedUpdateInfo Update = UpdateTracker->ReceivedUpdates[2];
74 Вызывает UTEST_EQUAL("DeltaTime", Update.DeltaTime, 0.3f)
75 Вызывает UTEST_TRUE("IsCameraCut", Update.bIsCameraCut)
76 Вызывает UTEST_FALSE("IsFirstFrame", Update.bIsFirstFrame)
79 Возвращает true
```

<a id="sym-106331"></a>

## FCameraSystemFrameFlagsTest::RunTest::__anond20e05980102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/CameraSystemUpdateTests.cpp, строка 25 · function

```
FCameraSystemFrameFlagsTest::RunTest::__anond20e05980102(USingleCameraDirector* Director, FNamedObjectRegistry* NamedObjectRegistry)
```

Лямбда AST · строки 25–27

```
24 Захват лямбды — []
26 Записывает в Director->CameraRig значение NamedObjectRegistry->Get<UCameraRigAsset>(TEXT("TestRig"))
```

<a id="sym-106332"></a>

## FGameplayCamerasCriticalDamperTest::RunTest

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/CriticalDamperTests.cpp, строка 10 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FGameplayCamerasCriticalDamperTest,"System.Engine.GameplayCameras.CriticalDamper",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FGameplayCamerasCriticalDamperTest::RunTest(const FString & Parameters)
```

AST · строки 10–114

```
12 Объявляет — using namespace UE::Cameras;
15 Объявляет — FCriticalDamper Damper(10.f);
16 Объявляет — float Test = Damper.Update(0, 1.f);
17 Вызывает UTEST_EQUAL("Dampen 0", Test, 0.f)
21 Объявляет — FCriticalDamper Damper(10.f);
22 Вызывает Damper.Reset(1, 0)
23 Цикл — for (int32 Frame = 0; Frame < 30; ++Frame)
25   Вызывает Damper.Update(0.34f)
27 Вызывает UTEST_EQUAL("Dampen 1", Damper.GetX0(), 0.f)
31 Объявляет — FCriticalDamper Damper(10.f);
32 Объявляет — float Value = 1.f;
33 Цикл — for (int32 Frame = 0; Frame < 30; ++Frame)
35   Записывает в Value значение Damper.Update(Value, 0.34f)
37 Вызывает UTEST_EQUAL("Dampen 1 with value passing", Damper.GetX0(), 0.f)
41 Объявляет — FCriticalDamper Damper(10.f);
42 Объявляет — float Value = 1.f;
43 Цикл — for (int32 Frame = 0; Frame < 30; ++Frame)
45   Записывает в Value значение Damper.Update(Value, 0, 0.34f)
47 Вызывает UTEST_EQUAL("Dampen 1 with state passing", Damper.GetX0(), 0.f)
51 Объявляет — FCriticalDamper Damper(10.f);
52 Объявляет — float Value = -1.f;
53 Цикл — for (int32 Frame = 0; Frame < 30; ++Frame)
55   Записывает в Value значение Damper.Update(Value, 0.34f)
57 Вызывает UTEST_EQUAL("Dampen -1", Damper.GetX0(), 0.f)
61 Объявляет — FCriticalDamper Damper(10.f);
62 Объявляет — float Value = 5.f;
63 Цикл — for (int32 Frame = 0; Frame < 40; ++Frame)
65   Записывает в Value значение Damper.Update(Value, 2.f, 0.34f)
67 Вызывает UTEST_EQUAL("Dampen 5->2 (X0)", Damper.GetX0(), 0.f)
68 Вызывает UTEST_EQUAL_TOLERANCE("Dampen 5->2", Value, 2.f, 0.00001f)
72 Объявляет — FCriticalDamper Damper1(10.f);
73 Вызывает Damper1.Reset(1, 0)
74 Вызывает Damper1.Update(0.34f)
75 Вызывает Damper1.Update(0.34f)
77 Объявляет — FCriticalDamper Damper2(10.f);
78 Вызывает Damper2.Reset(Damper1.GetX0(), Damper1.GetX0Derivative())
80 Вызывает UTEST_EQUAL("Framerate equivalence", Damper2.GetX0(), Damper1.GetX0())
81 Вызывает UTEST_EQUAL("Framerate equivalence", Damper2.GetX0Derivative(), Damper1.GetX0Derivative())
82 Вызывает UTEST_EQUAL("Framerate equivalence", Damper2.GetW0(), Damper1.GetW0())
83 Вызывает Damper1.Update(0.34f)
84 Вызывает Damper1.Update(0.34f)
85 Вызывает Damper2.Update(0.68f)
86 Вызывает UTEST_EQUAL_TOLERANCE("Framerate equivalence", Damper2.GetX0(), Damper1.GetX0(), 0.001f)
87 Вызывает UTEST_EQUAL_TOLERANCE("Framerate equivalence", Damper2.GetX0Derivative(), Damper1.GetX0Derivative(), 0.001f)
91 Объявляет — FCriticalDamper Damper1(10.f);
92 Вызывает Damper1.Reset(0, 0)
93 Объявляет — float X1 = 5.f;
94 Записывает в X1 значение Damper1.Update(X1, 6, 0.34f)
95 Записывает в X1 значение Damper1.Update(X1, 7, 0.34f)
96 Записывает в X1 значение Damper1.Update(X1, 8, 0.34f)
97 Записывает в X1 значение Damper1.Update(X1, 9, 0.34f)
98 Записывает в X1 значение Damper1.Update(X1, 10, 0.34f)
99 Записывает в X1 значение Damper1.Update(X1, 11, 0.34f)
101 Объявляет — FCriticalDamper Damper2(10.f);
102 Вызывает Damper2.Reset(0, 0)
103 Объявляет — float X2 = 5.f;
104 Записывает в X2 значение Damper2.Update(X2, 7, 0.68f)
105 Записывает в X2 значение Damper2.Update(X2, 9, 0.68f)
106 Записывает в X2 значение Damper2.Update(X2, 11, 0.68f)
108 Вызывает UTEST_EQUAL_TOLERANCE("Framerate equivalence", X2, X1, 0.001f)
109 Вызывает UTEST_EQUAL_TOLERANCE("Framerate equivalence", Damper2.GetX0(), Damper1.GetX0(), 0.001f)
110 Вызывает UTEST_EQUAL_TOLERANCE("Framerate equivalence", Damper2.GetX0Derivative(), Damper1.GetX0Derivative(), 0.001f)
113 Возвращает true
```

<a id="sym-106333"></a>

## UE::Cameras::Test::UE_DEFINE_CAMERA_NODE_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/GameplayCamerasTestObjects.cpp, строка 10 · function

```
UE::Cameras::Test::UE_DEFINE_CAMERA_NODE_EVALUATOR(FUpdateTrackerCameraNodeEvaluator)
```

Передаёт управление ReceivedUpdates.Add с аргументами FTrackedUpdateInfo { Params.DeltaTime, Params.bIsFirstFrame, OutResult.bIsCameraCut }. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 10–20

```
14 Вызывает ReceivedUpdates.Add(FTrackedUpdateInfo { Params.DeltaTime, Params.bIsFirstFrame, OutResult.bIsCameraCut })
```

<a id="sym-106334"></a>

## UE::Cameras::Test::UE_DEFINE_CAMERA_DIRECTOR_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/GameplayCamerasTestObjects.cpp, строка 22 · function

```
UE::Cameras::Test::UE_DEFINE_CAMERA_DIRECTOR_EVALUATOR(FFixedTextCameraDirectorEvaluator)
```

Границы Ctags · строки 22–28

```
26 Объявляет — const UFixedTestCameraDirector* FixedTestDirector = GetCameraDirectorAs<UFixedTestCameraDirector>();
27 Записывает в ActiveIndex значение FixedTestDirector->GetCameraRigIndex(InCameraRigName)
```

<a id="sym-106335"></a>

## UE::Cameras::Test::FFixedTextCameraDirectorEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/GameplayCamerasTestObjects.cpp, строка 30 · function

```
void UE::Cameras::Test::FFixedTextCameraDirectorEvaluator::OnRun(const FCameraDirectorEvaluationParams & Params,FCameraDirectorEvaluationResult & OutResult)
```

AST · строки 30–38

```
32 Объявляет — const UFixedTestCameraDirector* FixedTestDirector = GetCameraDirectorAs<UFixedTestCameraDirector>();
33 Объявляет — UCameraRigAsset* ChosenCameraRig = FixedTestDirector->GetCameraRig(ActiveIndex);
34 Если (ChosenCameraRig)
36   Вызывает OutResult.Add(GetEvaluationContext(), ChosenCameraRig)
```

<a id="sym-106336"></a>

## UE::Cameras::Test::UE_DEFINE_CAMERA_ACTION_EVALUATOR

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/GameplayCamerasTestObjects.cpp, строка 40 · function

```
UE::Cameras::Test::UE_DEFINE_CAMERA_ACTION_EVALUATOR(FUpdateTrackerCameraActionEvaluator)
```

Границы Ctags · строки 40–53

```
44 Объявляет — const UUpdateTrackerCameraAction* Action = GetCameraActionAs<UUpdateTrackerCameraAction>();
45 Если (ensure(Action))
47   Операция — ++NumUpdatesReceived
48   Если (NumUpdatesReceived >= Action->NumUpdates)
50     Записывает в OutResult.bIsActionFinished значение true
```

<a id="sym-106337"></a>

## UE::Cameras::Test::FUpdateTrackerCameraActionEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/GameplayCamerasTestObjects.cpp, строка 55 · function

```
void UE::Cameras::Test::FUpdateTrackerCameraActionEvaluator::OnSerialize(const FCameraActionEvaluatorSerializeParams & Params,FArchive & Ar)
```

AST · строки 55–58

```
57 Операция — Ar << NumUpdatesReceived
```

<a id="sym-106338"></a>

## UUpdateTrackerCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/GameplayCamerasTestObjects.cpp, строка 62 · function

```
FCameraNodeEvaluatorPtr UUpdateTrackerCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

AST · строки 62–66

```
64 Объявляет — using namespace UE::Cameras::Test;
65 Возвращает Builder.BuildEvaluator<FUpdateTrackerCameraNodeEvaluator>()
```

<a id="sym-106339"></a>

## UFixedTestCameraDirector::AddCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/GameplayCamerasTestObjects.cpp, строка 68 · function

```
void UFixedTestCameraDirector::AddCameraRig(UCameraRigAsset * InCameraRig,const FName InCameraRigName)
```

AST · строки 68–72

```
70 Вызывает CameraRigs.Add(InCameraRig)
71 Вызывает CameraRigNames.Add(InCameraRigName)
```

<a id="sym-106340"></a>

## UFixedTestCameraDirector::GetCameraRigIndex

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/GameplayCamerasTestObjects.cpp, строка 74 · function

```
int32 UFixedTestCameraDirector::GetCameraRigIndex(const FName InCameraRigName) const
```

AST · строки 74–82

```
76 Объявляет — const int32 FoundIndex = CameraRigNames.Find(InCameraRigName);
77 Если (CameraRigs.IsValidIndex(FoundIndex))
79   Возвращает FoundIndex
81 Возвращает INDEX_NONE
```

<a id="sym-106341"></a>

## UFixedTestCameraDirector::GetCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/GameplayCamerasTestObjects.cpp, строка 84 · function

```
UCameraRigAsset * UFixedTestCameraDirector::GetCameraRig(int32 Index) const
```

AST · строки 84–91

```
86 Если (CameraRigs.IsValidIndex(Index))
88   Возвращает CameraRigs[Index]
90 Возвращает nullptr
```

<a id="sym-106342"></a>

## UFixedTestCameraDirector::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/GameplayCamerasTestObjects.cpp, строка 93 · function

```
FCameraDirectorEvaluatorPtr UFixedTestCameraDirector::OnBuildEvaluator(FCameraDirectorEvaluatorBuilder & Builder) const
```

AST · строки 93–97

```
95 Объявляет — using namespace UE::Cameras::Test;
96 Возвращает Builder.BuildEvaluator<FFixedTextCameraDirectorEvaluator>()
```

<a id="sym-106343"></a>

## UFixedTestCameraDirector::OnGatherRigUsageInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/GameplayCamerasTestObjects.cpp, строка 99 · function

```
void UFixedTestCameraDirector::OnGatherRigUsageInfo(FCameraDirectorRigUsageInfo & UsageInfo) const
```

Передаёт управление UsageInfo.CameraRigs.Append с аргументами CameraRigs. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает UsageInfo.CameraRigs.Append(CameraRigs)
```

<a id="sym-106344"></a>

## UUpdateTrackerCameraAction::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/GameplayCamerasTestObjects.cpp, строка 104 · function

```
FCameraActionEvaluatorPtr UUpdateTrackerCameraAction::OnBuildEvaluator(FCameraActionEvaluatorBuilder & Builder) const
```

AST · строки 104–108

```
106 Объявляет — using namespace UE::Cameras::Test;
107 Возвращает Builder.BuildEvaluator<FUpdateTrackerCameraActionEvaluator>()
```

<a id="sym-106345"></a>

## UE::Cameras::Test::FUpdateTrackerCameraNodeEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/GameplayCamerasTestObjects.h, строка 37 · prototype

```
void UE::Cameras::Test::FUpdateTrackerCameraNodeEvaluator::OnRun(const FCameraNodeEvaluationParams & Params,FCameraNodeEvaluationResult & OutResult)
```

Комментарий исходника

```
FCameraNodeEvaluator interface.
```

<a id="sym-106346"></a>

## UE::Cameras::Test::FFixedTextCameraDirectorEvaluator::SetActiveCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/GameplayCamerasTestObjects.h, строка 46 · prototype

```
void UE::Cameras::Test::FFixedTextCameraDirectorEvaluator::SetActiveCameraRig(const FName InCameraRigName)
```

Реализация для этой записи пока не установлена.

<a id="sym-106347"></a>

## UE::Cameras::Test::FFixedTextCameraDirectorEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/GameplayCamerasTestObjects.h, строка 51 · prototype

```
void UE::Cameras::Test::FFixedTextCameraDirectorEvaluator::OnRun(const FCameraDirectorEvaluationParams & Params,FCameraDirectorEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106335)

Комментарий исходника

```
FCameraDirectorEvaluator interface.
```

<a id="sym-106348"></a>

## UE::Cameras::Test::FUpdateTrackerCameraActionEvaluator::OnPreScopeRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/GameplayCamerasTestObjects.h, строка 65 · prototype

```
void UE::Cameras::Test::FUpdateTrackerCameraActionEvaluator::OnPreScopeRun(const FCameraActionEvaluationParams & Params,FCameraActionEvaluationResult & OutResult)
```

Комментарий исходника

```
FCameraActionEvaluator interface.
```

<a id="sym-106349"></a>

## UE::Cameras::Test::FUpdateTrackerCameraActionEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/GameplayCamerasTestObjects.h, строка 66 · prototype

```
void UE::Cameras::Test::FUpdateTrackerCameraActionEvaluator::OnSerialize(const FCameraActionEvaluatorSerializeParams & Params,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0107.md#sym-106337)

<a id="sym-106350"></a>

## UUpdateTrackerCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/GameplayCamerasTestObjects.h, строка 83 · prototype

```
FCameraNodeEvaluatorPtr UUpdateTrackerCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106338)

Комментарий исходника

```
UCameraNode interface.
```

<a id="sym-106351"></a>

## UFixedTestCameraDirector::AddCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/GameplayCamerasTestObjects.h, строка 101 · prototype

```
void UFixedTestCameraDirector::AddCameraRig(UCameraRigAsset * InCameraRig,const FName InCameraRigName)
```

[Разбор связанной реализации](symbols-0107.md#sym-106339)

<a id="sym-106352"></a>

## UFixedTestCameraDirector::GetCameraRigIndex

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/GameplayCamerasTestObjects.h, строка 102 · prototype

```
int32 UFixedTestCameraDirector::GetCameraRigIndex(const FName InCameraRigName) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106340)

<a id="sym-106353"></a>

## UFixedTestCameraDirector::GetCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/GameplayCamerasTestObjects.h, строка 103 · prototype

```
UCameraRigAsset * UFixedTestCameraDirector::GetCameraRig(int32 Index) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106341)

<a id="sym-106354"></a>

## UFixedTestCameraDirector::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/GameplayCamerasTestObjects.h, строка 108 · prototype

```
FCameraDirectorEvaluatorPtr UFixedTestCameraDirector::OnBuildEvaluator(FCameraDirectorEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106342)

Комментарий исходника

```
UCameraDirector interface.
```

<a id="sym-106355"></a>

## UFixedTestCameraDirector::OnGatherRigUsageInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/GameplayCamerasTestObjects.h, строка 109 · prototype

```
void UFixedTestCameraDirector::OnGatherRigUsageInfo(FCameraDirectorRigUsageInfo & UsageInfo) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106343)

<a id="sym-106356"></a>

## UUpdateTrackerCameraAction::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Tests/GameplayCamerasTestObjects.h, строка 133 · prototype

```
FCameraActionEvaluatorPtr UUpdateTrackerCameraAction::OnBuildEvaluator(FCameraActionEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106344)

Комментарий исходника

```
UCameraAction interface.
```

<a id="sym-106357"></a>

## UIsCameraRigTransitionCondition::OnTransitionMatches

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Transitions/DefaultTransitionConditions.cpp, строка 7 · function

```
bool UIsCameraRigTransitionCondition::OnTransitionMatches(const FCameraRigTransitionConditionMatchParams & Params) const
```

AST · строки 7–12

```
9 Объявляет — const bool bPreviousMatches = (!PreviousCameraRig || PreviousCameraRig == Params.FromCameraRig);
10 Объявляет — const bool bNextMatches = (!NextCameraRig || NextCameraRig == Params.ToCameraRig);
11 Возвращает bPreviousMatches && bNextMatches
```

<a id="sym-106358"></a>

## UGameplayTagTransitionCondition::OnTransitionMatches

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/Transitions/GameplayTagTransitionConditions.cpp, строка 9 · function

```
bool UGameplayTagTransitionCondition::OnTransitionMatches(const FCameraRigTransitionConditionMatchParams & Params) const
```

AST · строки 9–46

```
11 Объявляет — bool bPreviousMatches = true;
13 Если (!PreviousGameplayTagQuery.IsEmpty())
15   Записывает в bPreviousMatches значение false
17   Если (Params.FromCameraRig)
19     Объявляет — FGameplayTagContainer TagContainer;
20     Вызывает Params.FromCameraRig->GetOwnedGameplayTags(TagContainer)
21     Если (TagContainer.MatchesQuery(PreviousGameplayTagQuery))
23       Записывает в bPreviousMatches значение true
28 Объявляет — bool bNextMatches = true;
30 Если (!NextGameplayTagQuery.IsEmpty())
32   Записывает в bNextMatches значение false
34   Если (Params.ToCameraRig)
36     Объявляет — FGameplayTagContainer TagContainer;
37     Вызывает Params.ToCameraRig->GetOwnedGameplayTags(TagContainer)
38     Если (TagContainer.MatchesQuery(NextGameplayTagQuery))
40       Записывает в bNextMatches значение true
45 Возвращает bPreviousMatches && bNextMatches
```

<a id="sym-106359"></a>

## UE::Cameras::TAccelerationDecelerationValueInterpolator::TAccelerationDecelerationValueInterpolator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/ValueInterpolators/AccelerationDecelerationValueInterpolator.cpp, строка 15 · function

```
UE::Cameras::TAccelerationDecelerationValueInterpolator::TAccelerationDecelerationValueInterpolator(const UAccelerationDecelerationValueInterpolator * InInterpolator)
```

AST · строки 15–17

```
16 Инициализирует — : TCameraValueInterpolator<ValueType>(InInterpolator)
17 Пустое тело функции.
```

<a id="sym-106360"></a>

## UE::Cameras::TAccelerationDecelerationValueInterpolator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/ValueInterpolators/AccelerationDecelerationValueInterpolator.cpp, строка 21 · prototype

```
void UE::Cameras::TAccelerationDecelerationValueInterpolator::OnRun(const FCameraValueInterpolationParams & Params,FCameraValueInterpolationResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106362)

<a id="sym-106361"></a>

## UE::Cameras::TAccelerationDecelerationValueInterpolator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/ValueInterpolators/AccelerationDecelerationValueInterpolator.cpp, строка 22 · prototype

```
void UE::Cameras::TAccelerationDecelerationValueInterpolator::OnSerialize(const FCameraValueInterpolatorSerializeParams & Params,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0107.md#sym-106363)

<a id="sym-106362"></a>

## UE::Cameras::TAccelerationDecelerationValueInterpolator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/ValueInterpolators/AccelerationDecelerationValueInterpolator.cpp, строка 30 · function

```
void UE::Cameras::TAccelerationDecelerationValueInterpolator::OnRun(const FCameraValueInterpolationParams & Params,FCameraValueInterpolationResult & OutResult)
```

AST · строки 30–93

```
65 Объявляет — const double DistanceToTarget = TCameraValueInterpolationTraits<ValueType>::Distance(this->CurrentValue, this->TargetValue);
66 Если (DistanceToTarget > 0)
68   Объявляет — const UAccelerationDecelerationValueInterpolator* SpeedInterpolator = this->template GetParametersAs<UAccelerationDecelerationValueInterpolator>();
69   Объявляет — const double MaxSpeed = FMath::Min( SpeedInterpolator->MaxSpeed, FMath::Sqrt(2.0 * SpeedInterpolator->Deceleration * DistanceToTarget));
72   Записывает в CurrentSpeed значение FMath::Min(CurrentSpeed + SpeedInterpolator->Acceleration * Params.DeltaTime, MaxSpeed)
74   Объявляет — const double DistanceThisFrame = CurrentSpeed * Params.DeltaTime;
75   Если (DistanceThisFrame >= DistanceToTarget)
77     Записывает в CurrentSpeed значение 0
78     Записывает в this->CurrentValue значение this->TargetValue
79     Записывает в this->bIsFinished значение true
81   Иначе
83     Объявляет — const ValueType Direction = TCameraValueInterpolationTraits<ValueType>::Direction(this->CurrentValue, this->TargetValue);
84     Записывает в this->CurrentValue значение this->CurrentValue + Direction * DistanceThisFrame
87 Иначе
89   Записывает в this->CurrentSpeed значение 0
90   Записывает в this->CurrentValue значение this->TargetValue
91   Записывает в this->bIsFinished значение true
```

<a id="sym-106363"></a>

## UE::Cameras::TAccelerationDecelerationValueInterpolator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/ValueInterpolators/AccelerationDecelerationValueInterpolator.cpp, строка 96 · function

```
void UE::Cameras::TAccelerationDecelerationValueInterpolator::OnSerialize(const FCameraValueInterpolatorSerializeParams & Params,FArchive & Ar)
```

AST · строки 96–99

```
98 Операция — Ar << CurrentSpeed
```

<a id="sym-106364"></a>

## UE::Cameras::TCriticalDamperValueInterpolator::TCriticalDamperValueInterpolator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/ValueInterpolators/CriticalDamperValueInterpolator.cpp, строка 17 · function

```
UE::Cameras::TCriticalDamperValueInterpolator::TCriticalDamperValueInterpolator(const UCriticalDamperValueInterpolator * InInterpolator)
```

AST · строки 17–19

```
18 Инициализирует — : TCameraValueInterpolator<ValueType>(InInterpolator)
19 Пустое тело функции.
```

<a id="sym-106365"></a>

## UE::Cameras::TCriticalDamperValueInterpolator::OnReset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/ValueInterpolators/CriticalDamperValueInterpolator.cpp, строка 23 · prototype

```
void UE::Cameras::TCriticalDamperValueInterpolator::OnReset(ValueTypeParam OldCurrentValue,ValueTypeParam OldTargetValue)
```

[Разбор связанной реализации](symbols-0107.md#sym-106368)

<a id="sym-106366"></a>

## UE::Cameras::TCriticalDamperValueInterpolator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/ValueInterpolators/CriticalDamperValueInterpolator.cpp, строка 24 · prototype

```
void UE::Cameras::TCriticalDamperValueInterpolator::OnRun(const FCameraValueInterpolationParams & Params,FCameraValueInterpolationResult & OutResult)
```

[Разбор связанной реализации](symbols-0107.md#sym-106369)

<a id="sym-106367"></a>

## UE::Cameras::TCriticalDamperValueInterpolator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/ValueInterpolators/CriticalDamperValueInterpolator.cpp, строка 25 · prototype

```
void UE::Cameras::TCriticalDamperValueInterpolator::OnSerialize(const FCameraValueInterpolatorSerializeParams & Params,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0107.md#sym-106370)

<a id="sym-106368"></a>

## UE::Cameras::TCriticalDamperValueInterpolator::OnReset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/ValueInterpolators/CriticalDamperValueInterpolator.cpp, строка 34 · function

```
void UE::Cameras::TCriticalDamperValueInterpolator::OnReset(ValueTypeParam OldCurrentValue,ValueTypeParam OldTargetValue)
```

AST · строки 34–38

```
36 Объявляет — const double DistanceToTarget = TCameraValueInterpolationTraits<ValueType>::Distance(this->CurrentValue, this->TargetValue);
37 Вызывает Damper.Reset(DistanceToTarget, Damper.GetX0Derivative())
```

<a id="sym-106369"></a>

## UE::Cameras::TCriticalDamperValueInterpolator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/ValueInterpolators/CriticalDamperValueInterpolator.cpp, строка 41 · function

```
void UE::Cameras::TCriticalDamperValueInterpolator::OnRun(const FCameraValueInterpolationParams & Params,FCameraValueInterpolationResult & OutResult)
```

AST · строки 41–57

```
43 Объявляет — const double DistanceToTarget = TCameraValueInterpolationTraits<ValueType>::Distance(this->CurrentValue, this->TargetValue);
44 Если (bIsFirstFrame)
46   Объявляет — const UCriticalDamperValueInterpolator* CriticalDamperInterpolator = this->template GetParametersAs<UCriticalDamperValueInterpolator>();
47   Вызывает Damper.SetW0(CriticalDamperInterpolator->DampingFactor)
48   Вызывает Damper.Reset(DistanceToTarget, 0)
49   Записывает в bIsFirstFrame значение false
52 Объявляет — const double NextDistanceToTarget = Damper.Update(DistanceToTarget, Params.DeltaTime);
53 Объявляет — const double ClosingDistance = DistanceToTarget - NextDistanceToTarget;
54 Объявляет — const ValueType Direction = TCameraValueInterpolationTraits<ValueType>::Direction(this->CurrentValue, this->TargetValue);
55 Записывает в this->CurrentValue значение this->CurrentValue + Direction * ClosingDistance
56 Записывает в this->bIsFinished значение ClosingDistance <= UE_DOUBLE_SMALL_NUMBER
```

<a id="sym-106370"></a>

## UE::Cameras::TCriticalDamperValueInterpolator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/ValueInterpolators/CriticalDamperValueInterpolator.cpp, строка 60 · function

```
void UE::Cameras::TCriticalDamperValueInterpolator::OnSerialize(const FCameraValueInterpolatorSerializeParams & Params,FArchive & Ar)
```

AST · строки 60–64

```
62 Операция — Ar << Damper
63 Операция — Ar << bIsFirstFrame
```

<a id="sym-106371"></a>

## UE::Cameras::TDoubleIIRValueInterpolator::TDoubleIIRValueInterpolator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/ValueInterpolators/DoubleIIRValueInterpolator.cpp, строка 17 · function

```
UE::Cameras::TDoubleIIRValueInterpolator::TDoubleIIRValueInterpolator(const UDoubleIIRValueInterpolator * InParameters)
```

AST · строки 17–22

```
18 Инициализирует — : TCameraValueInterpolator<ValueType>(InParameters) , IntermediateInterpolator(InParameters->IntermediateSpeed, InParameters->bUseFixedStep) , PrimaryInterpolator(InParameters->PrimarySpeed, InParameters->bUseFixedStep) , bUseFixedStep(InParameters->bUseFixedStep)
22 Пустое тело функции.
```

<a id="sym-106372"></a>

## UE::Cameras::TDoubleIIRValueInterpolator::OnReset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/ValueInterpolators/DoubleIIRValueInterpolator.cpp, строка 28 · function

```
void UE::Cameras::TDoubleIIRValueInterpolator::OnReset(ValueTypeParam OldCurrentValue,ValueTypeParam OldTargetValue)
```

AST · строки 28–32

```
30 Вызывает IntermediateInterpolator.Reset(this->CurrentValue, this->TargetValue)
31 Вызывает PrimaryInterpolator.Reset(this->CurrentValue, this->TargetValue)
```

<a id="sym-106373"></a>

## UE::Cameras::TDoubleIIRValueInterpolator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/ValueInterpolators/DoubleIIRValueInterpolator.cpp, строка 34 · function

```
void UE::Cameras::TDoubleIIRValueInterpolator::OnRun(const FCameraValueInterpolationParams & Params,FCameraValueInterpolationResult & OutResult)
```

AST · строки 34–67

```
36 Если (bUseFixedStep)
38   Объявляет — float RemainingTime = Params.DeltaTime;
41   Объявляет — ValueType LastToTargetValue(this->TargetValue - LastTargetValue);
42   Если (std::is_same_v<FRotator3d, ValueType>)
44     Записывает в LastToTargetValue значение LastToTargetValue.GetNormalized()
46   Объявляет — const ValueType EquilibriumStepRate = LastToTargetValue * (1.f / RemainingTime);
48   Объявляет — ValueType LerpedTargetValue = LastTargetValue;
50   Цикл с условием — while (RemainingTime > KINDA_SMALL_NUMBER)
52     Объявляет — const float StepTime = FMath::Min(MaxSubstepTime, RemainingTime);
54     Обновляет LerpedTargetValue операцией += с EquilibriumStepRate * StepTime
55     Обновляет RemainingTime операцией -= с StepTime
57     Вызывает RunSubstep(LerpedTargetValue, StepTime, OutResult)
60   Записывает в this->CurrentValue значение PrimaryInterpolator.GetCurrentValue()
61   Записывает в LastTargetValue значение this->TargetValue
63 Иначе
65   Записывает в this->CurrentValue значение RunSubstep(this->TargetValue, Params.DeltaTime, OutResult)
```

<a id="sym-106374"></a>

## UE::Cameras::TDoubleIIRValueInterpolator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/ValueInterpolators/DoubleIIRValueInterpolator.cpp, строка 69 · function

```
void UE::Cameras::TDoubleIIRValueInterpolator::OnSerialize(const FCameraValueInterpolatorSerializeParams & Params,FArchive & Ar)
```

AST · строки 69–76

```
71 Вызывает IntermediateInterpolator.Serialize(Params, Ar)
72 Вызывает PrimaryInterpolator.Serialize(Params, Ar)
74 Операция — Ar << LastTargetValue
75 Операция — Ar << bUseFixedStep
```

<a id="sym-106375"></a>

## UE::Cameras::TDoubleIIRValueInterpolator::RunSubstep

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Private/ValueInterpolators/DoubleIIRValueInterpolator.cpp, строка 80 · function

```
ValueType UE::Cameras::TDoubleIIRValueInterpolator::RunSubstep(ValueType SubstepTargetValue,float SubstepDeltaTime,FCameraValueInterpolationResult & OutResult)
```

AST · строки 80–90

```
82 Объявляет — FCameraValueInterpolationParams SubParams;
83 Записывает в SubParams.DeltaTime значение SubstepDeltaTime
85 Вызывает IntermediateInterpolator.Reset(IntermediateInterpolator.GetCurrentValue(), SubstepTargetValue)
86 Объявляет — ValueType IntermediateValue = IntermediateInterpolator.Run(SubParams, OutResult);
88 Вызывает PrimaryInterpolator.Reset(PrimaryInterpolator.GetCurrentValue(), IntermediateValue)
89 Возвращает PrimaryInterpolator.Run(SubParams, OutResult)
```

<a id="sym-106376"></a>

## UAimAtActorCameraAction::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Actions/AimAtActorCameraAction.h, строка 34 · prototype

```
FCameraActionEvaluatorPtr UAimAtActorCameraAction::OnBuildEvaluator(FCameraActionEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0104.md#sym-103901)

Комментарий исходника

```
UCameraAction interface.
```

<a id="sym-106377"></a>

## UAimAtCameraAction::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Actions/AimAtCameraAction.h, строка 26 · prototype

```
FCameraActionEvaluatorPtr UAimAtCameraAction::OnBuildEvaluator(FCameraActionEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0104.md#sym-103904)

Комментарий исходника

```
UCameraAction interface.
```

<a id="sym-106378"></a>

## UE::Cameras::FBaseAimAtCameraActionEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Actions/BaseAimAtCameraAction.h, строка 62 · prototype

```
void UE::Cameras::FBaseAimAtCameraActionEvaluator::OnInitialize(const FCameraActionEvaluatorInitializeParams & Params,FCameraActionEvaluationResult & OutResult)
```

Комментарий исходника

```
FCameraActionEvaluator
```

<a id="sym-106379"></a>

## UE::Cameras::FBaseAimAtCameraActionEvaluator::OnPreScopeRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Actions/BaseAimAtCameraAction.h, строка 63 · prototype

```
void UE::Cameras::FBaseAimAtCameraActionEvaluator::OnPreScopeRun(const FCameraActionEvaluationParams & Params,FCameraActionEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0104.md#sym-103907)

<a id="sym-106380"></a>

## UE::Cameras::FBaseAimAtCameraActionEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Actions/BaseAimAtCameraAction.h, строка 64 · prototype

```
void UE::Cameras::FBaseAimAtCameraActionEvaluator::OnSerialize(const FCameraActionEvaluatorSerializeParams & Params,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0104.md#sym-103914)

<a id="sym-106381"></a>

## UE::Cameras::FBaseAimAtCameraActionEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Actions/BaseAimAtCameraAction.h, строка 66 · prototype

```
void UE::Cameras::FBaseAimAtCameraActionEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-106382"></a>

## UE::Cameras::FBaseAimAtCameraActionEvaluator::UpdateTargetLocation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Actions/BaseAimAtCameraAction.h, строка 72 · prototype

```
FVector3d UE::Cameras::FBaseAimAtCameraActionEvaluator::UpdateTargetLocation(const FCameraActionEvaluationParams & Params,const FCameraActionEvaluationResult & Result)
```

[Разбор связанной реализации](symbols-0104.md#sym-103906)

Комментарий исходника

```
FBaseAimAtCameraActionEvaluator
```

<a id="sym-106383"></a>

## UE::Cameras::FBaseAimAtCameraActionEvaluator::LockUserInputThisFrame

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Actions/BaseAimAtCameraAction.h, строка 76 · prototype

```
void UE::Cameras::FBaseAimAtCameraActionEvaluator::LockUserInputThisFrame(const FCameraActionEvaluationParams & Params)
```

[Разбор связанной реализации](symbols-0104.md#sym-103908)

<a id="sym-106384"></a>

## UE::Cameras::FBaseAimAtCameraActionEvaluator::RunPreviewEvaluation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Actions/BaseAimAtCameraAction.h, строка 77 · prototype

```
void UE::Cameras::FBaseAimAtCameraActionEvaluator::RunPreviewEvaluation(const FCameraActionEvaluationParams & Params,const FCameraNodeEvaluationResult & Result)
```

[Разбор связанной реализации](symbols-0104.md#sym-103909)

<a id="sym-106385"></a>

## UE::Cameras::FBaseAimAtCameraActionEvaluator::ComputeDesiredCorrection

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Actions/BaseAimAtCameraAction.h, строка 78 · prototype

```
bool UE::Cameras::FBaseAimAtCameraActionEvaluator::ComputeDesiredCorrection(const FCameraActionEvaluationParams & Params,FRotator3d & OutCorrection)
```

[Разбор связанной реализации](symbols-0104.md#sym-103910)

<a id="sym-106386"></a>

## UE::Cameras::FBaseAimAtCameraActionEvaluator::ExecuteYawPitchCorrection

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Actions/BaseAimAtCameraAction.h, строка 79 · prototype

```
bool UE::Cameras::FBaseAimAtCameraActionEvaluator::ExecuteYawPitchCorrection(const FCameraActionEvaluationParams & Params,const FRotator3d & Correction)
```

[Разбор связанной реализации](symbols-0104.md#sym-103911)

<a id="sym-106387"></a>

## UE::Cameras::FBaseAimAtCameraActionEvaluator::ContinueAimAction

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Actions/BaseAimAtCameraAction.h, строка 81 · prototype

```
bool UE::Cameras::FBaseAimAtCameraActionEvaluator::ContinueAimAction(const FCameraActionEvaluationParams & Params,FCameraActionEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0104.md#sym-103912)

<a id="sym-106388"></a>

## UE::Cameras::FBaseAimAtCameraActionEvaluator::KeepLockOn

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Actions/BaseAimAtCameraAction.h, строка 82 · prototype

```
bool UE::Cameras::FBaseAimAtCameraActionEvaluator::KeepLockOn(const FCameraActionEvaluationParams & Params,FCameraActionEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0104.md#sym-103913)

<a id="sym-106389"></a>

## UE::Cameras::TScopedConstruction::TScopedConstruction

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 37 · function

```
UE::Cameras::TScopedConstruction::TScopedConstruction(ParentType & InParent)
```

AST · строки 37–39

```
38 Инициализирует — : Parent(InParent)
39 Пустое тело функции.
```

<a id="sym-106390"></a>

## UE::Cameras::TScopedConstruction::Done

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 42 · function

```
ParentType & UE::Cameras::TScopedConstruction::Done()
```

Границы Ctags · строки 42–42

```
42 Возвращает Parent
```

<a id="sym-106391"></a>

## UE::Cameras::TCameraObjectInitializer::Set

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 58 · function

```
TCameraObjectInitializer<ObjectType> & UE::Cameras::TCameraObjectInitializer::Set(PropertyType ObjectType::* Field,typename TCallTraits<PropertyType>::ParamType Value)
```

Границы Ctags с фрагментами · строки 58–63

```
60 Объявляет — PropertyType& FieldPtr = (Object->*Field);
61 Записывает в FieldPtr значение Value
62 Возвращает *this
```

<a id="sym-106392"></a>

## UE::Cameras::TCameraObjectInitializer::Add

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 67 · function

```
TCameraObjectInitializer<ObjectType> & UE::Cameras::TCameraObjectInitializer::Add(TArray<ItemType> ObjectType::* Field,typename TCallTraits<ItemType>::ParamType NewItem)
```

Границы Ctags с фрагментами · строки 67–72

```
69 Объявляет — TArray<ItemType>& ArrayPtr = (Object->*Field);
70 Вызывает ArrayPtr.Add(NewItem)
71 Возвращает *this
```

<a id="sym-106393"></a>

## UE::Cameras::TCameraObjectInitializer::SetObject

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 76 · function

```
void UE::Cameras::TCameraObjectInitializer::SetObject(ObjectType * InObject)
```

Выполняет присваивание Object из InObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–79

```
78 Записывает в Object значение InObject
```

<a id="sym-106394"></a>

## UE::Cameras::FNamedObjectRegistry::Register

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 94 · function

```
void UE::Cameras::FNamedObjectRegistry::Register(UObject * InObject,const FString & InName)
```

AST · строки 94–100

```
96 Если (ensure(InObject && !InName.IsEmpty()))
98   Вызывает NamedObjects.Add(InName, InObject)
```

<a id="sym-106395"></a>

## UE::Cameras::FNamedObjectRegistry::Get

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 103 · function

```
UObject * UE::Cameras::FNamedObjectRegistry::Get(const FString & InName) const
```

AST · строки 103–110

```
105 Если (UObject* const* Found = NamedObjects.Find(InName))
107   Возвращает *Found
109 Возвращает nullptr
```

<a id="sym-106396"></a>

## UE::Cameras::FNamedObjectRegistry::Get

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 114 · function

```
ObjectClass * UE::Cameras::FNamedObjectRegistry::Get(const FString & InName) const
```

AST · строки 114–117

```
116 Возвращает CastChecked<ObjectClass>(Get(InName))
```

<a id="sym-106397"></a>

## UE::Cameras::IHasNamedObjectRegistry::~IHasNamedObjectRegistry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 129 · prototype

```
UE::Cameras::IHasNamedObjectRegistry::~IHasNamedObjectRegistry()
```

Явное объявление · строки 129–129

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-106398"></a>

## UE::Cameras::IHasNamedObjectRegistry::GetNamedObjectRegistry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 131 · prototype

```
TSharedPtr<FNamedObjectRegistry> UE::Cameras::IHasNamedObjectRegistry::GetNamedObjectRegistry()
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-106399"></a>

## UE::Cameras::TCameraNodeAssembler::TCameraNodeAssembler

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 152 · function

```
UE::Cameras::TCameraNodeAssembler::TCameraNodeAssembler(ParentType & InParent,UObject * Outer=nullptr)
```

AST · строки 152–161

```
153 Инициализирует — : TScopedConstruction<ParentType>(InParent)
155 Если (Outer == nullptr)
157   Записывает в Outer значение GetTransientPackage()
159 Записывает в CameraNode значение NewObject<NodeType>(Outer)
160 Вызывает TCameraObjectInitializer<NodeType>::SetObject(CameraNode)
```

<a id="sym-106400"></a>

## UE::Cameras::TCameraNodeAssembler::Get

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 164 · function

```
NodeType * UE::Cameras::TCameraNodeAssembler::Get() const
```

AST · строки 164–164

```
164 Возвращает CameraNode
```

<a id="sym-106401"></a>

## UE::Cameras::TCameraNodeAssembler::Pin

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 167 · function

```
ThisType & UE::Cameras::TCameraNodeAssembler::Pin(NodeType * & OutPtr)
```

Границы Ctags · строки 167–167

```
167 Записывает в OutPtr значение CameraNode
167 Возвращает *this
```

<a id="sym-106402"></a>

## UE::Cameras::TCameraNodeAssembler::Named

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 171 · function

```
ThisType & UE::Cameras::TCameraNodeAssembler::Named(const TCHAR * InName)
```

Границы Ctags · строки 171–179

```
173 Объявляет — TSharedPtr<FNamedObjectRegistry> NamedObjectRegistry = GetNamedObjectRegistry();
174 Если (ensure(NamedObjectRegistry))
176   Вызывает NamedObjectRegistry->Register(CameraNode, InName)
178 Возвращает *this
```

<a id="sym-106403"></a>

## UE::Cameras::TCameraNodeAssembler::SetParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 183 · function

```
ThisType & UE::Cameras::TCameraNodeAssembler::SetParameter(ParameterType NodeType::* ParameterField,typename TCallTraits<typename ParameterType::ValueType>::ParamType Value)
```

Границы Ctags с фрагментами · строки 183–190

```
187 Объявляет — ParameterType& ParameterRef = (CameraNode->*ParameterField);
188 Записывает в ParameterRef.Value значение Value
189 Возвращает *this
```

<a id="sym-106404"></a>

## UE::Cameras::TCameraNodeAssembler::Setup

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 195 · function

```
ThisType & UE::Cameras::TCameraNodeAssembler::Setup(TFunction<void (NodeType *)> SetupCallback)
```

Границы Ctags · строки 195–199

```
197 Вызывает SetupCallback(CameraNode)
198 Возвращает *this
```

<a id="sym-106405"></a>

## UE::Cameras::TCameraNodeAssembler::Setup

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 204 · function

```
ThisType & UE::Cameras::TCameraNodeAssembler::Setup(TFunction<void (NodeType *,FNamedObjectRegistry *)> SetupCallback)
```

Границы Ctags · строки 204–209

```
206 Объявляет — TSharedPtr<FNamedObjectRegistry> NamedObjectRegistry = GetNamedObjectRegistry();
207 Вызывает SetupCallback(CameraNode, NamedObjectRegistry.Get())
208 Возвращает *this
```

<a id="sym-106406"></a>

## UE::Cameras::TCameraNodeAssembler::AddChild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 222 · function

```
TCameraNodeAssembler<ThisType,ChildNodeType> UE::Cameras::TCameraNodeAssembler::AddChild(TArray<TObjectPtr<ArrayItemType>> NodeType::* ArrayField)
```

AST с фрагментами · строки 222–228

```
224 Объявляет — TCameraNodeAssembler<ThisType, ChildNodeType> ChildAssembler(*this, CameraNode->GetOuter());
225 Объявляет — TArray<TObjectPtr<ArrayItemType>>& ArrayRef = (CameraNode->*ArrayField);
226 Вызывает ArrayRef.Add(ChildAssembler.Get())
227 Возвращает ChildAssembler
```

<a id="sym-106407"></a>

## UE::Cameras::TCameraNodeAssembler::AddArrayChild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 240 · function

```
TCameraNodeAssembler<ThisType,ChildNodeType> UE::Cameras::TCameraNodeAssembler::AddArrayChild()
```

AST · строки 240–245

```
242 Объявляет — TCameraNodeAssembler<ThisType, ChildNodeType> ChildAssembler(*this, CameraNode->GetOuter());
243 Вызывает CastChecked<UArrayCameraNode>(CameraNode)->Children.Add(ChildAssembler.Get())
244 Возвращает ChildAssembler
```

<a id="sym-106408"></a>

## UE::Cameras::TCameraNodeAssembler::operator TCameraNodeAssembler<ParentType,OtherNodeType>

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 256 · function

```
UE::Cameras::TCameraNodeAssembler::operator TCameraNodeAssembler<ParentType,OtherNodeType>() const
```

Границы Ctags · строки 256–262

```
258 Возвращает TCameraNodeAssembler<ParentType, OtherNodeType>( EForceReuseCameraNode::Yes, TScopedConstruction<ParentType>::Parent, CameraNode)
```

<a id="sym-106409"></a>

## UE::Cameras::TCameraNodeAssembler::GetNamedObjectRegistry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 265 · function

```
TSharedPtr<FNamedObjectRegistry> UE::Cameras::TCameraNodeAssembler::GetNamedObjectRegistry()
```

AST · строки 265–275

```
267 Если (TPointerIsConvertibleFromTo<ParentType, IHasNamedObjectRegistry>::Value)
269   Возвращает TScopedConstruction<ParentType>::Parent.GetNamedObjectRegistry()
271 Иначе
273   Возвращает nullptr
```

<a id="sym-106410"></a>

## UE::Cameras::TCameraNodeAssembler::TCameraNodeAssembler

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 281 · function

```
UE::Cameras::TCameraNodeAssembler::TCameraNodeAssembler(EForceReuseCameraNode ForceReuse,ParentType & InParent,NodeType * ExistingCameraNode)
```

AST · строки 281–286

```
282 Инициализирует — : TScopedConstruction<ParentType>(InParent) , CameraNode(ExistingCameraNode)
285 Вызывает TCameraObjectInitializer<NodeType>::SetObject(CameraNode)
```

<a id="sym-106411"></a>

## UE::Cameras::TCameraRigTransitionAssembler::TCameraRigTransitionAssembler

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 307 · function

```
UE::Cameras::TCameraRigTransitionAssembler::TCameraRigTransitionAssembler(ParentType & InParent,UObject * Outer=nullptr)
```

AST · строки 307–317

```
308 Инициализирует — : TScopedConstruction<ParentType>(InParent)
310 Если (Outer == nullptr)
312   Записывает в Outer значение GetTransientPackage()
315 Записывает в Transition значение NewObject<UCameraRigTransition>(Outer)
316 Вызывает TCameraObjectInitializer<UCameraRigTransition>::SetObject(Transition)
```

<a id="sym-106412"></a>

## UE::Cameras::TCameraRigTransitionAssembler::Get

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 320 · function

```
UCameraRigTransition * UE::Cameras::TCameraRigTransitionAssembler::Get() const
```

AST · строки 320–320

```
320 Возвращает Transition
```

<a id="sym-106413"></a>

## UE::Cameras::TCameraRigTransitionAssembler::Pin

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 323 · function

```
ThisType & UE::Cameras::TCameraRigTransitionAssembler::Pin(UCameraRigTransition * & OutPtr)
```

Границы Ctags · строки 323–323

```
323 Записывает в OutPtr значение Transition
323 Возвращает *this
```

<a id="sym-106414"></a>

## UE::Cameras::TCameraRigTransitionAssembler::Named

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 327 · function

```
ThisType & UE::Cameras::TCameraRigTransitionAssembler::Named(const TCHAR * InName)
```

Границы Ctags · строки 327–335

```
329 Объявляет — TSharedPtr<FNamedObjectRegistry> NamedObjectRegistry = GetNamedObjectRegistry();
330 Если (ensure(NamedObjectRegistry))
332   Вызывает NamedObjectRegistry->Register(Transition, InName)
334 Возвращает *this
```

<a id="sym-106415"></a>

## UE::Cameras::TCameraRigTransitionAssembler::MakeBlend

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 345 · function

```
TCameraNodeAssembler<ThisType,BlendType> UE::Cameras::TCameraRigTransitionAssembler::MakeBlend()
```

AST · строки 345–350

```
347 Объявляет — TCameraNodeAssembler<ThisType, BlendType> BlendAssembler(*this, Transition->GetOuter());
348 Записывает в Transition->Blend значение BlendAssembler.Get()
349 Возвращает BlendAssembler
```

<a id="sym-106416"></a>

## UE::Cameras::TCameraRigTransitionAssembler::AddCondition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 357 · function

```
ThisType & UE::Cameras::TCameraRigTransitionAssembler::AddCondition()
```

Границы Ctags · строки 357–362

```
359 Объявляет — ConditionType* NewCondition = NewObject<ConditionType>(Transition->GetOuter());
360 Вызывает Transition->Conditions.Add(NewCondition)
361 Возвращает *this
```

<a id="sym-106417"></a>

## UE::Cameras::TCameraRigTransitionAssembler::AddCondition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 369 · function

```
ThisType & UE::Cameras::TCameraRigTransitionAssembler::AddCondition(TFunction<void (ConditionType *)> SetupCallback)
```

Границы Ctags · строки 369–375

```
371 Объявляет — ConditionType* NewCondition = NewObject<ConditionType>(Transition->GetOuter());
372 Вызывает SetupCallback(NewCondition)
373 Вызывает Transition->Conditions.Add(NewCondition)
374 Возвращает *this
```

<a id="sym-106418"></a>

## UE::Cameras::TCameraRigTransitionAssembler::GetNamedObjectRegistry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 378 · function

```
TSharedPtr<FNamedObjectRegistry> UE::Cameras::TCameraRigTransitionAssembler::GetNamedObjectRegistry()
```

AST · строки 378–388

```
380 Если (TPointerIsConvertibleFromTo<ParentType, IHasNamedObjectRegistry>::Value)
382   Возвращает TScopedConstruction<ParentType>::Parent.GetNamedObjectRegistry()
384 Иначе
386   Возвращает nullptr
```

<a id="sym-106419"></a>

## UE::Cameras::TCameraRigAssetAssemblerBase::Get

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 423 · function

```
UCameraRigAsset * UE::Cameras::TCameraRigAssetAssemblerBase::Get()
```

AST · строки 423–423

```
423 Возвращает CameraRig
```

<a id="sym-106420"></a>

## UE::Cameras::TCameraRigAssetAssemblerBase::Pin

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 426 · function

```
ThisType & UE::Cameras::TCameraRigAssetAssemblerBase::Pin(UCameraRigAsset * & OutPtr)
```

Границы Ctags · строки 426–430

```
428 Записывает в OutPtr значение CameraRig
429 Возвращает *static_cast<ThisType*>(this)
```

<a id="sym-106421"></a>

## UE::Cameras::TCameraRigAssetAssemblerBase::Named

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 433 · function

```
ThisType & UE::Cameras::TCameraRigAssetAssemblerBase::Named(const TCHAR * InName)
```

Границы Ctags · строки 433–440

```
435 Если (ensure(NamedObjectRegistry))
437   Вызывает NamedObjectRegistry->Register(CameraRig, InName)
439 Возвращает *static_cast<ThisType*>(this)
```

<a id="sym-106422"></a>

## UE::Cameras::TCameraRigAssetAssemblerBase::MakeRootNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 448 · function

```
TCameraNodeAssembler<ThisType,NodeType> UE::Cameras::TCameraRigAssetAssemblerBase::MakeRootNode()
```

AST · строки 448–454

```
450 Объявляет — ThisType* ActualThis = static_cast<ThisType*>(this);
451 Объявляет — TCameraNodeAssembler<ThisType, NodeType> NodeAssembler(*ActualThis, CameraRig);
452 Записывает в CameraRig->RootNode значение NodeAssembler.Get()
453 Возвращает NodeAssembler
```

<a id="sym-106423"></a>

## UE::Cameras::TCameraRigAssetAssemblerBase::MakeArrayRootNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 459 · function

```
TCameraNodeAssembler<ThisType,UArrayCameraNode> UE::Cameras::TCameraRigAssetAssemblerBase::MakeArrayRootNode()
```

AST · строки 459–462

```
461 Возвращает MakeRootNode<UArrayCameraNode>()
```

<a id="sym-106424"></a>

## UE::Cameras::TCameraRigAssetAssemblerBase::AddEnterTransition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 468 · function

```
TCameraRigTransitionAssembler<ThisType> UE::Cameras::TCameraRigAssetAssemblerBase::AddEnterTransition()
```

AST · строки 468–473

```
470 Объявляет — TCameraRigTransitionAssembler<ThisType> TransitionAssembler(*this, CameraRig);
471 Вызывает CameraRig->EnterTransitions.Add(TransitionAssembler.Get())
472 Возвращает TransitionAssembler
```

<a id="sym-106425"></a>

## UE::Cameras::TCameraRigAssetAssemblerBase::AddExitTransition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 479 · function

```
TCameraRigTransitionAssembler<ThisType> UE::Cameras::TCameraRigAssetAssemblerBase::AddExitTransition()
```

AST · строки 479–484

```
481 Объявляет — TCameraRigTransitionAssembler<ThisType> TransitionAssembler(*this, CameraRig);
482 Вызывает CameraRig->ExitTransitions.Add(TransitionAssembler.Get())
483 Возвращает TransitionAssembler
```

<a id="sym-106426"></a>

## UE::Cameras::TCameraRigAssetAssemblerBase::AddBlendableParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 493 · function

```
ThisType & UE::Cameras::TCameraRigAssetAssemblerBase::AddBlendableParameter(const FString & ParameterName,ECameraVariableType ParameterType,UCameraNode * Target,FName TargetPropertyName)
```

Границы Ctags · строки 493–508

```
495 Объявляет — UCameraObjectInterfaceBlendableParameter* BlendableParameter = NewObject<UCameraObjectInterfaceBlendableParameter>(CameraRig);
496 Записывает в BlendableParameter->InterfaceParameterName значение ParameterName
497 Записывает в BlendableParameter->VariableType значение ParameterType
499 Вызывает NamedObjectRegistry->Register(BlendableParameter, ParameterName)
500 Вызывает CameraRig->Interface.BlendableParameters.Add(BlendableParameter)
502 Объявляет — UCameraObjectInterfaceParameterGetter* Getter = NewObject<UCameraObjectInterfaceParameterGetter>(CameraRig);
503 Записывает в Getter->ParameterGuid значение BlendableParameter->GetGuid()
504 Вызывает ensure(Getter->ParameterGuid.IsValid())
505 Вызывает CameraRig->Connections.Add(Getter, NAME_None, Target, TargetPropertyName)
507 Возвращает *static_cast<ThisType*>(this)
```

<a id="sym-106427"></a>

## UE::Cameras::TCameraRigAssetAssemblerBase::AddBlendableParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 515 · function

```
ThisType & UE::Cameras::TCameraRigAssetAssemblerBase::AddBlendableParameter(const FString & ParameterName,ECameraVariableType ParameterType,const FString & TargetName,FName TargetPropertyName)
```

Границы Ctags · строки 515–520

```
517 Объявляет — UCameraNode* Target = NamedObjectRegistry->Get<UCameraNode>(TargetName);
518 Вызывает ensure(Target)
519 Возвращает AddBlendableParameter(ParameterName, ParameterType, Target, TargetPropertyName)
```

<a id="sym-106428"></a>

## UE::Cameras::TCameraRigAssetAssemblerBase::AddDataParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 529 · function

```
ThisType & UE::Cameras::TCameraRigAssetAssemblerBase::AddDataParameter(const FString & ParameterName,TSubclassOf<UObject> ObjectClass,UCameraNode * Target,FName TargetPropertyName)
```

Границы Ctags · строки 529–546

```
531 Объявляет — UCameraObjectInterfaceDataParameter* DataParameter = NewObject<UCameraObjectInterfaceDataParameter>(CameraRig);
532 Записывает в DataParameter->DataType значение ECameraContextDataType::Object
533 Записывает в DataParameter->DataContainerType значение ECameraContextDataContainerType::None
534 Записывает в DataParameter->DataTypeObject значение ObjectClass.Get()
535 Записывает в DataParameter->InterfaceParameterName значение ParameterName
537 Вызывает NamedObjectRegistry->Register(DataParameter, ParameterName)
538 Вызывает CameraRig->Interface.DataParameters.Add(DataParameter)
540 Объявляет — UCameraObjectInterfaceParameterGetter* Getter = NewObject<UCameraObjectInterfaceParameterGetter>(CameraRig);
541 Записывает в Getter->ParameterGuid значение DataParameter->GetGuid()
542 Вызывает ensure(Getter->ParameterGuid.IsValid())
543 Вызывает CameraRig->Connections.Add(Getter, NAME_None, Target, TargetPropertyName)
545 Возвращает *static_cast<ThisType*>(this)
```

<a id="sym-106429"></a>

## UE::Cameras::TCameraRigAssetAssemblerBase::AddDataParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 555 · function

```
ThisType & UE::Cameras::TCameraRigAssetAssemblerBase::AddDataParameter(const FString & ParameterName,const UScriptStruct * InScriptStruct,UCameraNode * Target,FName TargetPropertyName)
```

Границы Ctags · строки 555–572

```
557 Объявляет — UCameraObjectInterfaceDataParameter* DataParameter = NewObject<UCameraObjectInterfaceDataParameter>(CameraRig);
558 Записывает в DataParameter->DataType значение ECameraContextDataType::Struct
559 Записывает в DataParameter->DataContainerType значение ECameraContextDataContainerType::None
560 Записывает в DataParameter->DataTypeObject значение InScriptStruct
561 Записывает в DataParameter->InterfaceParameterName значение ParameterName
563 Вызывает NamedObjectRegistry->Register(DataParameter, ParameterName)
564 Вызывает CameraRig->Interface.DataParameters.Add(DataParameter)
566 Объявляет — UCameraObjectInterfaceParameterGetter* Getter = NewObject<UCameraObjectInterfaceParameterGetter>(CameraRig);
567 Записывает в Getter->ParameterGuid значение DataParameter->GetGuid()
568 Вызывает ensure(Getter->ParameterGuid.IsValid())
569 Вызывает CameraRig->Connections.Add(Getter, NAME_None, Target, TargetPropertyName)
571 Возвращает *static_cast<ThisType*>(this)
```

<a id="sym-106430"></a>

## UE::Cameras::TCameraRigAssetAssemblerBase::AddDataParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 579 · function

```
ThisType & UE::Cameras::TCameraRigAssetAssemblerBase::AddDataParameter(const FString & ParameterName,TSubclassOf<UObject> ObjectClass,const FString & TargetName,FName TargetPropertyName)
```

Границы Ctags · строки 579–584

```
581 Объявляет — UCameraNode* Target = NamedObjectRegistry->Get<UCameraNode>(TargetName);
582 Вызывает ensure(Target)
583 Возвращает AddDataParameter(ParameterName, ObjectClass, Target, TargetPropertyName)
```

<a id="sym-106431"></a>

## UE::Cameras::TCameraRigAssetAssemblerBase::AddDataParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 591 · function

```
ThisType & UE::Cameras::TCameraRigAssetAssemblerBase::AddDataParameter(const FString & ParameterName,const UScriptStruct * InScriptStruct,const FString & TargetName,FName TargetPropertyName)
```

Границы Ctags · строки 591–596

```
593 Объявляет — UCameraNode* Target = NamedObjectRegistry->Get<UCameraNode>(TargetName);
594 Вызывает ensure(Target)
595 Возвращает AddDataParameter(ParameterName, InScriptStruct, Target, TargetPropertyName)
```

<a id="sym-106432"></a>

## UE::Cameras::TCameraRigAssetAssemblerBase::Setup

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 599 · function

```
ThisType & UE::Cameras::TCameraRigAssetAssemblerBase::Setup(TFunction<void (UCameraRigAsset *)> SetupCallback)
```

Границы Ctags · строки 599–603

```
601 Вызывает SetupCallback(CameraRig)
602 Возвращает *static_cast<ThisType*>(this)
602 Операция — ;
```

<a id="sym-106433"></a>

## UE::Cameras::TCameraRigAssetAssemblerBase::Setup

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 606 · function

```
ThisType & UE::Cameras::TCameraRigAssetAssemblerBase::Setup(TFunction<void (UCameraRigAsset *,FNamedObjectRegistry *)> SetupCallback)
```

Границы Ctags · строки 606–610

```
608 Вызывает SetupCallback(CameraRig, NamedObjectRegistry.Get())
609 Возвращает *static_cast<ThisType*>(this)
609 Операция — ;
```

<a id="sym-106434"></a>

## UE::Cameras::TCameraRigAssetAssemblerBase::BuildCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 615 · function

```
ThisType & UE::Cameras::TCameraRigAssetAssemblerBase::BuildCameraRig()
```

Границы Ctags · строки 615–619

```
617 Вызывает CameraRig->BuildCameraRig()
618 Возвращает *static_cast<ThisType*>(this)
```

<a id="sym-106435"></a>

## UE::Cameras::TCameraRigAssetAssemblerBase::SetDefaultParameterValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 626 · function

```
ThisType & UE::Cameras::TCameraRigAssetAssemblerBase::SetDefaultParameterValue(const FName ParameterName,TCallTraits<ValueType>::ParamType ParameterValue)
```

Границы Ctags · строки 626–686

```
628 Объявляет — const FCameraObjectInterfaceParameterDefinition* ParameterDefinition = CameraRig->GetParameterDefinitions().FindByPredicate( [ParameterName](const FCameraObjectInterfaceParameterDefinition& Item) { return Item.ParameterName == ParameterName; });
633 Если (!ensureMsgf(ParameterDefinition, TEXT("You must build the camera rig before setting default parameter values")))
635   Возвращает *static_cast<ThisType*>(this)
638 Объявляет — FInstancedPropertyBag& DefaultParameters = CameraRig->GetDefaultParameters();
639 Объявляет — const UPropertyBag* PropertyBag = DefaultParameters.GetPropertyBagStruct();
640 Если (!ensureMsgf(PropertyBag, TEXT("You must build the camera rig before setting default parameter values")))
642   Возвращает *static_cast<ThisType*>(this)
645 Объявляет — const FPropertyBagPropertyDesc* PropertyDesc = PropertyBag->FindPropertyDescByName(ParameterName);
646 Если (!ensureMsgf(PropertyDesc, TEXT("No such camera rig parameter")))
648   Возвращает *static_cast<ThisType*>(this)
651 Объявляет — uint8* RawParameters = DefaultParameters.GetMutableValue().GetMemory();
652 Объявляет — void* TargetAddress = RawParameters + PropertyDesc->CachedProperty->GetOffset_ForInternal();
653 Объявляет — const void* SourceAddress = &ParameterValue;
655 Если (IsSupportedBlendableParameterType<ValueType>())
657   Если (ParameterDefinition->ParameterType == ECameraObjectInterfaceParameterType::Blendable)
659     Если (ParameterDefinition->VariableType == ECameraVariableType::BlendableStruct)
661       Вызывает PropertyDesc->CachedProperty->CopyCompleteValue(TargetAddress, SourceAddress)
663     Иначе
665       Вызывает SetDefaultBlendableParameterValue(*ParameterDefinition, TargetAddress, ParameterValue)
668   Иначе
668     Если (ParameterDefinition->ParameterType == ECameraObjectInterfaceParameterType::Data)
670       Вызывает PropertyDesc->CachedProperty->CopyCompleteValue(TargetAddress, SourceAddress)
677 Иначе
679   Если (ensure(ParameterDefinition->ParameterType == ECameraObjectInterfaceParameterType::Data))
681     Вызывает PropertyDesc->CachedProperty->CopyCompleteValue(TargetAddress, SourceAddress)
685 Возвращает *static_cast<ThisType*>(this)
```

<a id="sym-106436"></a>

## UE::Cameras::TCameraRigAssetAssemblerBase::SetDefaultParameterValue::__anoneeaae2400102

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 630 · function

```
UE::Cameras::TCameraRigAssetAssemblerBase::SetDefaultParameterValue::__anoneeaae2400102(const FCameraObjectInterfaceParameterDefinition& Item)
```

Лямбда AST · строки 630–632

```
629 Захват лямбды — [ParameterName]
631 Возвращает Item.ParameterName == ParameterName
```

<a id="sym-106437"></a>

## UE::Cameras::TCameraRigAssetAssemblerBase::GetNamedObjectRegistry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 689 · function

```
TSharedPtr<FNamedObjectRegistry> UE::Cameras::TCameraRigAssetAssemblerBase::GetNamedObjectRegistry()
```

AST · строки 689–692

```
691 Возвращает NamedObjectRegistry
```

<a id="sym-106438"></a>

## UE::Cameras::TCameraRigAssetAssemblerBase::TCameraRigAssetAssemblerBase

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 696 · function

```
UE::Cameras::TCameraRigAssetAssemblerBase::TCameraRigAssetAssemblerBase(TSharedPtr<FNamedObjectRegistry> InNamedObjectRegistry,FName Name=NAME_None,UObject * Outer=nullptr)
```

Передаёт управление Initialize с аргументами InNamedObjectRegistry, Name, Outer. Сам вызов записан как отдельная инструкция.

AST · строки 696–699

```
698 Вызывает Initialize(InNamedObjectRegistry, Name, Outer)
```

<a id="sym-106439"></a>

## UE::Cameras::TCameraRigAssetAssemblerBase::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 703 · function

```
void UE::Cameras::TCameraRigAssetAssemblerBase::Initialize(TSharedPtr<FNamedObjectRegistry> InNamedObjectRegistry,FName Name,UObject * Outer)
```

AST · строки 703–720

```
705 Если (Outer == nullptr)
707   Записывает в Outer значение GetTransientPackage()
710 Записывает в CameraRig значение NewObject<UCameraRigAsset>(Outer, Name)
711 Вызывает TCameraObjectInitializer<UCameraRigAsset>::SetObject(CameraRig)
713 Записывает в NamedObjectRegistry значение InNamedObjectRegistry
714 Если (!NamedObjectRegistry)
716   Записывает в NamedObjectRegistry значение MakeShared<FNamedObjectRegistry>()
719 Вызывает NamedObjectRegistry->Register(CameraRig, Name.ToString())
```

<a id="sym-106440"></a>

## UE::Cameras::TCameraRigAssetAssemblerBase::SetDefaultBlendableParameterValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 723 · prototype

```
void UE::Cameras::TCameraRigAssetAssemblerBase::SetDefaultBlendableParameterValue(const FCameraObjectInterfaceParameterDefinition & ParameterDefinition,void * TargetAddress,ValueType ParameterValue)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 665](symbols-0107.md#sym-106435)

<a id="sym-106441"></a>

## UE::Cameras::TCameraRigAssetAssemblerBase::IsSupportedBlendableParameterType

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 742 · function

```
bool UE::Cameras::TCameraRigAssetAssemblerBase::IsSupportedBlendableParameterType()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 742–742

```
742 Возвращает false
```

<a id="sym-106442"></a>

## UE::Cameras::TCameraRigAssetAssemblerBase::UE_CAMERA_VARIABLE_FOR_ALL_TYPES

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 750 · prototype

```
UE::Cameras::TCameraRigAssetAssemblerBase::UE_CAMERA_VARIABLE_FOR_ALL_TYPES()
```

[Одноимённые определения макроса](macros.md#macro-1903)

<a id="sym-106443"></a>

## UE::Cameras::FCameraRigAssetAssembler::FCameraRigAssetAssembler

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 766 · prototype

```
UE_API UE::Cameras::FCameraRigAssetAssembler::FCameraRigAssetAssembler(FName Name=NAME_None,UObject * Outer=nullptr)
```

[Разбор связанной реализации](symbols-0104.md#sym-103917)

<a id="sym-106444"></a>

## UE::Cameras::FCameraRigAssetAssembler::FCameraRigAssetAssembler

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 767 · prototype

```
UE_API UE::Cameras::FCameraRigAssetAssembler::FCameraRigAssetAssembler(TSharedPtr<FNamedObjectRegistry> InNamedObjectRegistry,FName Name=NAME_None,UObject * Outer=nullptr)
```

[Разбор связанной реализации](symbols-0104.md#sym-103918)

<a id="sym-106445"></a>

## UE::Cameras::TScopedCameraRigAssetAssembler::TScopedCameraRigAssetAssembler

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 781 · function

```
UE::Cameras::TScopedCameraRigAssetAssembler::TScopedCameraRigAssetAssembler(ParentType & InParent,FName Name=NAME_None,UObject * Outer=nullptr)
```

AST · строки 781–785

```
782 Инициализирует — : TScopedConstruction<ParentType>(InParent) , TCameraRigAssetAssemblerBase<TScopedCameraRigAssetAssembler<ParentType>>(Name, Outer)
784 Пустое тело функции.
```

<a id="sym-106446"></a>

## UE::Cameras::TScopedCameraRigAssetAssembler::TScopedCameraRigAssetAssembler

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 787 · function

```
UE::Cameras::TScopedCameraRigAssetAssembler::TScopedCameraRigAssetAssembler(ParentType & InParent,TSharedPtr<FNamedObjectRegistry> InNamedObjectRegistry,FName Name=NAME_None,UObject * Outer=nullptr)
```

AST · строки 787–791

```
788 Инициализирует — : TScopedConstruction<ParentType>(InParent) , TCameraRigAssetAssemblerBase<TScopedCameraRigAssetAssembler<ParentType>>(InNamedObjectRegistry, Name, Outer)
790 Пустое тело функции.
```

<a id="sym-106447"></a>

## UE::Cameras::TCameraDirectorAssembler::TCameraDirectorAssembler

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 812 · function

```
UE::Cameras::TCameraDirectorAssembler::TCameraDirectorAssembler(ParentType & InParent,UObject * Outer=nullptr)
```

AST · строки 812–821

```
813 Инициализирует — : TScopedConstruction<ParentType>(InParent)
815 Если (Outer == nullptr)
817   Записывает в Outer значение GetTransientPackage()
819 Записывает в CameraDirector значение NewObject<DirectorType>(Outer)
820 Вызывает TCameraObjectInitializer<DirectorType>::SetObject(CameraDirector)
```

<a id="sym-106448"></a>

## UE::Cameras::TCameraDirectorAssembler::Get

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 824 · function

```
UCameraDirector * UE::Cameras::TCameraDirectorAssembler::Get() const
```

AST · строки 824–824

```
824 Возвращает CameraDirector
```

<a id="sym-106449"></a>

## UE::Cameras::TCameraDirectorAssembler::Pin

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 827 · function

```
ThisType & UE::Cameras::TCameraDirectorAssembler::Pin(DirectorType * & OutPtr)
```

Границы Ctags · строки 827–827

```
827 Записывает в OutPtr значение CameraDirector
827 Возвращает *this
```

<a id="sym-106450"></a>

## UE::Cameras::TCameraDirectorAssembler::Named

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 831 · function

```
ThisType & UE::Cameras::TCameraDirectorAssembler::Named(const TCHAR * InName)
```

Границы Ctags · строки 831–839

```
833 Объявляет — TSharedPtr<FNamedObjectRegistry> NamedObjectRegistry = GetNamedObjectRegistry();
834 Если (ensure(NamedObjectRegistry))
836   Вызывает NamedObjectRegistry->Register(CameraDirector, InName)
838 Возвращает *this
```

<a id="sym-106451"></a>

## UE::Cameras::TCameraDirectorAssembler::SetParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 843 · function

```
ThisType & UE::Cameras::TCameraDirectorAssembler::SetParameter(ParameterType DirectorType::* ParameterField,typename TCallTraits<typename ParameterType::ValueType>::ParamType Value)
```

Границы Ctags с фрагментами · строки 843–850

```
847 Объявляет — ParameterType& ParameterRef = (CameraDirector->*ParameterField);
848 Записывает в ParameterRef.Value значение Value
849 Возвращает *this
```

<a id="sym-106452"></a>

## UE::Cameras::TCameraDirectorAssembler::Setup

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 853 · function

```
ThisType & UE::Cameras::TCameraDirectorAssembler::Setup(TFunction<void (DirectorType *)> SetupCallback)
```

Границы Ctags · строки 853–857

```
855 Вызывает SetupCallback(CameraDirector)
856 Возвращает *this
```

<a id="sym-106453"></a>

## UE::Cameras::TCameraDirectorAssembler::Setup

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 860 · function

```
ThisType & UE::Cameras::TCameraDirectorAssembler::Setup(TFunction<void (DirectorType *,FNamedObjectRegistry *)> SetupCallback)
```

Границы Ctags · строки 860–865

```
862 Объявляет — TSharedPtr<FNamedObjectRegistry> NamedObjectRegistry = GetNamedObjectRegistry();
863 Вызывает SetupCallback(CameraDirector, NamedObjectRegistry.Get())
864 Возвращает *this
```

<a id="sym-106454"></a>

## UE::Cameras::TCameraDirectorAssembler::GetNamedObjectRegistry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 868 · function

```
TSharedPtr<FNamedObjectRegistry> UE::Cameras::TCameraDirectorAssembler::GetNamedObjectRegistry()
```

AST · строки 868–878

```
870 Если (TPointerIsConvertibleFromTo<ParentType, IHasNamedObjectRegistry>::Value)
872   Возвращает TScopedConstruction<ParentType>::Parent.GetNamedObjectRegistry()
874 Иначе
876   Возвращает nullptr
```

<a id="sym-106455"></a>

## UE::Cameras::FCameraAssetAssembler::FCameraAssetAssembler

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 897 · prototype

```
UE_API UE::Cameras::FCameraAssetAssembler::FCameraAssetAssembler(UObject * Owner=nullptr)
```

[Разбор связанной реализации](symbols-0104.md#sym-103919)

Комментарий исходника

```
Create a new instance of this assembler class.
```

<a id="sym-106456"></a>

## UE::Cameras::FCameraAssetAssembler::Get

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 900 · function

```
UCameraAsset * UE::Cameras::FCameraAssetAssembler::Get() const
```

AST · строки 900–900

```
900 Возвращает CameraAsset
```

<a id="sym-106457"></a>

## UE::Cameras::FCameraAssetAssembler::MakeDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 904 · function

```
TCameraDirectorAssembler<ThisType,DirectorType> UE::Cameras::FCameraAssetAssembler::MakeDirector()
```

AST · строки 904–909

```
906 Объявляет — TCameraDirectorAssembler<ThisType, DirectorType> DirectorAssembler(*this, CameraAsset);
907 Вызывает CameraAsset->SetCameraDirector(DirectorAssembler.Get())
908 Возвращает DirectorAssembler
```

<a id="sym-106458"></a>

## UE::Cameras::FCameraAssetAssembler::AddInterfaceParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 915 · function

```
ThisType & UE::Cameras::FCameraAssetAssembler::AddInterfaceParameter(UCameraRigAsset * SourceCameraRig,const FName SourceParameterName,const FString & InterfaceParameterName)
```

Границы Ctags · строки 915–929

```
917 Если (ensure(SourceCameraRig))
919   Объявляет — UCameraAssetInterfaceParameter* InterfaceParameter = NewObject<UCameraAssetInterfaceParameter>(CameraAsset);
920   Записывает в InterfaceParameter->SourceCameraRig значение SourceCameraRig
921   Записывает в InterfaceParameter->SourceParameterName значение SourceParameterName
922   Записывает в InterfaceParameter->InterfaceParameterName значение ( InterfaceParameterName.IsEmpty() ? SourceParameterName.ToString() : InterfaceParameterName)
926   Вызывает CameraAsset->Interface.Parameters.Add(InterfaceParameter)
928 Возвращает *static_cast<ThisType*>(this)
```

<a id="sym-106459"></a>

## UE::Cameras::FCameraAssetAssembler::AddInterfaceParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 931 · function

```
ThisType & UE::Cameras::FCameraAssetAssembler::AddInterfaceParameter(UCameraRigAsset * SourceCameraRig,const FName SourceParameterName)
```

Границы Ctags · строки 931–934

```
933 Возвращает AddInterfaceParameter(SourceCameraRig, SourceParameterName, SourceParameterName.ToString())
```

<a id="sym-106460"></a>

## UE::Cameras::FCameraAssetAssembler::AddInterfaceParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 936 · function

```
ThisType & UE::Cameras::FCameraAssetAssembler::AddInterfaceParameter(const FString & SourceCameraRigName,const FName & SourceParameterName,const FString & InterfaceParameterName)
```

Границы Ctags · строки 936–942

```
938 Возвращает AddInterfaceParameter( NamedObjectRegistry->Get<UCameraRigAsset>(SourceCameraRigName), SourceParameterName, InterfaceParameterName)
```

<a id="sym-106461"></a>

## UE::Cameras::FCameraAssetAssembler::AddInterfaceParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 944 · function

```
ThisType & UE::Cameras::FCameraAssetAssembler::AddInterfaceParameter(const FString & SourceCameraRigName,const FName SourceParameterName)
```

Границы Ctags · строки 944–947

```
946 Возвращает AddInterfaceParameter(SourceCameraRigName, SourceParameterName, SourceParameterName.ToString())
```

<a id="sym-106462"></a>

## UE::Cameras::FCameraAssetAssembler::GetNamedObjectRegistry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 950 · function

```
TSharedPtr<FNamedObjectRegistry> UE::Cameras::FCameraAssetAssembler::GetNamedObjectRegistry()
```

AST · строки 950–953

```
952 Возвращает NamedObjectRegistry
```

<a id="sym-106463"></a>

## UE::Cameras::FCameraEvaluationContextAssembler::FCameraEvaluationContextAssembler

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 974 · prototype

```
UE_API UE::Cameras::FCameraEvaluationContextAssembler::FCameraEvaluationContextAssembler(UObject * Owner=nullptr)
```

[Разбор связанной реализации](symbols-0104.md#sym-103920)

Комментарий исходника

```
Creates a new instance of this assembler class.
```

<a id="sym-106464"></a>

## UE::Cameras::FCameraEvaluationContextAssembler::Get

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 977 · function

```
TSharedRef<FCameraEvaluationContext> UE::Cameras::FCameraEvaluationContextAssembler::Get() const
```

Возвращает результат EvaluationContext.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 977–977

```
977 Возвращает EvaluationContext.ToSharedRef()
```

<a id="sym-106465"></a>

## UE::Cameras::FCameraEvaluationContextAssembler::PinCameraAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 980 · function

```
ThisType & UE::Cameras::FCameraEvaluationContextAssembler::PinCameraAsset(UCameraAsset * & OutPtr)
```

Границы Ctags · строки 980–980

```
980 Записывает в OutPtr значение CameraAsset
980 Возвращает *this
```

<a id="sym-106466"></a>

## UE::Cameras::FCameraEvaluationContextAssembler::BuildCameraAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 983 · function

```
ThisType & UE::Cameras::FCameraEvaluationContextAssembler::BuildCameraAsset()
```

Границы Ctags · строки 983–983

```
983 Вызывает CameraAsset->BuildCamera()
983 Возвращает *this
```

<a id="sym-106467"></a>

## UE::Cameras::FCameraEvaluationContextAssembler::MakeDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 987 · function

```
TCameraDirectorAssembler<ThisType,DirectorType> UE::Cameras::FCameraEvaluationContextAssembler::MakeDirector()
```

AST · строки 987–992

```
989 Объявляет — TCameraDirectorAssembler<ThisType, DirectorType> DirectorAssembler(*this, EvaluationContext->GetOwner());
990 Вызывает CameraAsset->SetCameraDirector(DirectorAssembler.Get())
991 Возвращает DirectorAssembler
```

<a id="sym-106468"></a>

## UE::Cameras::FCameraEvaluationContextAssembler::MakeSingleDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 995 · function

```
TCameraDirectorAssembler<ThisType,USingleCameraDirector> UE::Cameras::FCameraEvaluationContextAssembler::MakeSingleDirector()
```

AST · строки 995–998

```
997 Возвращает MakeDirector<USingleCameraDirector>()
```

<a id="sym-106469"></a>

## UE::Cameras::FCameraEvaluationContextAssembler::MakeSingleDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 1001 · function

```
TCameraDirectorAssembler<ThisType,USingleCameraDirector> UE::Cameras::FCameraEvaluationContextAssembler::MakeSingleDirector(UCameraRigAsset * InCameraRig)
```

AST · строки 1001–1009

```
1003 Объявляет — auto DirectorAssembler = MakeDirector<USingleCameraDirector>();
1004 Вызывает DirectorAssembler.Setup([InCameraRig](USingleCameraDirector* Director) { Director->CameraRig = InCameraRig; })
1008 Возвращает DirectorAssembler
```

<a id="sym-106470"></a>

## UE::Cameras::FCameraEvaluationContextAssembler::MakeSingleDirector::__anoneeaae2400202

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 1005 · function

```
UE::Cameras::FCameraEvaluationContextAssembler::MakeSingleDirector::__anoneeaae2400202(USingleCameraDirector* Director)
```

Лямбда AST · строки 1005–1007

```
1004 Захват лямбды — [InCameraRig]
1006 Записывает в Director->CameraRig значение InCameraRig
```

<a id="sym-106471"></a>

## UE::Cameras::FCameraEvaluationContextAssembler::MakeSingleDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 1012 · function

```
TCameraDirectorAssembler<ThisType,USingleCameraDirector> UE::Cameras::FCameraEvaluationContextAssembler::MakeSingleDirector(const FString & InCameraRigName)
```

AST · строки 1012–1022

```
1014 Объявляет — UCameraRigAsset* CameraRig = NamedObjectRegistry->Get<UCameraRigAsset>(InCameraRigName);
1016 Объявляет — auto DirectorAssembler = MakeDirector<USingleCameraDirector>();
1017 Вызывает DirectorAssembler.Setup([CameraRig](USingleCameraDirector* Director) { Director->CameraRig = CameraRig; })
1021 Возвращает DirectorAssembler
```

<a id="sym-106472"></a>

## UE::Cameras::FCameraEvaluationContextAssembler::MakeSingleDirector::__anoneeaae2400302

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 1018 · function

```
UE::Cameras::FCameraEvaluationContextAssembler::MakeSingleDirector::__anoneeaae2400302(USingleCameraDirector* Director)
```

Лямбда AST · строки 1018–1020

```
1017 Захват лямбды — [CameraRig]
1019 Записывает в Director->CameraRig значение CameraRig
```

<a id="sym-106473"></a>

## UE::Cameras::FCameraEvaluationContextAssembler::CreateCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 1025 · function

```
TScopedCameraRigAssetAssembler<ThisType> UE::Cameras::FCameraEvaluationContextAssembler::CreateCameraRig(FName Name=NAME_None)
```

AST · строки 1025–1029

```
1027 Объявляет — TScopedCameraRigAssetAssembler<ThisType> CameraRigAssembler(*this, GetNamedObjectRegistry(), Name, CameraAsset);
1028 Возвращает CameraRigAssembler
```

<a id="sym-106474"></a>

## UE::Cameras::FCameraEvaluationContextAssembler::Setup

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 1032 · function

```
ThisType & UE::Cameras::FCameraEvaluationContextAssembler::Setup(TFunction<void (TSharedRef<FCameraEvaluationContext>)> SetupCallback)
```

Границы Ctags · строки 1032–1036

```
1034 Вызывает SetupCallback(EvaluationContext.ToSharedRef())
1035 Возвращает *this
```

<a id="sym-106475"></a>

## UE::Cameras::FCameraEvaluationContextAssembler::Setup

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 1039 · function

```
ThisType & UE::Cameras::FCameraEvaluationContextAssembler::Setup(TFunction<void (TSharedRef<FCameraEvaluationContext>,FNamedObjectRegistry *)> SetupCallback)
```

Границы Ctags · строки 1039–1043

```
1041 Вызывает SetupCallback(EvaluationContext.ToSharedRef(), NamedObjectRegistry.Get())
1042 Возвращает *this
```

<a id="sym-106476"></a>

## UE::Cameras::FCameraEvaluationContextAssembler::GetNamedObjectRegistry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 1047 · function

```
TSharedPtr<FNamedObjectRegistry> UE::Cameras::FCameraEvaluationContextAssembler::GetNamedObjectRegistry()
```

AST · строки 1047–1050

```
1049 Возвращает NamedObjectRegistry
```

<a id="sym-106477"></a>

## UE::Cameras::FCameraSystemEvaluatorAssembler::Build

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetAssembleUtils.h, строка 1069 · function

```
TSharedRef<FCameraSystemEvaluator> UE::Cameras::FCameraSystemEvaluatorAssembler::Build(UObject * OwnerObject=nullptr)
```

AST · строки 1069–1074

```
1071 Объявляет — TSharedRef<FCameraSystemEvaluator> NewEvaluator = MakeShared<FCameraSystemEvaluator>();
1072 Вызывает NewEvaluator->Initialize(OwnerObject)
1073 Возвращает NewEvaluator
```

<a id="sym-106478"></a>

## UE::Cameras::FCameraAssetBuilder::FCameraAssetBuilder

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetBuilder.h, строка 26 · prototype

```
UE_API UE::Cameras::FCameraAssetBuilder::FCameraAssetBuilder(FCameraBuildContext & InBuildContext)
```

[Разбор связанной реализации](symbols-0104.md#sym-103923)

Комментарий исходника

```
Creates a new camera builder.
```

<a id="sym-106479"></a>

## UE::Cameras::FCameraAssetBuilder::BuildCamera

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetBuilder.h, строка 29 · prototype

```
UE_API void UE::Cameras::FCameraAssetBuilder::BuildCamera(UCameraAsset * InCameraAsset,bool bBuildReferencedAssets=true)
```

[Разбор связанной реализации](symbols-0104.md#sym-103924)

Комментарий исходника

```
Builds the given camera.
```

<a id="sym-106480"></a>

## UE::Cameras::FCameraAssetBuilder::GetBuiltReferencedAssets

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetBuilder.h, строка 32 · function

```
TConstArrayView<UObject * > UE::Cameras::FCameraAssetBuilder::GetBuiltReferencedAssets() const
```

AST · строки 32–32

```
32 Возвращает BuiltReferencedAssets
```

<a id="sym-106481"></a>

## UE::Cameras::FCameraAssetBuilder::BuildDefaultInterfaceIfNeeded

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetBuilder.h, строка 38 · prototype

```
UE_API bool UE::Cameras::FCameraAssetBuilder::BuildDefaultInterfaceIfNeeded(UCameraAsset * InCameraAsset)
```

[Разбор связанной реализации](symbols-0104.md#sym-103929)

<a id="sym-106482"></a>

## UE::Cameras::FCameraAssetBuilder::BuildCameraImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetBuilder.h, строка 42 · prototype

```
void UE::Cameras::FCameraAssetBuilder::BuildCameraImpl(bool bBuildReferencedAssets)
```

[Разбор связанной реализации](symbols-0104.md#sym-103925)

<a id="sym-106483"></a>

## UE::Cameras::FCameraAssetBuilder::BuildParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetBuilder.h, строка 44 · prototype

```
void UE::Cameras::FCameraAssetBuilder::BuildParameters()
```

[Разбор связанной реализации](symbols-0104.md#sym-103926)

<a id="sym-106484"></a>

## UE::Cameras::FCameraAssetBuilder::CopyDefaultParameterValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetBuilder.h, строка 45 · prototype

```
void UE::Cameras::FCameraAssetBuilder::CopyDefaultParameterValue(const UCameraRigAsset * InCameraRig,const FGuid & PropertyID,FInstancedPropertyBag & DefaultParameters)
```

[Разбор связанной реализации](symbols-0104.md#sym-103927)

<a id="sym-106485"></a>

## UE::Cameras::FCameraAssetBuilder::UpdateBuildStatus

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraAssetBuilder.h, строка 47 · prototype

```
void UE::Cameras::FCameraAssetBuilder::UpdateBuildStatus()
```

[Разбор связанной реализации](symbols-0104.md#sym-103928)

<a id="sym-106486"></a>

## UE::Cameras::FCameraBuildContext::FCameraBuildContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraBuildContext.h, строка 27 · function

```
UE::Cameras::FCameraBuildContext::FCameraBuildContext(FCameraBuildLog & InBuildLog,ECameraBuildReason InBuildReason=ECameraBuildReason::Undefined)
```

AST · строки 27–30

```
28 Инициализирует — : BuildLog(InBuildLog) , BuildReason(InBuildReason)
30 Пустое тело функции.
```

<a id="sym-106487"></a>

## UE::Cameras::FCameraBuildContext::GetBuildReason

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraBuildContext.h, строка 36 · function

```
ECameraBuildReason UE::Cameras::FCameraBuildContext::GetBuildReason() const
```

AST · строки 36–36

```
36 Возвращает BuildReason
```

<a id="sym-106488"></a>

## UE::Cameras::FCameraBuildContext::IsCooking

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraBuildContext.h, строка 41 · function

```
bool UE::Cameras::FCameraBuildContext::IsCooking() const
```

Результат определяет оператор == для левого операнда BuildReason и правого операнда ECameraBuildReason::Cooking.

AST · строки 41–41

```
41 Возвращает BuildReason == ECameraBuildReason::Cooking
```

<a id="sym-106489"></a>

## UE::Cameras::FCameraBuildLogMessage::ToString

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraBuildLog.h, строка 27 · prototype

```
UE_API FString UE::Cameras::FCameraBuildLogMessage::ToString() const
```

[Разбор связанной реализации](symbols-0104.md#sym-103930)

Комментарий исходника

```
Generates a plain string representation of this message.
```

<a id="sym-106490"></a>

## UE::Cameras::FCameraBuildLogMessage::SendToLogging

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraBuildLog.h, строка 29 · prototype

```
UE_API void UE::Cameras::FCameraBuildLogMessage::SendToLogging(const FString & InLoggingPrefix) const
```

[Разбор связанной реализации](symbols-0104.md#sym-103931)

Комментарий исходника

```
Sends a string version of this message to the LogCameraSystem console log.
```

<a id="sym-106491"></a>

## UE::Cameras::FCameraBuildLog::SetLoggingPrefix

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraBuildLog.h, строка 44 · prototype

```
UE_API void UE::Cameras::FCameraBuildLog::SetLoggingPrefix(const FString & InPrefix)
```

[Разбор связанной реализации](symbols-0104.md#sym-103932)

Комментарий исходника

```
Sets a string that will be prefixed to all messages sent to the console.
Only useful when IsForwardingMessagesToLogging is true.
This is generally set to the name of the camera asset being built.
```

<a id="sym-106492"></a>

## UE::Cameras::FCameraBuildLog::IsForwardingMessagesToLogging

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraBuildLog.h, строка 47 · function

```
bool UE::Cameras::FCameraBuildLog::IsForwardingMessagesToLogging() const
```

AST · строки 47–47

```
47 Возвращает bForwardToLogging
```

<a id="sym-106493"></a>

## UE::Cameras::FCameraBuildLog::SetForwardMessagesToLogging

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraBuildLog.h, строка 49 · prototype

```
UE_API void UE::Cameras::FCameraBuildLog::SetForwardMessagesToLogging(bool bInForwardToLogging)
```

[Разбор связанной реализации](symbols-0104.md#sym-103933)

Комментарий исходника

```
Sets whether build messages are sent to the console.
```

<a id="sym-106494"></a>

## UE::Cameras::FCameraBuildLog::AddMessage

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraBuildLog.h, строка 52 · prototype

```
UE_API void UE::Cameras::FCameraBuildLog::AddMessage(EMessageSeverity::Type InSeverity,FText && InText)
```

[Разбор связанной реализации](symbols-0104.md#sym-103934)

Комментарий исходника

```
Adds a new message.
```

<a id="sym-106495"></a>

## UE::Cameras::FCameraBuildLog::AddMessage

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraBuildLog.h, строка 54 · prototype

```
UE_API void UE::Cameras::FCameraBuildLog::AddMessage(EMessageSeverity::Type InSeverity,const UObject * InObject,FText && InText)
```

[Разбор связанной реализации](symbols-0104.md#sym-103935)

Комментарий исходника

```
Adds a new message.
```

<a id="sym-106496"></a>

## UE::Cameras::FCameraBuildLog::GetMessages

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraBuildLog.h, строка 57 · function

```
TArrayView<const FCameraBuildLogMessage> UE::Cameras::FCameraBuildLog::GetMessages() const
```

AST · строки 57–57

```
57 Возвращает Messages
```

<a id="sym-106497"></a>

## UE::Cameras::FCameraBuildLog::ResetMessages

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraBuildLog.h, строка 60 · prototype

```
UE_API void UE::Cameras::FCameraBuildLog::ResetMessages()
```

[Разбор связанной реализации](symbols-0104.md#sym-103936)

Комментарий исходника

```
Clears all messages.
```

<a id="sym-106498"></a>

## UE::Cameras::FCameraBuildLog::HasWarnings

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraBuildLog.h, строка 63 · function

```
bool UE::Cameras::FCameraBuildLog::HasWarnings() const
```

AST · строки 63–63

```
63 Возвращает bHasWarnings
```

<a id="sym-106499"></a>

## UE::Cameras::FCameraBuildLog::HasErrors

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraBuildLog.h, строка 65 · function

```
bool UE::Cameras::FCameraBuildLog::HasErrors() const
```

AST · строки 65–65

```
65 Возвращает bHasErrors
```

<a id="sym-106500"></a>

## IHasCameraBuildStatus::GetBuildStatus

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraBuildStatus.h, строка 39 · prototype

```
ECameraBuildStatus IHasCameraBuildStatus::GetBuildStatus() const
```

Явное объявление · строки 39–39

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-106501"></a>

## IHasCameraBuildStatus::DirtyBuildStatus

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraBuildStatus.h, строка 42 · prototype

```
void IHasCameraBuildStatus::DirtyBuildStatus()
```

Явное объявление · строки 42–42

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-106502"></a>

## UE::Cameras::FCameraNodeHierarchyBuilder::FCameraNodeHierarchyBuilder

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraNodeHierarchyBuilder.h, строка 25 · prototype

```
UE_API UE::Cameras::FCameraNodeHierarchyBuilder::FCameraNodeHierarchyBuilder(FCameraBuildContext & InBuildContext,UBaseCameraObject * InCameraObject)
```

[Разбор связанной реализации](symbols-0104.md#sym-103939)

Комментарий исходника

```
Creates a new camera node hierarchy builder.
```

<a id="sym-106503"></a>

## UE::Cameras::FCameraNodeHierarchyBuilder::GetHierarchy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraNodeHierarchyBuilder.h, строка 28 · function

```
const FCameraNodeHierarchy & UE::Cameras::FCameraNodeHierarchyBuilder::GetHierarchy() const
```

Границы Ctags · строки 28–28

```
28 Возвращает CameraNodeHierarchy
```

<a id="sym-106504"></a>

## UE::Cameras::FCameraNodeHierarchyBuilder::PreBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraNodeHierarchyBuilder.h, строка 31 · prototype

```
UE_API void UE::Cameras::FCameraNodeHierarchyBuilder::PreBuild()
```

[Разбор связанной реализации](symbols-0104.md#sym-103940)

Комментарий исходника

```
Calls PreBuild on all the camera nodes.
```

<a id="sym-106505"></a>

## UE::Cameras::FCameraNodeHierarchyBuilder::Build

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraNodeHierarchyBuilder.h, строка 34 · prototype

```
UE_API void UE::Cameras::FCameraNodeHierarchyBuilder::Build()
```

[Разбор связанной реализации](symbols-0104.md#sym-103941)

Комментарий исходника

```
Calls Build on all the camera nodes and computes the allocation info.
```

<a id="sym-106506"></a>

## UE::Cameras::FCameraNodeHierarchyBuilder::CallBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraNodeHierarchyBuilder.h, строка 38 · prototype

```
UE_API void UE::Cameras::FCameraNodeHierarchyBuilder::CallBuild(FCameraObjectBuildContext & BuildContext,UCameraNode * CameraNode)
```

[Разбор связанной реализации](symbols-0104.md#sym-103942)

<a id="sym-106507"></a>

## UE::Cameras::FCameraNodeHierarchyBuilder::BuildParametersAllocationInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraNodeHierarchyBuilder.h, строка 39 · prototype

```
UE_API void UE::Cameras::FCameraNodeHierarchyBuilder::BuildParametersAllocationInfo(FCameraObjectBuildContext & BuildContext)
```

[Разбор связанной реализации](symbols-0104.md#sym-103943)

<a id="sym-106508"></a>

## UE::Cameras::FCameraObjectBuildContext::FCameraObjectBuildContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraObjectBuildContext.h, строка 16 · function

```
UE::Cameras::FCameraObjectBuildContext::FCameraObjectBuildContext(const FCameraBuildContext & InParentContext)
```

AST · строки 16–18

```
17 Инициализирует — : FCameraBuildContext(InParentContext)
18 Пустое тело функции.
```

<a id="sym-106509"></a>

## UE::Cameras::FCameraObjectInterfaceBuilder::FCameraObjectInterfaceBuilder

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraObjectInterfaceBuilder.h, строка 29 · prototype

```
UE_API UE::Cameras::FCameraObjectInterfaceBuilder::FCameraObjectInterfaceBuilder(FCameraBuildContext & InBuildContext)
```

[Разбор связанной реализации](symbols-0104.md#sym-103954)

<a id="sym-106510"></a>

## UE::Cameras::FCameraObjectInterfaceBuilder::BuildInterface

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraObjectInterfaceBuilder.h, строка 31 · prototype

```
UE_API void UE::Cameras::FCameraObjectInterfaceBuilder::BuildInterface(UBaseCameraObject * InCameraObject,const FCameraNodeHierarchy & InHierarchy,bool bCollectStrayNodes)
```

[Разбор связанной реализации](symbols-0104.md#sym-103955)

<a id="sym-106511"></a>

## UE::Cameras::FCameraObjectInterfaceBuilder::BuildInterface

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraObjectInterfaceBuilder.h, строка 32 · prototype

```
UE_API void UE::Cameras::FCameraObjectInterfaceBuilder::BuildInterface(UBaseCameraObject * InCameraObject,TArrayView<UCameraNode * > InCameraObjectNodes)
```

[Разбор связанной реализации](symbols-0104.md#sym-103957)

<a id="sym-106512"></a>

## UE::Cameras::FCameraObjectInterfaceBuilder::BuildInterfaceImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraObjectInterfaceBuilder.h, строка 36 · prototype

```
UE_API void UE::Cameras::FCameraObjectInterfaceBuilder::BuildInterfaceImpl()
```

[Разбор связанной реализации](symbols-0104.md#sym-103958)

<a id="sym-106513"></a>

## UE::Cameras::FCameraObjectInterfaceBuilder::GatherOldDrivenParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraObjectInterfaceBuilder.h, строка 38 · prototype

```
UE_API void UE::Cameras::FCameraObjectInterfaceBuilder::GatherOldDrivenParameters()
```

[Разбор связанной реализации](symbols-0104.md#sym-103959)

<a id="sym-106514"></a>

## UE::Cameras::FCameraObjectInterfaceBuilder::BuildInterfaceParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraObjectInterfaceBuilder.h, строка 39 · prototype

```
UE_API void UE::Cameras::FCameraObjectInterfaceBuilder::BuildInterfaceParameters()
```

[Разбор связанной реализации](symbols-0104.md#sym-103960)

<a id="sym-106515"></a>

## UE::Cameras::FCameraObjectInterfaceBuilder::BuildInterfaceParameterBindings

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraObjectInterfaceBuilder.h, строка 40 · prototype

```
UE_API void UE::Cameras::FCameraObjectInterfaceBuilder::BuildInterfaceParameterBindings()
```

[Разбор связанной реализации](symbols-0104.md#sym-103961)

<a id="sym-106516"></a>

## UE::Cameras::FCameraObjectInterfaceBuilder::DiscardUnusedParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraObjectInterfaceBuilder.h, строка 41 · prototype

```
UE_API void UE::Cameras::FCameraObjectInterfaceBuilder::DiscardUnusedParameters()
```

[Разбор связанной реализации](symbols-0104.md#sym-103962)

<a id="sym-106517"></a>

## UE::Cameras::FCameraObjectInterfaceBuilder::SetupCameraParameterOrVariableReferenceOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraObjectInterfaceBuilder.h, строка 45 · prototype

```
UE_API bool UE::Cameras::FCameraObjectInterfaceBuilder::SetupCameraParameterOrVariableReferenceOverride(const UCameraObjectInterfaceBlendableParameter * BlendableParameter,UCameraNode * Target,FName TargetPropertyName)
```

Реализация для этой записи пока не установлена.

<a id="sym-106518"></a>

## UE::Cameras::FCameraObjectInterfaceBuilder::SetupCustomBlendableParameterOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraObjectInterfaceBuilder.h, строка 46 · prototype

```
UE_API bool UE::Cameras::FCameraObjectInterfaceBuilder::SetupCustomBlendableParameterOverride(const UCameraObjectInterfaceBlendableParameter * BlendableParameter,UCameraNode * Target,FName TargetPropertyName)
```

Реализация для этой записи пока не установлена.

<a id="sym-106519"></a>

## UE::Cameras::FCameraObjectInterfaceBuilder::SetupDataContextPropertyOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraObjectInterfaceBuilder.h, строка 48 · prototype

```
UE_API bool UE::Cameras::FCameraObjectInterfaceBuilder::SetupDataContextPropertyOverride(const UCameraObjectInterfaceDataParameter * DataParameter,UCameraNode * Target,FName TargetPropertyName)
```

Реализация для этой записи пока не установлена.

<a id="sym-106520"></a>

## UE::Cameras::FCameraObjectInterfaceBuilder::SetupCustomDataParameterOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraObjectInterfaceBuilder.h, строка 49 · prototype

```
UE_API bool UE::Cameras::FCameraObjectInterfaceBuilder::SetupCustomDataParameterOverride(const UCameraObjectInterfaceDataParameter * DataParameter,UCameraNode * Target,FName TargetPropertyName)
```

Реализация для этой записи пока не установлена.

<a id="sym-106521"></a>

## UE::Cameras::FCameraObjectInterfaceParameterBuilder::FCameraObjectInterfaceParameterBuilder

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraObjectInterfaceParameterBuilder.h, строка 27 · prototype

```
UE_API UE::Cameras::FCameraObjectInterfaceParameterBuilder::FCameraObjectInterfaceParameterBuilder()
```

[Разбор связанной реализации](symbols-0104.md#sym-103963)

<a id="sym-106522"></a>

## UE::Cameras::FCameraObjectInterfaceParameterBuilder::BuildParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraObjectInterfaceParameterBuilder.h, строка 29 · prototype

```
UE_API void UE::Cameras::FCameraObjectInterfaceParameterBuilder::BuildParameters(UBaseCameraObject * InCameraObject)
```

[Разбор связанной реализации](symbols-0104.md#sym-103964)

<a id="sym-106523"></a>

## UE::Cameras::FCameraObjectInterfaceParameterBuilder::AppendDefaultParameterProperties

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraObjectInterfaceParameterBuilder.h, строка 33 · prototype

```
UE_API void UE::Cameras::FCameraObjectInterfaceParameterBuilder::AppendDefaultParameterProperties(const UBaseCameraObject * CameraObject,TArray<FPropertyBagPropertyDesc> & OutProperties)
```

[Разбор связанной реализации](symbols-0104.md#sym-103968)

<a id="sym-106524"></a>

## UE::Cameras::FCameraObjectInterfaceParameterBuilder::AppendDefaultParameterProperties

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraObjectInterfaceParameterBuilder.h, строка 34 · prototype

```
UE_API void UE::Cameras::FCameraObjectInterfaceParameterBuilder::AppendDefaultParameterProperties(TConstArrayView<FCameraObjectInterfaceParameterDefinition> ParameterDefinitions,TArray<FPropertyBagPropertyDesc> & OutProperties)
```

[Разбор связанной реализации](symbols-0104.md#sym-103969)

<a id="sym-106525"></a>

## UE::Cameras::FCameraObjectInterfaceParameterBuilder::SetDefaultParameterValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraObjectInterfaceParameterBuilder.h, строка 36 · prototype

```
UE_API bool UE::Cameras::FCameraObjectInterfaceParameterBuilder::SetDefaultParameterValue(UBaseCameraObject * CameraObject,const FCameraObjectInterfaceParameterDefinition & ParameterDefinition,UCameraNode * TargetNode,FName TargetPropertyName,bool bAddParameterIfMissing=true)
```

[Разбор связанной реализации](symbols-0104.md#sym-103970)

<a id="sym-106526"></a>

## UE::Cameras::FCameraObjectInterfaceParameterBuilder::FixUpDefaultParameterProperties

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraObjectInterfaceParameterBuilder.h, строка 38 · prototype

```
void UE::Cameras::FCameraObjectInterfaceParameterBuilder::FixUpDefaultParameterProperties(TConstArrayView<FCameraObjectInterfaceParameterDefinition> ParameterDefinitions,FInstancedPropertyBag & InOutPropertyBag)
```

[Разбор связанной реализации](symbols-0104.md#sym-103973)

<a id="sym-106527"></a>

## UE::Cameras::FCameraObjectInterfaceParameterBuilder::BuildParametersImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraObjectInterfaceParameterBuilder.h, строка 42 · prototype

```
void UE::Cameras::FCameraObjectInterfaceParameterBuilder::BuildParametersImpl()
```

[Разбор связанной реализации](symbols-0104.md#sym-103965)

<a id="sym-106528"></a>

## UE::Cameras::FCameraObjectInterfaceParameterBuilder::BuildParameterDefinitions

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraObjectInterfaceParameterBuilder.h, строка 44 · prototype

```
void UE::Cameras::FCameraObjectInterfaceParameterBuilder::BuildParameterDefinitions()
```

[Разбор связанной реализации](symbols-0104.md#sym-103966)

<a id="sym-106529"></a>

## UE::Cameras::FCameraObjectInterfaceParameterBuilder::BuildDefaultParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraObjectInterfaceParameterBuilder.h, строка 45 · prototype

```
void UE::Cameras::FCameraObjectInterfaceParameterBuilder::BuildDefaultParameters()
```

[Разбор связанной реализации](symbols-0104.md#sym-103967)

<a id="sym-106530"></a>

## UE::Cameras::FCameraRigAssetBuilder::FCameraRigAssetBuilder

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraRigAssetBuilder.h, строка 29 · prototype

```
UE_API UE::Cameras::FCameraRigAssetBuilder::FCameraRigAssetBuilder(FCameraBuildContext & InBuildContext)
```

[Разбор связанной реализации](symbols-0104.md#sym-103975)

Комментарий исходника

```
Creates a new camera rig builder.
```

<a id="sym-106531"></a>

## UE::Cameras::FCameraRigAssetBuilder::BuildCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraRigAssetBuilder.h, строка 32 · prototype

```
UE_API void UE::Cameras::FCameraRigAssetBuilder::BuildCameraRig(UCameraRigAsset * InCameraRig)
```

[Разбор связанной реализации](symbols-0104.md#sym-103976)

Комментарий исходника

```
Builds the given camera rig.
```

<a id="sym-106532"></a>

## UE::Cameras::FCameraRigAssetBuilder::BuildCameraRigImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraRigAssetBuilder.h, строка 36 · prototype

```
void UE::Cameras::FCameraRigAssetBuilder::BuildCameraRigImpl()
```

[Разбор связанной реализации](symbols-0104.md#sym-103977)

<a id="sym-106533"></a>

## UE::Cameras::FCameraRigAssetBuilder::UpdateBuildStatus

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraRigAssetBuilder.h, строка 38 · prototype

```
void UE::Cameras::FCameraRigAssetBuilder::UpdateBuildStatus()
```

[Разбор связанной реализации](symbols-0104.md#sym-103978)

<a id="sym-106534"></a>

## UE::Cameras::FCameraShakeAssetBuilder::FCameraShakeAssetBuilder

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraShakeAssetBuilder.h, строка 19 · prototype

```
UE_API UE::Cameras::FCameraShakeAssetBuilder::FCameraShakeAssetBuilder(FCameraBuildContext & InBuildContext)
```

[Разбор связанной реализации](symbols-0104.md#sym-103979)

<a id="sym-106535"></a>

## UE::Cameras::FCameraShakeAssetBuilder::BuildCameraShake

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraShakeAssetBuilder.h, строка 21 · prototype

```
UE_API void UE::Cameras::FCameraShakeAssetBuilder::BuildCameraShake(UCameraShakeAsset * InCameraShake)
```

[Разбор связанной реализации](symbols-0104.md#sym-103980)

<a id="sym-106536"></a>

## UE::Cameras::FCameraShakeAssetBuilder::BuildCameraShakeImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraShakeAssetBuilder.h, строка 25 · prototype

```
void UE::Cameras::FCameraShakeAssetBuilder::BuildCameraShakeImpl()
```

[Разбор связанной реализации](symbols-0104.md#sym-103981)

<a id="sym-106537"></a>

## UE::Cameras::FCameraShakeAssetBuilder::UpdateBuildStatus

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Build/CameraShakeAssetBuilder.h, строка 27 · prototype

```
void UE::Cameras::FCameraShakeAssetBuilder::UpdateBuildStatus()
```

[Разбор связанной реализации](symbols-0104.md#sym-103982)

<a id="sym-106538"></a>

## UE::Cameras::ICameraObjectEventHandler::~ICameraObjectEventHandler

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObject.h, строка 34 · prototype

```
UE::Cameras::ICameraObjectEventHandler::~ICameraObjectEventHandler()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-106539"></a>

## UE::Cameras::ICameraObjectEventHandler::OnCameraObjectInterfaceChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObject.h, строка 37 · function

```
void UE::Cameras::ICameraObjectEventHandler::OnCameraObjectInterfaceChanged()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-106540"></a>

## FCameraObjectAllocationInfo::Append

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObject.h, строка 63 · prototype

```
void FCameraObjectAllocationInfo::Append(const FCameraObjectAllocationInfo & OtherAllocationInfo)
```

[Разбор связанной реализации](symbols-0104.md#sym-103989)

<a id="sym-106541"></a>

## FCameraObjectAllocationInfo::operator ==

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObject.h, строка 65 · prototype

```
bool FCameraObjectAllocationInfo::operator ==(const FCameraObjectAllocationInfo & Other) const
```

Явное объявление · строки 65–65

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-106542"></a>

## FCameraObjectConnections::Add

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObject.h, строка 121 · prototype

```
UE_API void FCameraObjectConnections::Add(UObject * InSource,FName InSourcePropertyName,UObject * InTarget,FName InTargetPropertyName)
```

[Разбор связанной реализации](symbols-0104.md#sym-103990)

<a id="sym-106543"></a>

## FCameraObjectConnections::FindBySource

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObject.h, строка 123 · prototype

```
UE_API FCameraObjectConnection * FCameraObjectConnections::FindBySource(UObject * InSource)
```

[Разбор связанной реализации](symbols-0104.md#sym-103991)

<a id="sym-106544"></a>

## FCameraObjectConnections::FindBySource

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObject.h, строка 124 · prototype

```
UE_API FCameraObjectConnection * FCameraObjectConnections::FindBySource(UObject * InSource,FName InSourcePropertyName)
```

[Разбор связанной реализации](symbols-0104.md#sym-103993)

<a id="sym-106545"></a>

## FCameraObjectConnections::FindByTarget

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObject.h, строка 125 · prototype

```
UE_API FCameraObjectConnection * FCameraObjectConnections::FindByTarget(UObject * InTarget)
```

[Разбор связанной реализации](symbols-0104.md#sym-103995)

<a id="sym-106546"></a>

## FCameraObjectConnections::FindByTarget

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObject.h, строка 126 · prototype

```
UE_API FCameraObjectConnection * FCameraObjectConnections::FindByTarget(UObject * InTarget,FName InTargetPropertyName)
```

[Разбор связанной реализации](symbols-0104.md#sym-103997)

<a id="sym-106547"></a>

## UBaseCameraObject::GetGuid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObject.h, строка 157 · function

```
const FGuid & UBaseCameraObject::GetGuid() const
```

Границы Ctags · строки 157–157

```
157 Возвращает Guid
```

<a id="sym-106548"></a>

## UBaseCameraObject::GetDefaultParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObject.h, строка 160 · function

```
const FInstancedPropertyBag & UBaseCameraObject::GetDefaultParameters() const
```

Границы Ctags · строки 160–160

```
160 Возвращает DefaultParameters
```

<a id="sym-106549"></a>

## UBaseCameraObject::GetDefaultParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObject.h, строка 163 · function

```
FInstancedPropertyBag & UBaseCameraObject::GetDefaultParameters()
```

Границы Ctags · строки 163–163

```
163 Возвращает DefaultParameters
```

<a id="sym-106550"></a>

## UBaseCameraObject::GetParameterDefinitions

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObject.h, строка 166 · function

```
TConstArrayView<FCameraObjectInterfaceParameterDefinition> UBaseCameraObject::GetParameterDefinitions() const
```

AST · строки 166–166

```
166 Возвращает ParameterDefinitions
```

<a id="sym-106551"></a>

## UBaseCameraObject::FindParameterDefinitionByName

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObject.h, строка 171 · prototype

```
UE_API bool UBaseCameraObject::FindParameterDefinitionByName(const FName ParameterName,FCameraObjectInterfaceParameterDefinition & OutParameterDefinition) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104003)

Комментарий исходника

```
Finds a parameter definition by name.
```

<a id="sym-106552"></a>

## UBaseCameraObject::FindParameterDefinitionByGuid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObject.h, строка 174 · prototype

```
UE_API bool UBaseCameraObject::FindParameterDefinitionByGuid(const FGuid & ParameterGuid,FCameraObjectInterfaceParameterDefinition & OutParameterDefinition) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104005)

Комментарий исходника

```
Finds a parameter definition by ID.
```

<a id="sym-106553"></a>

## UBaseCameraObject::GetRootNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObject.h, строка 179 · function

```
UCameraNode * UBaseCameraObject::GetRootNode()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 179–179

```
179 Возвращает nullptr
```

<a id="sym-106554"></a>

## UBaseCameraObject::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObject.h, строка 184 · prototype

```
void UBaseCameraObject::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0104.md#sym-103999)

Комментарий исходника

```
UObject interface.
```

<a id="sym-106555"></a>

## UBaseCameraObject::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObject.h, строка 185 · prototype

```
void UBaseCameraObject::PostLoad()
```

[Разбор связанной реализации](symbols-0104.md#sym-104000)

<a id="sym-106556"></a>

## UBaseCameraObject::PostInitProperties

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObject.h, строка 186 · prototype

```
void UBaseCameraObject::PostInitProperties()
```

[Разбор связанной реализации](symbols-0105.md#sym-104001)

<a id="sym-106557"></a>

## UBaseCameraObject::PostDuplicate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObject.h, строка 187 · prototype

```
void UBaseCameraObject::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-0105.md#sym-104002)

<a id="sym-106558"></a>

## UBaseCameraObject::UpgradeInterfaceConnections

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObject.h, строка 193 · prototype

```
void UBaseCameraObject::UpgradeInterfaceConnections(IObjectTreeGraphRootObject * RootObject,FName DefaultGraphName)
```

[Разбор связанной реализации](symbols-0105.md#sym-104007)

Комментарий исходника

```
Utility method to be called on PostLoad by subclasses that need upgrading old data.
```

<a id="sym-106559"></a>

## FBaseCameraObjectReference::~FBaseCameraObjectReference

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObjectReference.h, строка 57 · prototype

```
FBaseCameraObjectReference::~FBaseCameraObjectReference()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-106560"></a>

## FBaseCameraObjectReference::GetParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObjectReference.h, строка 60 · function

```
const FInstancedOverridablePropertyBag & FBaseCameraObjectReference::GetParameters() const
```

Границы Ctags · строки 60–63

```
62 Возвращает Parameters
```

<a id="sym-106561"></a>

## FBaseCameraObjectReference::GetParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObjectReference.h, строка 66 · function

```
FInstancedOverridablePropertyBag & FBaseCameraObjectReference::GetParameters()
```

Границы Ctags · строки 66–69

```
68 Возвращает Parameters
```

<a id="sym-106562"></a>

## FBaseCameraObjectReference::GetOverriddenParameterGuids

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObjectReference.h, строка 72 · function

```
TConstArrayView<FGuid> FBaseCameraObjectReference::GetOverriddenParameterGuids() const
```

Возвращает результат Parameters.GetOverridenPropertyIDs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает Parameters.GetOverridenPropertyIDs()
```

<a id="sym-106563"></a>

## FBaseCameraObjectReference::GetCameraObject

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObjectReference.h, строка 80 · function

```
const UBaseCameraObject * FBaseCameraObjectReference::GetCameraObject() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 80–80

```
80 Возвращает nullptr
```

<a id="sym-106564"></a>

## FBaseCameraObjectReference::NeedsRebuildParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObjectReference.h, строка 83 · prototype

```
bool FBaseCameraObjectReference::NeedsRebuildParameters() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104014)

Комментарий исходника

```
Returns whether the override parameters structure needs to be rebuilt.
```

<a id="sym-106565"></a>

## FBaseCameraObjectReference::RebuildParametersIfNeeded

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObjectReference.h, строка 85 · prototype

```
bool FBaseCameraObjectReference::RebuildParametersIfNeeded()
```

[Разбор связанной реализации](symbols-0105.md#sym-104015)

Комментарий исходника

```
Rebuilds the override parameters structure, if needed.
```

<a id="sym-106566"></a>

## FBaseCameraObjectReference::RebuildParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObjectReference.h, строка 87 · prototype

```
void FBaseCameraObjectReference::RebuildParameters()
```

[Разбор связанной реализации](symbols-0105.md#sym-104016)

Комментарий исходника

```
Rebuilds the override parameters structure.
```

<a id="sym-106567"></a>

## FBaseCameraObjectReference::PostSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObjectReference.h, строка 93 · prototype

```
void FBaseCameraObjectReference::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0105.md#sym-104019)

<a id="sym-106568"></a>

## FBaseCameraObjectReference::GetCustomCameraNodeParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObjectReference.h, строка 95 · prototype

```
void FBaseCameraObjectReference::GetCustomCameraNodeParameters(UE::Cameras::FCameraNodeParameterInfos & OutParameterInfos)
```

[Разбор связанной реализации](symbols-0105.md#sym-104017)

<a id="sym-106569"></a>

## FBaseCameraObjectReference::PostBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObjectReference.h, строка 97 · prototype

```
bool FBaseCameraObjectReference::PostBuild()
```

[Разбор связанной реализации](symbols-0105.md#sym-104018)

<a id="sym-106570"></a>

## FBaseCameraObjectReference::IsParameterOverridden

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObjectReference.h, строка 99 · prototype

```
bool FBaseCameraObjectReference::IsParameterOverridden(const FGuid & PropertyID) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104012)

<a id="sym-106571"></a>

## FBaseCameraObjectReference::SetParameterOverridden

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObjectReference.h, строка 100 · prototype

```
void FBaseCameraObjectReference::SetParameterOverridden(const FGuid & PropertyID,bool bIsOverridden)
```

[Разбор связанной реализации](symbols-0105.md#sym-104013)

<a id="sym-106572"></a>

## FBaseCameraObjectReference::GetOverriddenParameterGuids

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObjectReference.h, строка 103 · prototype

```
void FBaseCameraObjectReference::GetOverriddenParameterGuids(ContainerType & OutOverriddenIDs) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106575)

<a id="sym-106573"></a>

## FBaseCameraObjectReference::FindMetaData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObjectReference.h, строка 107 · prototype

```
const FCameraObjectInterfaceParameterMetaData * FBaseCameraObjectReference::FindMetaData(const FGuid & PropertyID) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104008)

<a id="sym-106574"></a>

## FBaseCameraObjectReference::GetMetaData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObjectReference.h, строка 111 · prototype

```
FCameraObjectInterfaceParameterMetaData & FBaseCameraObjectReference::GetMetaData(const FGuid & PropertyID)
```

[Разбор связанной реализации](symbols-0105.md#sym-104010)

<a id="sym-106575"></a>

## FBaseCameraObjectReference::GetOverriddenParameterGuids

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BaseCameraObjectReference.h, строка 125 · function

```
void FBaseCameraObjectReference::GetOverriddenParameterGuids(ContainerType & OutOverriddenIDs) const
```

Передаёт управление Parameters.GetOverridenPropertyIDs с аргументами OutOverriddenIDs. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает Parameters.GetOverridenPropertyIDs(OutOverriddenIDs)
```

<a id="sym-106576"></a>

## UE::Cameras::FCameraNodePreBlendParams::FCameraNodePreBlendParams

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendCameraNode.h, строка 29 · function

```
UE::Cameras::FCameraNodePreBlendParams::FCameraNodePreBlendParams(const FCameraNodeEvaluationParams & InEvaluationParams,const FCameraPose & InLastCameraPose,const FCameraVariableTable & InChildVariableTable)
```

AST · строки 29–36

```
33 Инициализирует — : EvaluationParams(InEvaluationParams) , LastCameraPose(InLastCameraPose) , ChildVariableTable(InChildVariableTable)
36 Пустое тело функции.
```

<a id="sym-106577"></a>

## UE::Cameras::FCameraNodePreBlendResult::FCameraNodePreBlendResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendCameraNode.h, строка 53 · function

```
UE::Cameras::FCameraNodePreBlendResult::FCameraNodePreBlendResult(FCameraVariableTable & InVariableTable)
```

AST · строки 53–55

```
54 Инициализирует — : VariableTable(InVariableTable)
55 Пустое тело функции.
```

<a id="sym-106578"></a>

## UE::Cameras::FCameraNodeBlendParams::FCameraNodeBlendParams

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendCameraNode.h, строка 72 · function

```
UE::Cameras::FCameraNodeBlendParams::FCameraNodeBlendParams(const FCameraNodeEvaluationParams & InChildParams,const FCameraNodeEvaluationResult & InChildResult)
```

AST · строки 72–77

```
75 Инициализирует — : ChildParams(InChildParams) , ChildResult(InChildResult)
77 Пустое тело функции.
```

<a id="sym-106579"></a>

## UE::Cameras::FCameraNodeBlendResult::FCameraNodeBlendResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendCameraNode.h, строка 90 · function

```
UE::Cameras::FCameraNodeBlendResult::FCameraNodeBlendResult(FCameraNodeEvaluationResult & InBlendedResult)
```

AST · строки 90–92

```
91 Инициализирует — : BlendedResult(InBlendedResult)
92 Пустое тело функции.
```

<a id="sym-106580"></a>

## UE::Cameras::FBlendCameraNodeEvaluator::BlendParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendCameraNode.h, строка 123 · prototype

```
void UE::Cameras::FBlendCameraNodeEvaluator::BlendParameters(const FCameraNodePreBlendParams & Params,FCameraNodePreBlendResult & OutResult)
```

Комментарий исходника

```
Blend the parameters produced by a camera node tree over another set of values.
```

<a id="sym-106581"></a>

## UE::Cameras::FBlendCameraNodeEvaluator::BlendResults

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendCameraNode.h, строка 126 · prototype

```
void UE::Cameras::FBlendCameraNodeEvaluator::BlendResults(const FCameraNodeBlendParams & Params,FCameraNodeBlendResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104021)

Комментарий исходника

```
Blend the result of a camera node tree over another result.
```

<a id="sym-106582"></a>

## UE::Cameras::FBlendCameraNodeEvaluator::InitializeFromInterruption

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendCameraNode.h, строка 137 · prototype

```
bool UE::Cameras::FBlendCameraNodeEvaluator::InitializeFromInterruption(const FCameraNodeBlendInterruptionParams & Params)
```

[Разбор связанной реализации](symbols-0105.md#sym-104022)

Комментарий исходника

```
Initialize this blend from an interrupted blend.

@return If true, the blend sub-class fully supports seamless transition from the interrupted blend.
	   If false, the blend will be wrapped in an Interrupted Blend node that will freeze the
	   interrupted blend to ensure a seamless transition.
```

<a id="sym-106583"></a>

## UE::Cameras::FBlendCameraNodeEvaluator::SetReversed

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendCameraNode.h, строка 146 · prototype

```
bool UE::Cameras::FBlendCameraNodeEvaluator::SetReversed(bool bInReverse)
```

[Разбор связанной реализации](symbols-0105.md#sym-104023)

Комментарий исходника

```
Reverse the direction of this blend.

@return If true, the blend sub-class fully supports reverse blending.
        If false, the blend will be wrapped in a Reverse Blend node that will cache and swap the
        "from" and "to" results given to the BlendParameters and BlendResults methods.
```

<a id="sym-106584"></a>

## UE::Cameras::FBlendCameraNodeEvaluator::Freeze

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendCameraNode.h, строка 152 · prototype

```
void UE::Cameras::FBlendCameraNodeEvaluator::Freeze()
```

[Разбор связанной реализации](symbols-0105.md#sym-104024)

Комментарий исходника

```
Freezes this blend. A frozen blend can't access its evaluation context or underlying camera node
anymore, and must operate entirely standalone.
```

<a id="sym-106585"></a>

## UE::Cameras::FBlendCameraNodeEvaluator::OnBlendParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendCameraNode.h, строка 157 · function

```
void UE::Cameras::FBlendCameraNodeEvaluator::OnBlendParameters(const FCameraNodePreBlendParams & Params,FCameraNodePreBlendResult & OutResult)
```

AST · строки 157–157

```
157 Пустое тело функции.
```

<a id="sym-106586"></a>

## UE::Cameras::FBlendCameraNodeEvaluator::OnBlendResults

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendCameraNode.h, строка 160 · function

```
void UE::Cameras::FBlendCameraNodeEvaluator::OnBlendResults(const FCameraNodeBlendParams & Params,FCameraNodeBlendResult & OutResult)
```

AST · строки 160–160

```
160 Пустое тело функции.
```

<a id="sym-106587"></a>

## UE::Cameras::FBlendCameraNodeEvaluator::OnInitializeFromInterruption

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendCameraNode.h, строка 163 · function

```
bool UE::Cameras::FBlendCameraNodeEvaluator::OnInitializeFromInterruption(const FCameraNodeBlendInterruptionParams & Params)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 163–163

```
163 Возвращает false
```

<a id="sym-106588"></a>

## UE::Cameras::FBlendCameraNodeEvaluator::OnSetReversed

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendCameraNode.h, строка 166 · function

```
bool UE::Cameras::FBlendCameraNodeEvaluator::OnSetReversed(bool bInReverse)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 166–166

```
166 Возвращает false
```

<a id="sym-106589"></a>

## UE::Cameras::FBlendCameraNodeEvaluator::OnFreeze

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendCameraNode.h, строка 169 · function

```
void UE::Cameras::FBlendCameraNodeEvaluator::OnFreeze()
```

AST · строки 169–169

```
169 Пустое тело функции.
```

<a id="sym-106590"></a>

## UBlendStackCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackCameraNode.h, строка 73 · prototype

```
FCameraNodeEvaluatorPtr UBlendStackCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104025)

Комментарий исходника

```
UCameraNode interface
```

<a id="sym-106591"></a>

## UE::Cameras::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackCameraNode.h, строка 89 · prototype

```
UE::Cameras::DECLARE_MULTICAST_DELEGATE_OneParam(FOnBlendStackCameraRigEvent,const FBlendStackCameraRigEvent &)
```

Явное объявление · строки 89–89

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBlendStackCameraRigEvent,const FBlendStackCameraRigEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-106592"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::FBlendStackCameraNodeEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackCameraNode.h, строка 104 · prototype

```
UE::Cameras::FBlendStackCameraNodeEvaluator::FBlendStackCameraNodeEvaluator()
```

Реализация для этой записи пока не установлена.

<a id="sym-106593"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::~FBlendStackCameraNodeEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackCameraNode.h, строка 105 · prototype

```
UE::Cameras::FBlendStackCameraNodeEvaluator::~FBlendStackCameraNodeEvaluator()
```

[Разбор связанной реализации](symbols-0105.md#sym-104027)

<a id="sym-106594"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::GetActiveCameraRigEvaluationInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackCameraNode.h, строка 108 · prototype

```
FCameraRigEvaluationInfo UE::Cameras::FBlendStackCameraNodeEvaluator::GetActiveCameraRigEvaluationInfo() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104032)

Комментарий исходника

```
Returns information about the top (active) camera rig, if any.
```

<a id="sym-106595"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::GetCameraRigEvaluationInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackCameraNode.h, строка 111 · prototype

```
FCameraRigEvaluationInfo UE::Cameras::FBlendStackCameraNodeEvaluator::GetCameraRigEvaluationInfo(FBlendStackEntryID EntryID) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104033)

Комментарий исходника

```
Returns information about a given camera rig, if any.
```

<a id="sym-106596"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::HasAnyRunningCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackCameraNode.h, строка 114 · prototype

```
bool UE::Cameras::FBlendStackCameraNodeEvaluator::HasAnyRunningCameraRig(TSharedPtr<const FCameraEvaluationContext> InContext) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104034)

Комментарий исходника

```
Returns whether the stack contains any running camera rig with the given context.
```

<a id="sym-106597"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::BuildDetailedDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackCameraNode.h, строка 117 · prototype

```
FBlendStackCameraDebugBlock * UE::Cameras::FBlendStackCameraNodeEvaluator::BuildDetailedDebugBlock(const FCameraDebugBlockBuildParams & Params,const FLinearColor & StartColor,const FLinearColor & EndColor,FCameraDebugBlockBuilder & Builder)
```

[Разбор связанной реализации](symbols-0105.md#sym-104050)

<a id="sym-106598"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::OnCameraRigEvent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackCameraNode.h, строка 126 · function

```
FOnBlendStackCameraRigEvent & UE::Cameras::FBlendStackCameraNodeEvaluator::OnCameraRigEvent()
```

Границы Ctags · строки 126–126

```
126 Возвращает OnCameraRigEventDelegate
```

<a id="sym-106599"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackCameraNode.h, строка 131 · prototype

```
FCameraNodeEvaluatorChildrenView UE::Cameras::FBlendStackCameraNodeEvaluator::OnGetChildren()
```

[Разбор связанной реализации](symbols-0105.md#sym-104035)

Комментарий исходника

```
FCameraNodeEvaluator interface
```

<a id="sym-106600"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackCameraNode.h, строка 132 · prototype

```
void UE::Cameras::FBlendStackCameraNodeEvaluator::OnInitialize(const FCameraNodeEvaluatorInitializeParams & Params,FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104036)

<a id="sym-106601"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::OnExecuteOperation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackCameraNode.h, строка 133 · prototype

```
void UE::Cameras::FBlendStackCameraNodeEvaluator::OnExecuteOperation(const FCameraOperationParams & Params,FCameraOperation & Operation)
```

[Разбор связанной реализации](symbols-0105.md#sym-104037)

<a id="sym-106602"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::OnAddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackCameraNode.h, строка 134 · prototype

```
void UE::Cameras::FBlendStackCameraNodeEvaluator::OnAddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0105.md#sym-104046)

<a id="sym-106603"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackCameraNode.h, строка 135 · prototype

```
void UE::Cameras::FBlendStackCameraNodeEvaluator::OnSerialize(const FCameraNodeEvaluatorSerializeParams & Params,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0105.md#sym-104047)

<a id="sym-106604"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackCameraNode.h, строка 138 · prototype

```
void UE::Cameras::FBlendStackCameraNodeEvaluator::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-106605"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::OnPostBuildAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackCameraNode.h, строка 143 · prototype

```
void UE::Cameras::FBlendStackCameraNodeEvaluator::OnPostBuildAsset(const FGameplayCameraAssetBuildEvent & BuildEvent)
```

[Разбор связанной реализации](symbols-0105.md#sym-104048)

Комментарий исходника

```
IGameplayCamerasLiveEditListener interface
```

<a id="sym-106606"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::InitializeEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackCameraNode.h, строка 150 · prototype

```
void UE::Cameras::FBlendStackCameraNodeEvaluator::InitializeEntry(FCameraRigEntry & NewEntry,const UCameraRigAsset * CameraRig,TSharedPtr<const FCameraEvaluationContext> EvaluationContext,UBlendStackRootCameraNode * EntryRootNode,bool bIsActiveEntry)
```

[Разбор связанной реализации](symbols-0105.md#sym-104028)

<a id="sym-106607"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::IndexOfEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackCameraNode.h, строка 157 · prototype

```
int32 UE::Cameras::FBlendStackCameraNodeEvaluator::IndexOfEntry(const FBlendStackEntryID EntryID) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104029)

<a id="sym-106608"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::FreezeEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackCameraNode.h, строка 159 · prototype

```
void UE::Cameras::FBlendStackCameraNodeEvaluator::FreezeEntry(FCameraRigEntry & Entry)
```

[Разбор связанной реализации](symbols-0105.md#sym-104031)

<a id="sym-106609"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::PopEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackCameraNode.h, строка 161 · prototype

```
void UE::Cameras::FBlendStackCameraNodeEvaluator::PopEntry(int32 EntryIndex)
```

[Разбор связанной реализации](symbols-0105.md#sym-104040)

<a id="sym-106610"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::PopEntries

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackCameraNode.h, строка 162 · prototype

```
void UE::Cameras::FBlendStackCameraNodeEvaluator::PopEntries(int32 FirstIndexToKeep)
```

[Разбор связанной реализации](symbols-0105.md#sym-104041)

<a id="sym-106611"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::BroadcastCameraRigEvent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackCameraNode.h, строка 164 · prototype

```
void UE::Cameras::FBlendStackCameraNodeEvaluator::BroadcastCameraRigEvent(EBlendStackCameraRigEventType EventType,const FCameraRigEntry & Entry,const UCameraRigTransition * Transition=nullptr) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104045)

<a id="sym-106612"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::AddPackageListeners

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackCameraNode.h, строка 167 · prototype

```
void UE::Cameras::FBlendStackCameraNodeEvaluator::AddPackageListeners(FCameraRigEntry & Entry)
```

[Разбор связанной реализации](symbols-0105.md#sym-104042)

<a id="sym-106613"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::RemoveListenedPackages

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackCameraNode.h, строка 168 · prototype

```
void UE::Cameras::FBlendStackCameraNodeEvaluator::RemoveListenedPackages(FCameraRigEntry & Entry)
```

[Разбор связанной реализации](symbols-0105.md#sym-104043)

<a id="sym-106614"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::RemoveListenedPackages

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackCameraNode.h, строка 169 · prototype

```
void UE::Cameras::FBlendStackCameraNodeEvaluator::RemoveListenedPackages(TSharedPtr<IGameplayCamerasLiveEditManager> LiveEditManager,FCameraRigEntry & Entry)
```

[Разбор связанной реализации](symbols-0105.md#sym-104044)

<a id="sym-106615"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::OnEntryReinitialized

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackCameraNode.h, строка 175 · function

```
void UE::Cameras::FBlendStackCameraNodeEvaluator::OnEntryReinitialized(int32 EntryIndex)
```

AST · строки 175–175

```
175 Пустое тело функции.
```

<a id="sym-106616"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::FResolvedEntry::FResolvedEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackCameraNode.h, строка 182 · function

```
UE::Cameras::FBlendStackCameraNodeEvaluator::FResolvedEntry::FResolvedEntry(FCameraRigEntry & InEntry,TSharedPtr<const FCameraEvaluationContext> InContext)
```

AST · строки 182–184

```
183 Инициализирует — : Entry(InEntry), Context(InContext)
184 Пустое тело функции.
```

<a id="sym-106617"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::ResolveEntries

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackCameraNode.h, строка 192 · prototype

```
void UE::Cameras::FBlendStackCameraNodeEvaluator::ResolveEntries(const FCameraNodeEvaluationParams & Params,TArray<FResolvedEntry> & OutResolvedEntries)
```

[Разбор связанной реализации](symbols-0105.md#sym-104038)

<a id="sym-106618"></a>

## UE::Cameras::FBlendStackCameraNodeEvaluator::OnRunFinished

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackCameraNode.h, строка 193 · prototype

```
void UE::Cameras::FBlendStackCameraNodeEvaluator::OnRunFinished(FCameraNodeEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104039)

<a id="sym-106619"></a>

## UE::Cameras::FBlendStackSummaryCameraDebugBlock::FBlendStackSummaryCameraDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackCameraNode.h, строка 273 · prototype

```
UE::Cameras::FBlendStackSummaryCameraDebugBlock::FBlendStackSummaryCameraDebugBlock()
```

[Разбор связанной реализации](symbols-0105.md#sym-104052)

<a id="sym-106620"></a>

## UE::Cameras::FBlendStackSummaryCameraDebugBlock::FBlendStackSummaryCameraDebugBlock

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackCameraNode.h, строка 274 · prototype

```
UE::Cameras::FBlendStackSummaryCameraDebugBlock::FBlendStackSummaryCameraDebugBlock(const FBlendStackCameraNodeEvaluator & InEvaluator)
```

[Разбор связанной реализации](symbols-0105.md#sym-104053)

<a id="sym-106621"></a>

## UE::Cameras::FBlendStackSummaryCameraDebugBlock::OnDebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackCameraNode.h, строка 278 · prototype

```
void UE::Cameras::FBlendStackSummaryCameraDebugBlock::OnDebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer)
```

[Разбор связанной реализации](symbols-0105.md#sym-104054)

<a id="sym-106622"></a>

## UE::Cameras::FBlendStackSummaryCameraDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackCameraNode.h, строка 279 · prototype

```
void UE::Cameras::FBlendStackSummaryCameraDebugBlock::OnSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0105.md#sym-104055)

<a id="sym-106623"></a>

## UE::Cameras::FBlendStackCameraDebugBlock::OnSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackCameraNode.h, строка 294 · prototype

```
void UE::Cameras::FBlendStackCameraDebugBlock::OnSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0105.md#sym-104058)

<a id="sym-106624"></a>

## UE::Cameras::FBlendStackEntryID::FBlendStackEntryID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackEntryID.h, строка 28 · function

```
UE::Cameras::FBlendStackEntryID::FBlendStackEntryID()
```

AST · строки 28–28

```
28 Инициализирует — : Value(INVALID)
28 Пустое тело функции.
```

<a id="sym-106625"></a>

## UE::Cameras::FBlendStackEntryID::IsValid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackEntryID.h, строка 30 · function

```
bool UE::Cameras::FBlendStackEntryID::IsValid() const
```

Результат определяет оператор != для левого операнда Value и правого операнда INVALID.

AST · строки 30–30

```
30 Возвращает Value != INVALID
```

<a id="sym-106626"></a>

## UE::Cameras::FBlendStackEntryID::operator bool

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackEntryID.h, строка 32 · function

```
UE::Cameras::FBlendStackEntryID::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 32–32

```
32 Возвращает IsValid()
```

<a id="sym-106627"></a>

## UE::Cameras::operator ==

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackEntryID.h, строка 36 · function

```
bool UE::Cameras::operator ==(FBlendStackEntryID A,FBlendStackEntryID B)
```

Результат определяет оператор == для левого операнда A.Value и правого операнда B.Value.

AST · строки 36–39

```
38 Возвращает A.Value == B.Value
```

<a id="sym-106628"></a>

## UE::Cameras::operator !=

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackEntryID.h, строка 41 · function

```
bool UE::Cameras::operator !=(FBlendStackEntryID A,FBlendStackEntryID B)
```

AST · строки 41–44

```
43 Возвращает !(A == B)
```

<a id="sym-106629"></a>

## UE::Cameras::GetTypeHash

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackEntryID.h, строка 46 · function

```
uint32 UE::Cameras::GetTypeHash(FBlendStackEntryID In)
```

AST · строки 46–49

```
48 Возвращает In.Value
```

<a id="sym-106630"></a>

## UE::Cameras::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackEntryID.h, строка 51 · function

```
FArchive & UE::Cameras::operator <<(FArchive & Ar,FBlendStackEntryID & In)
```

Границы Ctags · строки 51–55

```
53 Операция — Ar << In.Value
54 Возвращает Ar
```

<a id="sym-106631"></a>

## UE::Cameras::LexToString

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackEntryID.h, строка 57 · function

```
FString UE::Cameras::LexToString(FBlendStackEntryID In)
```

Возвращает результат LexToString с аргументами In.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает LexToString(In.Value)
```

<a id="sym-106632"></a>

## UE::Cameras::FBlendStackEntryID::FBlendStackEntryID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BlendStackEntryID.h, строка 64 · function

```
UE::Cameras::FBlendStackEntryID::FBlendStackEntryID(uint32 InValue)
```

AST · строки 64–66

```
65 Инициализирует — : Value(InValue)
66 Пустое тело функции.
```

<a id="sym-106633"></a>

## UE::Cameras::FBuiltInCameraVariables::Get

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BuiltInCameraVariables.h, строка 56 · prototype

```
UE_API const FBuiltInCameraVariables & UE::Cameras::FBuiltInCameraVariables::Get()
```

[Разбор связанной реализации](symbols-0105.md#sym-104107)

Комментарий исходника

```
Singleton access.
```

<a id="sym-106634"></a>

## UE::Cameras::FBuiltInCameraVariables::GetDefinition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BuiltInCameraVariables.h, строка 59 · prototype

```
UE_API const FCameraVariableDefinition & UE::Cameras::FBuiltInCameraVariables::GetDefinition(EBuiltInDoubleCameraVariable BuiltInVariable) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104109)

Комментарий исходника

```
Get the definition of a built-in camera variable.
```

<a id="sym-106635"></a>

## UE::Cameras::FBuiltInCameraVariables::GetDefinition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BuiltInCameraVariables.h, строка 61 · prototype

```
UE_API const FCameraVariableDefinition & UE::Cameras::FBuiltInCameraVariables::GetDefinition(EBuiltInVector2dCameraVariable BuiltInVariable) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104110)

Комментарий исходника

```
Get the definition of a built-in camera variable.
```

<a id="sym-106636"></a>

## UE::Cameras::FBuiltInCameraVariables::GetDefinition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BuiltInCameraVariables.h, строка 63 · prototype

```
UE_API const FCameraVariableDefinition & UE::Cameras::FBuiltInCameraVariables::GetDefinition(EBuiltInRotator3dCameraVariable BuiltInVariable) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104111)

Комментарий исходника

```
Get the definition of a built-in camera variable.
```

<a id="sym-106637"></a>

## UE::Cameras::FBuiltInCameraVariables::FBuiltInCameraVariables

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/BuiltInCameraVariables.h, строка 79 · prototype

```
UE::Cameras::FBuiltInCameraVariables::FBuiltInCameraVariables()
```

[Разбор связанной реализации](symbols-0105.md#sym-104108)

<a id="sym-106638"></a>

## UE::Cameras::ICameraAssetEventHandler::~ICameraAssetEventHandler

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 34 · prototype

```
UE::Cameras::ICameraAssetEventHandler::~ICameraAssetEventHandler()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-106639"></a>

## UE::Cameras::ICameraAssetEventHandler::OnCameraDirectorChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 37 · function

```
void UE::Cameras::ICameraAssetEventHandler::OnCameraDirectorChanged(UCameraAsset * InCameraAsset,const TCameraPropertyChangedEvent<UCameraDirector * > & Event)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-106640"></a>

## UE::Cameras::ICameraAssetEventHandler::OnEnterTransitionsChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 39 · function

```
void UE::Cameras::ICameraAssetEventHandler::OnEnterTransitionsChanged(UCameraAsset * InCameraAsset,const TCameraArrayChangedEvent<UCameraRigTransition * > & Event)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-106641"></a>

## UE::Cameras::ICameraAssetEventHandler::OnExitTransitionsChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 41 · function

```
void UE::Cameras::ICameraAssetEventHandler::OnExitTransitionsChanged(UCameraAsset * InCameraAsset,const TCameraArrayChangedEvent<UCameraRigTransition * > & Event)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-106642"></a>

## UE::Cameras::ICameraAssetEventHandler::OnCameraAssetInterfaceChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 43 · function

```
void UE::Cameras::ICameraAssetEventHandler::OnCameraAssetInterfaceChanged()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-106643"></a>

## UCameraAssetInterfaceParameter::GetGuid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 72 · function

```
const FGuid & UCameraAssetInterfaceParameter::GetGuid() const
```

Границы Ctags · строки 72–72

```
72 Возвращает Guid
```

<a id="sym-106644"></a>

## UCameraAssetInterfaceParameter::GetParameterDefinition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 75 · prototype

```
bool UCameraAssetInterfaceParameter::GetParameterDefinition(FCameraObjectInterfaceParameterDefinition & OutParameterDefinition) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104115)

Комментарий исходника

```
Gets the parameter definition.
```

<a id="sym-106645"></a>

## UCameraAssetInterfaceParameter::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 86 · prototype

```
void UCameraAssetInterfaceParameter::PostLoad()
```

[Разбор связанной реализации](symbols-0105.md#sym-104112)

Комментарий исходника

```
UObject interface.
```

<a id="sym-106646"></a>

## UCameraAssetInterfaceParameter::PostInitProperties

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 87 · prototype

```
void UCameraAssetInterfaceParameter::PostInitProperties()
```

[Разбор связанной реализации](symbols-0105.md#sym-104113)

<a id="sym-106647"></a>

## UCameraAssetInterfaceParameter::PostDuplicate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 88 · prototype

```
void UCameraAssetInterfaceParameter::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-0105.md#sym-104114)

<a id="sym-106648"></a>

## UCameraAsset::GetCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 140 · function

```
UCameraDirector * UCameraAsset::GetCameraDirector() const
```

AST · строки 140–140

```
140 Возвращает CameraDirector
```

<a id="sym-106649"></a>

## UCameraAsset::SetCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 142 · prototype

```
void UCameraAsset::SetCameraDirector(UCameraDirector * InCameraDirector)
```

[Разбор связанной реализации](symbols-0105.md#sym-104118)

Комментарий исходника

```
Sets the camera director.
```

<a id="sym-106650"></a>

## UCameraAsset::GetEnterTransitions

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 145 · function

```
TArrayView<const TObjectPtr<UCameraRigTransition>> UCameraAsset::GetEnterTransitions() const
```

AST · строки 145–145

```
145 Возвращает EnterTransitions
```

<a id="sym-106651"></a>

## UCameraAsset::AddEnterTransition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 147 · prototype

```
void UCameraAsset::AddEnterTransition(UCameraRigTransition * InTransition)
```

[Разбор связанной реализации](symbols-0105.md#sym-104119)

Комментарий исходника

```
Adds an enter transition.
```

<a id="sym-106652"></a>

## UCameraAsset::RemoveEnterTransition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 149 · prototype

```
int32 UCameraAsset::RemoveEnterTransition(UCameraRigTransition * InTransition)
```

[Разбор связанной реализации](symbols-0105.md#sym-104120)

Комментарий исходника

```
Removes an enter transition.
```

<a id="sym-106653"></a>

## UCameraAsset::GetExitTransitions

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 152 · function

```
TArrayView<const TObjectPtr<UCameraRigTransition>> UCameraAsset::GetExitTransitions() const
```

AST · строки 152–152

```
152 Возвращает ExitTransitions
```

<a id="sym-106654"></a>

## UCameraAsset::AddExitTransition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 154 · prototype

```
void UCameraAsset::AddExitTransition(UCameraRigTransition * InTransition)
```

[Разбор связанной реализации](symbols-0105.md#sym-104121)

Комментарий исходника

```
Adds an exit transition.
```

<a id="sym-106655"></a>

## UCameraAsset::RemoveExitTransition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 156 · prototype

```
int32 UCameraAsset::RemoveExitTransition(UCameraRigTransition * InTransition)
```

[Разбор связанной реализации](symbols-0105.md#sym-104122)

Комментарий исходника

```
Removes an exit transition.
```

<a id="sym-106656"></a>

## UCameraAsset::GetDefaultParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 161 · function

```
const FInstancedPropertyBag & UCameraAsset::GetDefaultParameters() const
```

Границы Ctags · строки 161–161

```
161 Возвращает DefaultParameters
```

<a id="sym-106657"></a>

## UCameraAsset::GetDefaultParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 163 · function

```
FInstancedPropertyBag & UCameraAsset::GetDefaultParameters()
```

Границы Ctags · строки 163–163

```
163 Возвращает DefaultParameters
```

<a id="sym-106658"></a>

## UCameraAsset::GetParameterDefinitions

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 166 · function

```
TConstArrayView<FCameraObjectInterfaceParameterDefinition> UCameraAsset::GetParameterDefinitions() const
```

AST · строки 166–166

```
166 Возвращает ParameterDefinitions
```

<a id="sym-106659"></a>

## UCameraAsset::BuildCamera

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 174 · prototype

```
void UCameraAsset::BuildCamera()
```

[Разбор связанной реализации](symbols-0105.md#sym-104127)

Комментарий исходника

```
Builds and validates this camera, including all its camera rigs.
Errors and warnings will go to the console.
```

<a id="sym-106660"></a>

## UCameraAsset::BuildCamera

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 180 · prototype

```
void UCameraAsset::BuildCamera(UE::Cameras::FCameraBuildContext & InBuildContext)
```

[Разбор связанной реализации](symbols-0105.md#sym-104128)

Комментарий исходника

```
Builds and validates this camera, including all its camera rigs.
Errors and warnings will go to the provided build context.
```

<a id="sym-106661"></a>

## UCameraAsset::GetBuildStatus

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 188 · function

```
ECameraBuildStatus UCameraAsset::GetBuildStatus() const
```

AST · строки 188–188

```
188 Возвращает BuildStatus
```

<a id="sym-106662"></a>

## UCameraAsset::DirtyBuildStatus

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 189 · prototype

```
void UCameraAsset::DirtyBuildStatus()
```

[Разбор связанной реализации](symbols-0105.md#sym-104129)

<a id="sym-106663"></a>

## UCameraAsset::SetBuildStatus

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 192 · function

```
void UCameraAsset::SetBuildStatus(ECameraBuildStatus InBuildStatus)
```

Выполняет присваивание BuildStatus из InBuildStatus. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 192–192

```
192 Записывает в BuildStatus значение InBuildStatus
```

<a id="sym-106664"></a>

## UCameraAsset::GetAllocationInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 195 · function

```
const FCameraAssetAllocationInfo & UCameraAsset::GetAllocationInfo() const
```

Границы Ctags · строки 195–195

```
195 Возвращает AllocationInfo
```

<a id="sym-106665"></a>

## UCameraAsset::GetGraphNodePosition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 201 · prototype

```
void UCameraAsset::GetGraphNodePosition(FName InGraphName,int32 & NodePosX,int32 & NodePosY) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104131)

<a id="sym-106666"></a>

## UCameraAsset::OnGraphNodeMoved

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 202 · prototype

```
void UCameraAsset::OnGraphNodeMoved(FName InGraphName,int32 NodePosX,int32 NodePosY,bool bMarkDirty)
```

[Разбор связанной реализации](symbols-0105.md#sym-104132)

<a id="sym-106667"></a>

## UCameraAsset::GetSupportFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 203 · function

```
EObjectTreeGraphObjectSupportFlags UCameraAsset::GetSupportFlags(FName InGraphName) const
```

AST · строки 203–203

```
203 Возвращает EObjectTreeGraphObjectSupportFlags::CommentText
```

<a id="sym-106668"></a>

## UCameraAsset::GetGraphNodeCommentText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 204 · prototype

```
const FString & UCameraAsset::GetGraphNodeCommentText(FName InGraphName) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104133)

<a id="sym-106669"></a>

## UCameraAsset::OnUpdateGraphNodeCommentText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 205 · prototype

```
void UCameraAsset::OnUpdateGraphNodeCommentText(FName InGraphName,const FString & NewComment)
```

[Разбор связанной реализации](symbols-0105.md#sym-104134)

<a id="sym-106670"></a>

## UCameraAsset::GetConnectableObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 210 · prototype

```
void UCameraAsset::GetConnectableObjects(FName InGraphName,TSet<UObject * > & OutObjects) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104135)

<a id="sym-106671"></a>

## UCameraAsset::AddConnectableObject

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 211 · prototype

```
void UCameraAsset::AddConnectableObject(FName InGraphName,UObject * InObject)
```

[Разбор связанной реализации](symbols-0105.md#sym-104136)

<a id="sym-106672"></a>

## UCameraAsset::RemoveConnectableObject

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 212 · prototype

```
void UCameraAsset::RemoveConnectableObject(FName InGraphName,UObject * InObject)
```

[Разбор связанной реализации](symbols-0105.md#sym-104137)

<a id="sym-106673"></a>

## UCameraAsset::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 216 · prototype

```
void UCameraAsset::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0105.md#sym-104123)

Комментарий исходника

```
UObject interface.
```

<a id="sym-106674"></a>

## UCameraAsset::PreSave

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 217 · prototype

```
void UCameraAsset::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0105.md#sym-104130)

<a id="sym-106675"></a>

## UCameraAsset::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 218 · prototype

```
void UCameraAsset::PostLoad()
```

[Разбор связанной реализации](symbols-0105.md#sym-104124)

<a id="sym-106676"></a>

## UCameraAsset::GetAssetRegistryTags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 219 · prototype

```
void UCameraAsset::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104125)

<a id="sym-106677"></a>

## UCameraAsset::PostEditChangeProperty

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAsset.h, строка 221 · prototype

```
void UCameraAsset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0105.md#sym-104126)

<a id="sym-106678"></a>

## FCameraAssetReference::FCameraAssetReference

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAssetReference.h, строка 30 · prototype

```
FCameraAssetReference::FCameraAssetReference()
```

[Разбор связанной реализации](symbols-0105.md#sym-104138)

<a id="sym-106679"></a>

## FCameraAssetReference::FCameraAssetReference

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAssetReference.h, строка 31 · prototype

```
FCameraAssetReference::FCameraAssetReference(UCameraAsset * InCameraAsset)
```

[Разбор связанной реализации](symbols-0105.md#sym-104139)

<a id="sym-106680"></a>

## FCameraAssetReference::IsValid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAssetReference.h, строка 34 · function

```
bool FCameraAssetReference::IsValid() const
```

Результат определяет оператор != для левого операнда CameraAsset и правого операнда nullptr.

AST · строки 34–37

```
36 Возвращает CameraAsset != nullptr
```

<a id="sym-106681"></a>

## FCameraAssetReference::GetCameraAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAssetReference.h, строка 40 · function

```
UCameraAsset * FCameraAssetReference::GetCameraAsset()
```

AST · строки 40–43

```
42 Возвращает CameraAsset
```

<a id="sym-106682"></a>

## FCameraAssetReference::GetCameraAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAssetReference.h, строка 46 · function

```
const UCameraAsset * FCameraAssetReference::GetCameraAsset() const
```

AST · строки 46–49

```
48 Возвращает CameraAsset
```

<a id="sym-106683"></a>

## FCameraAssetReference::SetCameraAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAssetReference.h, строка 52 · function

```
void FCameraAssetReference::SetCameraAsset(UCameraAsset * InCameraAsset)
```

AST · строки 52–59

```
54 Если (CameraAsset != InCameraAsset)
56   Записывает в CameraAsset значение InCameraAsset
57   Вызывает RebuildParameters()
```

<a id="sym-106684"></a>

## FCameraAssetReference::GetParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAssetReference.h, строка 62 · function

```
const FInstancedOverridablePropertyBag & FCameraAssetReference::GetParameters() const
```

Границы Ctags · строки 62–65

```
64 Возвращает Parameters
```

<a id="sym-106685"></a>

## FCameraAssetReference::GetParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAssetReference.h, строка 68 · function

```
FInstancedOverridablePropertyBag & FCameraAssetReference::GetParameters()
```

Границы Ctags · строки 68–71

```
70 Возвращает Parameters
```

<a id="sym-106686"></a>

## FCameraAssetReference::GetOverriddenParameterGuids

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAssetReference.h, строка 74 · function

```
TConstArrayView<FGuid> FCameraAssetReference::GetOverriddenParameterGuids() const
```

Возвращает результат Parameters.GetOverridenPropertyIDs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает Parameters.GetOverridenPropertyIDs()
```

<a id="sym-106687"></a>

## FCameraAssetReference::ApplyParameterOverrides

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAssetReference.h, строка 82 · prototype

```
void FCameraAssetReference::ApplyParameterOverrides(UE::Cameras::FCameraNodeEvaluationResult & OutResult,bool bDrivenOnly) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104140)

Комментарий исходника

```
Applies the parameter override values to the given evaluation result.
```

<a id="sym-106688"></a>

## FCameraAssetReference::NeedsRebuildParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAssetReference.h, строка 87 · prototype

```
bool FCameraAssetReference::NeedsRebuildParameters() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104144)

Комментарий исходника

```
Returns whether the override parameters structure needs to be rebuilt.
```

<a id="sym-106689"></a>

## FCameraAssetReference::RebuildParametersIfNeeded

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAssetReference.h, строка 89 · prototype

```
bool FCameraAssetReference::RebuildParametersIfNeeded()
```

[Разбор связанной реализации](symbols-0105.md#sym-104145)

Комментарий исходника

```
Rebuilds the override parameters structure, if needed.
```

<a id="sym-106690"></a>

## FCameraAssetReference::RebuildParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAssetReference.h, строка 91 · prototype

```
void FCameraAssetReference::RebuildParameters()
```

[Разбор связанной реализации](symbols-0105.md#sym-104146)

Комментарий исходника

```
Rebuilds the override parameters structure.
```

<a id="sym-106691"></a>

## FCameraAssetReference::SerializeFromMismatchedTag

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAssetReference.h, строка 97 · prototype

```
bool FCameraAssetReference::SerializeFromMismatchedTag(FPropertyTag const & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0105.md#sym-104147)

<a id="sym-106692"></a>

## FCameraAssetReference::PostSerialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAssetReference.h, строка 98 · prototype

```
void FCameraAssetReference::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0105.md#sym-104148)

<a id="sym-106693"></a>

## FCameraAssetReference::IsParameterOverridden

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAssetReference.h, строка 100 · prototype

```
bool FCameraAssetReference::IsParameterOverridden(const FGuid PropertyID) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104142)

<a id="sym-106694"></a>

## FCameraAssetReference::SetParameterOverridden

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraAssetReference.h, строка 101 · prototype

```
void FCameraAssetReference::SetParameterOverridden(const FGuid PropertyID,bool bIsOverridden)
```

[Разбор связанной реализации](symbols-0105.md#sym-104143)

<a id="sym-106695"></a>

## UE::Cameras::TCameraContextDataReader::TCameraContextDataReader

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataReader.h, строка 15 · function

```
UE::Cameras::TCameraContextDataReader::TCameraContextDataReader()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-106696"></a>

## UE::Cameras::TCameraContextDataReader::TCameraContextDataReader

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataReader.h, строка 18 · function

```
UE::Cameras::TCameraContextDataReader::TCameraContextDataReader(const ParameterType & Parameter)
```

Передаёт управление Initialize с аргументами Parameter. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает Initialize(Parameter)
```

<a id="sym-106697"></a>

## UE::Cameras::TCameraContextDataReader::TCameraContextDataReader

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataReader.h, строка 23 · function

```
UE::Cameras::TCameraContextDataReader::TCameraContextDataReader(const DataType * InDefaultValuePtr,FCameraContextDataID InDataID)
```

Передаёт управление Initialize с аргументами InDefaultValuePtr, InDataID. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает Initialize(InDefaultValuePtr, InDataID)
```

<a id="sym-106698"></a>

## UE::Cameras::TCameraContextDataReader::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataReader.h, строка 29 · function

```
void UE::Cameras::TCameraContextDataReader::Initialize(const ParameterType & Parameter)
```

AST · строки 29–39

```
31 Операция — static_assert( std::is_same<DataType, typename ParameterType::DataType>(), "The given parameter is of the wrong type for this reader! Data types must be the same.");
35 Записывает в DefaultValuePtr значение &Parameter.Value
36 Записывает в DataID значение Parameter.DataID
38 Вызывает ensureMsgf(DefaultValuePtr, TEXT("The given parameter doesn't have a value!"))
```

<a id="sym-106699"></a>

## UE::Cameras::TCameraContextDataReader::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataReader.h, строка 41 · function

```
void UE::Cameras::TCameraContextDataReader::Initialize(const DataType * InDefaultValuePtr,FCameraContextDataID InDataID)
```

AST · строки 41–47

```
43 Записывает в DefaultValuePtr значение InDefaultValuePtr
44 Записывает в DataID значение InDataID
46 Вызывает ensureMsgf(DefaultValuePtr, TEXT("No default value was provided!"))
```

<a id="sym-106700"></a>

## UE::Cameras::TCameraContextDataReader::Get

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataReader.h, строка 49 · function

```
DataType UE::Cameras::TCameraContextDataReader::Get(const FCameraContextDataTable & ContextDataTable) const
```

AST · строки 49–76

```
51 Если (!DataID.IsValid())
53   Возвращает (DefaultValuePtr ? *DefaultValuePtr : DataType())
56 Если (std::is_enum_v<DataType>)
62   Если (const uint8* RawValue = ContextDataTable.TryGetData( DataID, ECameraContextDataType::Enum, StaticEnum<DataType>()))
65     Возвращает DataType(*reinterpret_cast<const uint32*>(RawValue))
68 Иначе
70   Если (const DataType* ActualValue = ContextDataTable.TryGetData<DataType>(DataID))
72     Возвращает *ActualValue
75 Возвращает (DefaultValuePtr ? *DefaultValuePtr : DataType())
```

<a id="sym-106701"></a>

## UE::Cameras::TCameraContextDataReader::GetRef

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataReader.h, строка 78 · function

```
const DataType & UE::Cameras::TCameraContextDataReader::GetRef(const FCameraContextDataTable & ContextDataTable) const
```

Границы Ctags · строки 78–94

```
80 Объявляет — static const DataType StaticDefaultValue = DataType();
82 Операция — static_assert(!std::is_enum_v<DataType>, "Can't use GetRef with enum types, please use Get instead");
84 Если (!DataID.IsValid())
86   Возвращает (DefaultValuePtr ? *DefaultValuePtr : StaticDefaultValue)
89 Если (const DataType* ActualValue = ContextDataTable.TryGetData<DataType>(DataID))
91   Возвращает *ActualValue
93 Возвращает (DefaultValuePtr ? *DefaultValuePtr : StaticDefaultValue)
```

<a id="sym-106702"></a>

## UE::Cameras::TCameraContextDataTraits::GetDataType

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 32 · prototype

```
ECameraContextDataType UE::Cameras::TCameraContextDataTraits::GetDataType()
```

[Разбор связанной реализации](symbols-0107.md#sym-106801)

<a id="sym-106703"></a>

## UE::Cameras::TCameraContextDataTraits::GetDataTypeObject

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 33 · prototype

```
const UObject * UE::Cameras::TCameraContextDataTraits::GetDataTypeObject()
```

[Разбор связанной реализации](symbols-0107.md#sym-106802)

<a id="sym-106704"></a>

## UE::Cameras::FCameraContextDataTable::FCameraContextDataTable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 58 · prototype

```
UE::Cameras::FCameraContextDataTable::FCameraContextDataTable()
```

[Разбор связанной реализации](symbols-0105.md#sym-104149)

<a id="sym-106705"></a>

## UE::Cameras::FCameraContextDataTable::~FCameraContextDataTable

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 59 · prototype

```
UE::Cameras::FCameraContextDataTable::~FCameraContextDataTable()
```

[Разбор связанной реализации](symbols-0105.md#sym-104150)

<a id="sym-106706"></a>

## UE::Cameras::FCameraContextDataTable::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 62 · prototype

```
void UE::Cameras::FCameraContextDataTable::Initialize(const FCameraContextDataTableAllocationInfo & AllocationInfo)
```

[Разбор связанной реализации](symbols-0105.md#sym-104152)

Комментарий исходника

```
Initializes the context data table so that it fits the provided allocation info.
```

<a id="sym-106707"></a>

## UE::Cameras::FCameraContextDataTable::EnsureData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 68 · prototype

```
bool UE::Cameras::FCameraContextDataTable::EnsureData(const FCameraContextDataTableAllocationInfo & AllocationInfo)
```

[Разбор связанной реализации](symbols-0105.md#sym-104153)

Комментарий исходника

```
Ensure that all the data referenced in the given allocation info exist in the table.
Returns false if some data had to be added.
```

<a id="sym-106708"></a>

## UE::Cameras::FCameraContextDataTable::AddData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 71 · prototype

```
void UE::Cameras::FCameraContextDataTable::AddData(const FCameraContextDataDefinition & DataDefinition)
```

[Разбор связанной реализации](symbols-0105.md#sym-104154)

Комментарий исходника

```
Adds a data entry to the table.
```

<a id="sym-106709"></a>

## UE::Cameras::FCameraContextDataTable::GetNameData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 77 · prototype

```
const FName & UE::Cameras::FCameraContextDataTable::GetNameData(FCameraContextDataID InID) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104164)

<a id="sym-106710"></a>

## UE::Cameras::FCameraContextDataTable::GetStringData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 78 · prototype

```
const FString & UE::Cameras::FCameraContextDataTable::GetStringData(FCameraContextDataID InID) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104165)

<a id="sym-106711"></a>

## UE::Cameras::FCameraContextDataTable::GetEnumData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 79 · prototype

```
uint32 UE::Cameras::FCameraContextDataTable::GetEnumData(FCameraContextDataID InID,const UEnum * EnumType) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104166)

<a id="sym-106712"></a>

## UE::Cameras::FCameraContextDataTable::GetStructViewData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 80 · prototype

```
FConstStructView UE::Cameras::FCameraContextDataTable::GetStructViewData(FCameraContextDataID InID,const UScriptStruct * StructType) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104167)

<a id="sym-106713"></a>

## UE::Cameras::FCameraContextDataTable::GetInstancedStructData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 81 · prototype

```
FInstancedStruct UE::Cameras::FCameraContextDataTable::GetInstancedStructData(FCameraContextDataID InID,const UScriptStruct * StructType) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104168)

<a id="sym-106714"></a>

## UE::Cameras::FCameraContextDataTable::GetObjectData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 82 · prototype

```
UObject * UE::Cameras::FCameraContextDataTable::GetObjectData(FCameraContextDataID InID) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104169)

<a id="sym-106715"></a>

## UE::Cameras::FCameraContextDataTable::GetClassData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 83 · prototype

```
UClass * UE::Cameras::FCameraContextDataTable::GetClassData(FCameraContextDataID InID) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104170)

<a id="sym-106716"></a>

## UE::Cameras::FCameraContextDataTable::GetEnumData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 86 · prototype

```
EnumType UE::Cameras::FCameraContextDataTable::GetEnumData(FCameraContextDataID InID) const
```

Реализация для этой записи пока не установлена.

<a id="sym-106717"></a>

## UE::Cameras::FCameraContextDataTable::GetStructData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 89 · prototype

```
const StructType & UE::Cameras::FCameraContextDataTable::GetStructData(FCameraContextDataID InID) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106786)

<a id="sym-106718"></a>

## UE::Cameras::FCameraContextDataTable::GetObjectData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 92 · prototype

```
ObjectClass * UE::Cameras::FCameraContextDataTable::GetObjectData(FCameraContextDataID InID) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106787)

<a id="sym-106719"></a>

## UE::Cameras::FCameraContextDataTable::GetClassData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 95 · prototype

```
TSubclassOf<BaseClass> UE::Cameras::FCameraContextDataTable::GetClassData(FCameraContextDataID InID) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106788)

<a id="sym-106720"></a>

## UE::Cameras::FCameraContextDataTable::TryGetData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 98 · prototype

```
const ValueType * UE::Cameras::FCameraContextDataTable::TryGetData(FCameraContextDataID InID) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106789)

<a id="sym-106721"></a>

## UE::Cameras::FCameraContextDataTable::TryGetArrayData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 101 · prototype

```
TConstArrayView<ValueType> UE::Cameras::FCameraContextDataTable::TryGetArrayData(FCameraContextDataID InID) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106790)

<a id="sym-106722"></a>

## UE::Cameras::FCameraContextDataTable::TryGetArrayData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 104 · prototype

```
bool UE::Cameras::FCameraContextDataTable::TryGetArrayData(FCameraContextDataID InID,TConstArrayView<ValueType> & OutValues) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106791)

<a id="sym-106723"></a>

## UE::Cameras::FCameraContextDataTable::TryGetArrayData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 107 · prototype

```
const ValueType * UE::Cameras::FCameraContextDataTable::TryGetArrayData(FCameraContextDataID InID,int32 ArrayIndex) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106792)

<a id="sym-106724"></a>

## UE::Cameras::FCameraContextDataTable::SetNameData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 111 · prototype

```
void UE::Cameras::FCameraContextDataTable::SetNameData(FCameraContextDataID InID,const FName & InData)
```

[Разбор связанной реализации](symbols-0105.md#sym-104171)

<a id="sym-106725"></a>

## UE::Cameras::FCameraContextDataTable::SetStringData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 112 · prototype

```
void UE::Cameras::FCameraContextDataTable::SetStringData(FCameraContextDataID InID,const FString & InData)
```

[Разбор связанной реализации](symbols-0105.md#sym-104172)

<a id="sym-106726"></a>

## UE::Cameras::FCameraContextDataTable::SetEnumData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 113 · prototype

```
void UE::Cameras::FCameraContextDataTable::SetEnumData(FCameraContextDataID InID,const UEnum * EnumType,uint32 InData)
```

[Разбор связанной реализации](symbols-0105.md#sym-104173)

<a id="sym-106727"></a>

## UE::Cameras::FCameraContextDataTable::SetObjectData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 114 · prototype

```
void UE::Cameras::FCameraContextDataTable::SetObjectData(FCameraContextDataID InID,UObject * InData)
```

[Разбор связанной реализации](symbols-0105.md#sym-104174)

<a id="sym-106728"></a>

## UE::Cameras::FCameraContextDataTable::SetClassData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 115 · prototype

```
void UE::Cameras::FCameraContextDataTable::SetClassData(FCameraContextDataID InID,UClass * InData)
```

[Разбор связанной реализации](symbols-0105.md#sym-104175)

<a id="sym-106729"></a>

## UE::Cameras::FCameraContextDataTable::SetEnumData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 118 · prototype

```
void UE::Cameras::FCameraContextDataTable::SetEnumData(FCameraContextDataID InID,EnumType InData)
```

[Разбор связанной реализации](symbols-0107.md#sym-106793)

<a id="sym-106730"></a>

## UE::Cameras::FCameraContextDataTable::SetStructData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 121 · prototype

```
void UE::Cameras::FCameraContextDataTable::SetStructData(FCameraContextDataID InID,const StructType & InData)
```

[Разбор связанной реализации](symbols-0107.md#sym-106794)

<a id="sym-106731"></a>

## UE::Cameras::FCameraContextDataTable::SetStructViewData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 123 · prototype

```
void UE::Cameras::FCameraContextDataTable::SetStructViewData(FCameraContextDataID InID,const FStructView & InData)
```

[Разбор связанной реализации](symbols-0105.md#sym-104176)

<a id="sym-106732"></a>

## UE::Cameras::FCameraContextDataTable::SetInstancedStructData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 124 · prototype

```
void UE::Cameras::FCameraContextDataTable::SetInstancedStructData(FCameraContextDataID InID,const FInstancedStruct & InData)
```

[Разбор связанной реализации](symbols-0105.md#sym-104177)

<a id="sym-106733"></a>

## UE::Cameras::FCameraContextDataTable::SetNameArrayData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 126 · prototype

```
void UE::Cameras::FCameraContextDataTable::SetNameArrayData(FCameraContextDataID InID,TConstArrayView<FName> InData)
```

[Разбор связанной реализации](symbols-0105.md#sym-104178)

<a id="sym-106734"></a>

## UE::Cameras::FCameraContextDataTable::SetStringArrayData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 127 · prototype

```
void UE::Cameras::FCameraContextDataTable::SetStringArrayData(FCameraContextDataID InID,TConstArrayView<FString> InData)
```

[Разбор связанной реализации](symbols-0105.md#sym-104179)

<a id="sym-106735"></a>

## UE::Cameras::FCameraContextDataTable::SetEnumArrayData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 128 · prototype

```
void UE::Cameras::FCameraContextDataTable::SetEnumArrayData(FCameraContextDataID InID,const UEnum * EnumType,TConstArrayView<uint32> InData)
```

[Разбор связанной реализации](symbols-0105.md#sym-104180)

<a id="sym-106736"></a>

## UE::Cameras::FCameraContextDataTable::SetObjectArrayData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 129 · prototype

```
void UE::Cameras::FCameraContextDataTable::SetObjectArrayData(FCameraContextDataID InID,TConstArrayView<UObject * > InData)
```

[Разбор связанной реализации](symbols-0105.md#sym-104181)

<a id="sym-106737"></a>

## UE::Cameras::FCameraContextDataTable::SetClassArrayData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 130 · prototype

```
void UE::Cameras::FCameraContextDataTable::SetClassArrayData(FCameraContextDataID InID,TConstArrayView<UClass * > InData)
```

[Разбор связанной реализации](symbols-0105.md#sym-104182)

<a id="sym-106738"></a>

## UE::Cameras::FCameraContextDataTable::SetEnumArrayData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 133 · prototype

```
void UE::Cameras::FCameraContextDataTable::SetEnumArrayData(FCameraContextDataID InID,TConstArrayView<EnumType> InData)
```

[Разбор связанной реализации](symbols-0107.md#sym-106795)

<a id="sym-106739"></a>

## UE::Cameras::FCameraContextDataTable::SetStructArrayData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 136 · prototype

```
void UE::Cameras::FCameraContextDataTable::SetStructArrayData(FCameraContextDataID InID,TConstArrayView<StructType> InData)
```

[Разбор связанной реализации](symbols-0107.md#sym-106796)

<a id="sym-106740"></a>

## UE::Cameras::FCameraContextDataTable::SetStructViewArrayData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 138 · prototype

```
void UE::Cameras::FCameraContextDataTable::SetStructViewArrayData(FCameraContextDataID InID,TConstArrayView<FStructView> InData)
```

[Разбор связанной реализации](symbols-0105.md#sym-104183)

<a id="sym-106741"></a>

## UE::Cameras::FCameraContextDataTable::SetInstancedStructArrayData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 139 · prototype

```
void UE::Cameras::FCameraContextDataTable::SetInstancedStructArrayData(FCameraContextDataID InID,TConstArrayView<FInstancedStruct> InData)
```

[Разбор связанной реализации](symbols-0105.md#sym-104184)

<a id="sym-106742"></a>

## UE::Cameras::FCameraContextDataTable::OverrideAll

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 145 · prototype

```
void UE::Cameras::FCameraContextDataTable::OverrideAll(const FCameraContextDataTable & OtherTable)
```

[Разбор связанной реализации](symbols-0105.md#sym-104204)

<a id="sym-106743"></a>

## UE::Cameras::FCameraContextDataTable::OverrideKnown

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 146 · prototype

```
void UE::Cameras::FCameraContextDataTable::OverrideKnown(const FCameraContextDataTable & OtherTable)
```

[Разбор связанной реализации](symbols-0105.md#sym-104205)

<a id="sym-106744"></a>

## UE::Cameras::FCameraContextDataTable::Override

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 147 · prototype

```
void UE::Cameras::FCameraContextDataTable::Override(const FCameraContextDataTable & OtherTable,ECameraContextDataTableFilter Filter)
```

[Разбор связанной реализации](symbols-0105.md#sym-104206)

<a id="sym-106745"></a>

## UE::Cameras::FCameraContextDataTable::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 152 · prototype

```
void UE::Cameras::FCameraContextDataTable::AddReferencedObjects(FReferenceCollector & ReferenceCollector)
```

[Разбор связанной реализации](symbols-0105.md#sym-104151)

Комментарий исходника

```
Collects referenced objects.
```

<a id="sym-106746"></a>

## UE::Cameras::FCameraContextDataTable::GetData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 160 · prototype

```
UE_API const uint8 * UE::Cameras::FCameraContextDataTable::GetData(FCameraContextDataID DataID,ECameraContextDataType ExpectedDataType,const UObject * ExpectedDataTypeObject,bool bOnlyIfWritten=true) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104187)

Комментарий исходника

```
Low-level API.
```

<a id="sym-106747"></a>

## UE::Cameras::FCameraContextDataTable::TryGetData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 166 · prototype

```
UE_API const uint8 * UE::Cameras::FCameraContextDataTable::TryGetData(FCameraContextDataID DataID,ECameraContextDataType ExpectedDataType,const UObject * ExpectedDataTypeObject,bool bOnlyIfWritten=true) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104188)

<a id="sym-106748"></a>

## UE::Cameras::FCameraContextDataTable::TryGetArrayData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 172 · prototype

```
UE_API const FEntryScriptArray * UE::Cameras::FCameraContextDataTable::TryGetArrayData(FCameraContextDataID DataID,ECameraContextDataType ExpectedDataType,const UObject * ExpectedDataTypeObject,bool bOnlyIfWritten=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-106749"></a>

## UE::Cameras::FCameraContextDataTable::TryGetRawDataPtr

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 178 · prototype

```
UE_API const uint8 * UE::Cameras::FCameraContextDataTable::TryGetRawDataPtr(FCameraContextDataID DataID,ECameraContextDataType ExpectedDataType,const UObject * ExpectedDataTypeObject,bool bOnlyIfWritten=true) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104190)

<a id="sym-106750"></a>

## UE::Cameras::FCameraContextDataTable::SetData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 184 · prototype

```
UE_API void UE::Cameras::FCameraContextDataTable::SetData(FCameraContextDataID DataID,ECameraContextDataType ExpectedDataType,const UObject * ExpectedDataTypeObject,const uint8 * InRawDataPtr,bool bMarkAsWrittenThisFrame=true)
```

[Разбор связанной реализации](symbols-0105.md#sym-104191)

<a id="sym-106751"></a>

## UE::Cameras::FCameraContextDataTable::TrySetData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 191 · prototype

```
UE_API bool UE::Cameras::FCameraContextDataTable::TrySetData(FCameraContextDataID DataID,ECameraContextDataType ExpectedDataType,const UObject * ExpectedDataTypeObject,const uint8 * InRawDataPtr,bool bMarkAsWrittenThisFrame=true)
```

[Разбор связанной реализации](symbols-0105.md#sym-104192)

<a id="sym-106752"></a>

## UE::Cameras::FCameraContextDataTable::TrySetArrayDataNum

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 198 · prototype

```
UE_API bool UE::Cameras::FCameraContextDataTable::TrySetArrayDataNum(FCameraContextDataID DataID,int32 Count,bool bMarkAsWrittenThisFrame=true)
```

[Разбор связанной реализации](symbols-0105.md#sym-104193)

<a id="sym-106753"></a>

## UE::Cameras::FCameraContextDataTable::TrySetArrayData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 203 · prototype

```
UE_API bool UE::Cameras::FCameraContextDataTable::TrySetArrayData(FCameraContextDataID DataID,ECameraContextDataType ExpectedDataType,const UObject * ExpectedDataTypeObject,int32 Index,const uint8 * InRawDataPtr,bool bMarkAsWrittenThisFrame=true)
```

[Разбор связанной реализации](symbols-0105.md#sym-104194)

<a id="sym-106754"></a>

## UE::Cameras::FCameraContextDataTable::TryGetMutableRawDataPtr

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 211 · prototype

```
UE_API uint8 * UE::Cameras::FCameraContextDataTable::TryGetMutableRawDataPtr(FCameraContextDataID DataID,ECameraContextDataType ExpectedDataType,const UObject * ExpectedDataTypeObject,bool bMarkAsWrittenThisFrame=true)
```

[Разбор связанной реализации](symbols-0105.md#sym-104195)

<a id="sym-106755"></a>

## UE::Cameras::FCameraContextDataTable::IsValueWritten

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 217 · prototype

```
bool UE::Cameras::FCameraContextDataTable::IsValueWritten(FCameraContextDataID InID) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104198)

<a id="sym-106756"></a>

## UE::Cameras::FCameraContextDataTable::UnsetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 218 · prototype

```
void UE::Cameras::FCameraContextDataTable::UnsetValue(FCameraContextDataID InID)
```

[Разбор связанной реализации](symbols-0105.md#sym-104199)

<a id="sym-106757"></a>

## UE::Cameras::FCameraContextDataTable::UnsetAllValues

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 219 · prototype

```
void UE::Cameras::FCameraContextDataTable::UnsetAllValues()
```

[Разбор связанной реализации](symbols-0105.md#sym-104200)

<a id="sym-106758"></a>

## UE::Cameras::FCameraContextDataTable::IsValueWrittenThisFrame

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 221 · prototype

```
bool UE::Cameras::FCameraContextDataTable::IsValueWrittenThisFrame(FCameraContextDataID InID) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104201)

<a id="sym-106759"></a>

## UE::Cameras::FCameraContextDataTable::ClearAllWrittenThisFrameFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 222 · prototype

```
void UE::Cameras::FCameraContextDataTable::ClearAllWrittenThisFrameFlags()
```

[Разбор связанной реализации](symbols-0105.md#sym-104202)

<a id="sym-106760"></a>

## UE::Cameras::FCameraContextDataTable::AutoResetValues

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 224 · prototype

```
void UE::Cameras::FCameraContextDataTable::AutoResetValues()
```

[Разбор связанной реализации](symbols-0105.md#sym-104203)

<a id="sym-106761"></a>

## UE::Cameras::FCameraContextDataTable::FArrayEntryHelper::FArrayEntryHelper

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 252 · prototype

```
UE::Cameras::FCameraContextDataTable::FArrayEntryHelper::FArrayEntryHelper(const FEntry & Entry,uint8 * TableMemory)
```

[Разбор связанной реализации](symbols-0105.md#sym-104208)

<a id="sym-106762"></a>

## UE::Cameras::FCameraContextDataTable::FArrayEntryHelper::FArrayEntryHelper

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 253 · prototype

```
UE::Cameras::FCameraContextDataTable::FArrayEntryHelper::FArrayEntryHelper(ECameraContextDataType DataType,const UObject * DataTypeObject,uint8 * RawPtr)
```

[Разбор связанной реализации](symbols-0105.md#sym-104209)

<a id="sym-106763"></a>

## UE::Cameras::FCameraContextDataTable::FArrayEntryHelper::IsValidIndex

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 255 · prototype

```
bool UE::Cameras::FCameraContextDataTable::FArrayEntryHelper::IsValidIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104210)

<a id="sym-106764"></a>

## UE::Cameras::FCameraContextDataTable::FArrayEntryHelper::Num

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 256 · prototype

```
int32 UE::Cameras::FCameraContextDataTable::FArrayEntryHelper::Num() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104211)

<a id="sym-106765"></a>

## UE::Cameras::FCameraContextDataTable::FArrayEntryHelper::GetRawPtr

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 257 · prototype

```
uint8 * UE::Cameras::FCameraContextDataTable::FArrayEntryHelper::GetRawPtr(int32 Index)
```

[Разбор связанной реализации](symbols-0105.md#sym-104212)

<a id="sym-106766"></a>

## UE::Cameras::FCameraContextDataTable::FArrayEntryHelper::Resize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 258 · prototype

```
void UE::Cameras::FCameraContextDataTable::FArrayEntryHelper::Resize(int32 Count)
```

[Разбор связанной реализации](symbols-0105.md#sym-104213)

<a id="sym-106767"></a>

## UE::Cameras::FCameraContextDataTable::GetDataTypeAllocationInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 269 · prototype

```
bool UE::Cameras::FCameraContextDataTable::GetDataTypeAllocationInfo(ECameraContextDataType DataType,const UObject * DataTypeObject,uint32 & OutSizeOf,uint32 & OutAlignOf)
```

[Разбор связанной реализации](symbols-0105.md#sym-104156)

<a id="sym-106768"></a>

## UE::Cameras::FCameraContextDataTable::GetDataTypeAllocationInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 270 · prototype

```
bool UE::Cameras::FCameraContextDataTable::GetDataTypeAllocationInfo(ECameraContextDataType DataType,ECameraContextDataContainerType DataContainerType,const UObject * DataTypeObject,uint32 & OutSizeOf,uint32 & OutAlignOf)
```

[Разбор связанной реализации](symbols-0105.md#sym-104157)

<a id="sym-106769"></a>

## UE::Cameras::FCameraContextDataTable::ConstructDataValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 272 · prototype

```
bool UE::Cameras::FCameraContextDataTable::ConstructDataValue(ECameraContextDataType DataType,const UObject * DataTypeObject,uint8 * DataPtr)
```

[Разбор связанной реализации](symbols-0105.md#sym-104158)

<a id="sym-106770"></a>

## UE::Cameras::FCameraContextDataTable::ConstructDataValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 273 · prototype

```
bool UE::Cameras::FCameraContextDataTable::ConstructDataValue(ECameraContextDataType DataType,ECameraContextDataContainerType DataContainerType,const UObject * DataTypeObject,uint8 * DataPtr)
```

[Разбор связанной реализации](symbols-0105.md#sym-104159)

<a id="sym-106771"></a>

## UE::Cameras::FCameraContextDataTable::DestroyDataValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 274 · prototype

```
bool UE::Cameras::FCameraContextDataTable::DestroyDataValue(ECameraContextDataType DataType,const UObject * DataTypeObject,uint8 * DataPtr)
```

[Разбор связанной реализации](symbols-0105.md#sym-104160)

<a id="sym-106772"></a>

## UE::Cameras::FCameraContextDataTable::DestroyDataValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 275 · prototype

```
bool UE::Cameras::FCameraContextDataTable::DestroyDataValue(ECameraContextDataType DataType,ECameraContextDataContainerType DataContainerType,const UObject * DataTypeObject,uint8 * DataPtr)
```

[Разбор связанной реализации](symbols-0105.md#sym-104161)

<a id="sym-106773"></a>

## UE::Cameras::FCameraContextDataTable::SetDataValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 277 · prototype

```
bool UE::Cameras::FCameraContextDataTable::SetDataValue(ECameraContextDataType DataType,ECameraContextDataContainerType DataContainerType,const UObject * DataTypeObject,uint8 * DestDataPtr,const uint8 * SrcDataPtr)
```

[Разбор связанной реализации](symbols-0105.md#sym-104196)

<a id="sym-106774"></a>

## UE::Cameras::FCameraContextDataTable::SetDataValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 278 · prototype

```
bool UE::Cameras::FCameraContextDataTable::SetDataValue(ECameraContextDataType DataType,const UObject * DataTypeObject,uint8 * DestDataPtr,const uint8 * SrcDataPtr)
```

[Разбор связанной реализации](symbols-0105.md#sym-104197)

<a id="sym-106775"></a>

## UE::Cameras::FCameraContextDataTable::CreateEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 280 · prototype

```
void UE::Cameras::FCameraContextDataTable::CreateEntry(const FCameraContextDataDefinition & DataDefinition,FEntry & OutEntry)
```

[Разбор связанной реализации](symbols-0105.md#sym-104155)

<a id="sym-106776"></a>

## UE::Cameras::FCameraContextDataTable::FindEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 282 · prototype

```
const FEntry * UE::Cameras::FCameraContextDataTable::FindEntry(FCameraContextDataID InID) const
```

Реализация для этой записи пока не установлена.

<a id="sym-106777"></a>

## UE::Cameras::FCameraContextDataTable::FindEntry

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 283 · prototype

```
FEntry * UE::Cameras::FCameraContextDataTable::FindEntry(FCameraContextDataID InID)
```

[Разбор связанной реализации](symbols-0105.md#sym-104186)

<a id="sym-106778"></a>

## UE::Cameras::FCameraContextDataTable::InternalOverride

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 285 · prototype

```
void UE::Cameras::FCameraContextDataTable::InternalOverride(const FCameraContextDataTable & OtherTable,ECameraContextDataTableFilter Filter)
```

[Разбор связанной реализации](symbols-0105.md#sym-104207)

<a id="sym-106779"></a>

## UE::Cameras::FCameraContextDataTable::ReallocateBuffer

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 287 · prototype

```
void UE::Cameras::FCameraContextDataTable::ReallocateBuffer(uint32 MinRequired=0)
```

[Разбор связанной реализации](symbols-0105.md#sym-104162)

<a id="sym-106780"></a>

## UE::Cameras::FCameraContextDataTable::DestroyBuffer

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 288 · prototype

```
void UE::Cameras::FCameraContextDataTable::DestroyBuffer()
```

[Разбор связанной реализации](symbols-0105.md#sym-104163)

<a id="sym-106781"></a>

## UE::Cameras::FCameraContextDataTable::GetDataImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 291 · prototype

```
const StorageType * UE::Cameras::FCameraContextDataTable::GetDataImpl(FCameraContextDataID InID,ECameraContextDataType DataType,const UObject * DataTypeObject) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106797)

<a id="sym-106782"></a>

## UE::Cameras::FCameraContextDataTable::SetDataImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 294 · prototype

```
bool UE::Cameras::FCameraContextDataTable::SetDataImpl(FCameraContextDataID InID,ECameraContextDataType DataType,const UObject * DataTypeObject,const StorageType & InData)
```

[Разбор связанной реализации](symbols-0107.md#sym-106798)

<a id="sym-106783"></a>

## UE::Cameras::FCameraContextDataTable::GetArrayDataImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 297 · prototype

```
TConstArrayView<StorageType> UE::Cameras::FCameraContextDataTable::GetArrayDataImpl(FCameraContextDataID InID,ECameraContextDataType DataType,const UObject * DataTypeObject) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106799)

<a id="sym-106784"></a>

## UE::Cameras::FCameraContextDataTable::SetArrayDataImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 300 · prototype

```
bool UE::Cameras::FCameraContextDataTable::SetArrayDataImpl(FCameraContextDataID InID,ECameraContextDataType DataType,const UObject * DataTypeObject,TConstArrayView<StorageType> InData)
```

[Разбор связанной реализации](symbols-0107.md#sym-106800)

<a id="sym-106785"></a>

## UE::Cameras::ENUM_CLASS_FLAGS

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 320 · function

```
UE::Cameras::ENUM_CLASS_FLAGS(FCameraContextDataTable::EEntryFlags)
```

Границы Ctags · строки 320–330

```
325 Если (const uint32* Value = GetDataImpl<uint32>(InID, ECameraContextDataType::Enum, StaticEnum<EnumType>()))
327   Возвращает EnumType(*Value)
329 Возвращает EnumType()
```

<a id="sym-106786"></a>

## UE::Cameras::FCameraContextDataTable::GetStructData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 333 · function

```
const StructType & UE::Cameras::FCameraContextDataTable::GetStructData(FCameraContextDataID InID) const
```

Границы Ctags · строки 333–342

```
335 Если (const StructType* Value = GetDataImpl<StructType>(InID, ECameraContextDataType::Struct, StructType::StaticStruct()))
337   Возвращает *Value
340 Объявляет — static const StructType DefaultValue;
341 Возвращает DefaultValue
```

<a id="sym-106787"></a>

## UE::Cameras::FCameraContextDataTable::GetObjectData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 345 · function

```
ObjectClass * UE::Cameras::FCameraContextDataTable::GetObjectData(FCameraContextDataID InID) const
```

AST · строки 345–352

```
347 Если (const TObjectPtr<UObject>* Value = GetDataImpl<TObjectPtr<UObject>>(InID, ECameraContextDataType::Object, nullptr))
349   Возвращает Cast<ObjectClass>(Value->Get())
351 Возвращает nullptr
```

<a id="sym-106788"></a>

## UE::Cameras::FCameraContextDataTable::GetClassData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 355 · function

```
TSubclassOf<BaseClass> UE::Cameras::FCameraContextDataTable::GetClassData(FCameraContextDataID InID) const
```

AST · строки 355–362

```
357 Если (const TObjectPtr<UClass>* Value = GetDataImpl<TObjectPtr<UClass>>(InID, ECameraContextDataType::Class, nullptr))
359   Возвращает TSubclassOf<BaseClass>(Value->Get())
361 Возвращает nullptr
```

<a id="sym-106789"></a>

## UE::Cameras::FCameraContextDataTable::TryGetData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 365 · function

```
const ValueType * UE::Cameras::FCameraContextDataTable::TryGetData(FCameraContextDataID InID) const
```

AST · строки 365–377

```
368 Операция — static_assert(!std::is_enum_v<ValueType>, "Enum types aren't supported with this method.");
370 Объявляет — ECameraContextDataType DataType = TCameraContextDataTraits<ValueType>::GetDataType();
371 Объявляет — const UObject* DataTypeObject = TCameraContextDataTraits<ValueType>::GetDataTypeObject();
372 Если (const uint8* RawValue = TryGetData(InID, DataType, DataTypeObject))
374   Возвращает reinterpret_cast<const ValueType*>(RawValue)
376 Возвращает nullptr
```

<a id="sym-106790"></a>

## UE::Cameras::FCameraContextDataTable::TryGetArrayData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 380 · function

```
TConstArrayView<ValueType> UE::Cameras::FCameraContextDataTable::TryGetArrayData(FCameraContextDataID InID) const
```

AST · строки 380–388

```
382 Объявляет — TConstArrayView<ValueType> Values;
383 Если (TryGetArrayData(InID, Values))
385   Возвращает Values
387 Возвращает TConstArrayView<ValueType>()
```

<a id="sym-106791"></a>

## UE::Cameras::FCameraContextDataTable::TryGetArrayData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 391 · function

```
bool UE::Cameras::FCameraContextDataTable::TryGetArrayData(FCameraContextDataID InID,TConstArrayView<ValueType> & OutValues) const
```

AST · строки 391–405

```
394 Операция — static_assert(!std::is_enum_v<ValueType>, "Enum types aren't supported with this method.");
396 Объявляет — ECameraContextDataType DataType = TCameraContextDataTraits<ValueType>::GetDataType();
397 Объявляет — const UObject* DataTypeObject = TCameraContextDataTraits<ValueType>::GetDataTypeObject();
398 Если (const FEntryScriptArray* Array = TryGetArrayData(InID, DataType, DataTypeObject))
400   Объявляет — const ValueType* ArrayData = reinterpret_cast<const ValueType*>(Array->GetData());
401   Записывает в OutValues значение TConstArrayView<ValueType>(ArrayData, Array->Num())
402   Возвращает true
404 Возвращает false
```

<a id="sym-106792"></a>

## UE::Cameras::FCameraContextDataTable::TryGetArrayData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 408 · function

```
const ValueType * UE::Cameras::FCameraContextDataTable::TryGetArrayData(FCameraContextDataID InID,int32 ArrayIndex) const
```

AST · строки 408–416

```
410 Объявляет — TConstArrayView<ValueType> TypedArrayView = TryGetArrayData<ValueType>(InID);
411 Если (TypedArrayView.IsValidIndex(ArrayIndex))
413   Возвращает &TypedArrayView[ArrayIndex]
415 Возвращает nullptr
```

<a id="sym-106793"></a>

## UE::Cameras::FCameraContextDataTable::SetEnumData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 419 · function

```
void UE::Cameras::FCameraContextDataTable::SetEnumData(FCameraContextDataID InID,EnumType InData)
```

AST · строки 419–422

```
421 Вызывает SetDataImpl(InID, ECameraContextDataType::Enum, StaticEnum<EnumType>(), (uint32)InData)
```

<a id="sym-106794"></a>

## UE::Cameras::FCameraContextDataTable::SetStructData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 425 · function

```
void UE::Cameras::FCameraContextDataTable::SetStructData(FCameraContextDataID InID,const StructType & InData)
```

AST · строки 425–428

```
427 Вызывает SetDataImpl(InID, ECameraContextDataType::Struct, StructType::StaticStruct(), InData)
```

<a id="sym-106795"></a>

## UE::Cameras::FCameraContextDataTable::SetEnumArrayData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 431 · function

```
void UE::Cameras::FCameraContextDataTable::SetEnumArrayData(FCameraContextDataID InID,TConstArrayView<EnumType> InData)
```

AST · строки 431–439

```
433 Объявляет — TArray<uint32> CoercedData;
434 Перебор — for (EnumType Item : InData)
436   Вызывает CoercedData.Add((uint32)Item)
438 Вызывает SetArrayDataImpl(InID, ECameraContextDataType::Enum, StaticEnum<EnumType>(), CoercedData)
```

<a id="sym-106796"></a>

## UE::Cameras::FCameraContextDataTable::SetStructArrayData

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 442 · function

```
void UE::Cameras::FCameraContextDataTable::SetStructArrayData(FCameraContextDataID InID,TConstArrayView<StructType> InData)
```

AST · строки 442–445

```
444 Вызывает SetArrayDataImpl(InID, ECameraContextDataType::Struct, StructType::StaticStruct(), InData)
```

<a id="sym-106797"></a>

## UE::Cameras::FCameraContextDataTable::GetDataImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 448 · function

```
const StorageType * UE::Cameras::FCameraContextDataTable::GetDataImpl(FCameraContextDataID InID,ECameraContextDataType DataType,const UObject * DataTypeObject) const
```

AST · строки 448–461

```
450 Объявляет — const FEntry* Entry = FindEntry(InID);
451 Если (Entry && Entry->Type == DataType && Entry->ContainerType == ECameraContextDataContainerType::None && Entry->TypeObject == DataTypeObject && EnumHasAnyFlags(Entry->Flags, EEntryFlags::Written))
457   Объявляет — const uint8* RawData = Memory + Entry->Offset;
458   Возвращает reinterpret_cast<const StorageType*>(RawData)
460 Возвращает nullptr
```

<a id="sym-106798"></a>

## UE::Cameras::FCameraContextDataTable::SetDataImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 464 · function

```
bool UE::Cameras::FCameraContextDataTable::SetDataImpl(FCameraContextDataID InID,ECameraContextDataType DataType,const UObject * DataTypeObject,const StorageType & InData)
```

AST · строки 464–478

```
466 Объявляет — FEntry* Entry = FindEntry(InID);
467 Если (Entry && Entry->Type == DataType && Entry->ContainerType == ECameraContextDataContainerType::None && Entry->TypeObject == DataTypeObject)
472   Объявляет — uint8* RawData = Memory + Entry->Offset;
473   Записывает в *reinterpret_cast<StorageType*>(RawData) значение InData
474   Вызывает EnumAddFlags(Entry->Flags, EEntryFlags::Written | EEntryFlags::WrittenThisFrame)
475   Возвращает true
477 Возвращает false
```

<a id="sym-106799"></a>

## UE::Cameras::FCameraContextDataTable::GetArrayDataImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 481 · function

```
TConstArrayView<StorageType> UE::Cameras::FCameraContextDataTable::GetArrayDataImpl(FCameraContextDataID InID,ECameraContextDataType DataType,const UObject * DataTypeObject) const
```

AST · строки 481–495

```
483 Объявляет — const FEntry* Entry = FindEntry(InID);
484 Если (Entry && Entry->Type == DataType && Entry->ContainerType == ECameraContextDataContainerType::Array && Entry->TypeObject == DataTypeObject && EnumHasAnyFlags(Entry->Flags, EEntryFlags::Written))
490   Объявляет — FEntryScriptArray* Array = (FEntryScriptArray*)(Memory + Entry->Offset);
491   Объявляет — const StorageType* ArrayData = reinterpret_cast<const StorageType*>(Array->GetData());
492   Возвращает TConstArrayView<StorageType>(ArrayData, Array->Num())
494 Возвращает TConstArrayView<StorageType>()
```

<a id="sym-106800"></a>

## UE::Cameras::FCameraContextDataTable::SetArrayDataImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 498 · function

```
bool UE::Cameras::FCameraContextDataTable::SetArrayDataImpl(FCameraContextDataID InID,ECameraContextDataType DataType,const UObject * DataTypeObject,TConstArrayView<StorageType> InData)
```

AST · строки 498–517

```
500 Объявляет — FEntry* Entry = FindEntry(InID);
501 Если (Entry && Entry->Type == DataType && Entry->ContainerType == ECameraContextDataContainerType::Array && Entry->TypeObject == DataTypeObject)
506   Объявляет — FArrayEntryHelper Helper(*Entry, Memory);
507   Вызывает Helper.Resize(InData.Num())
508   Цикл — for (int32 Index = 0; Index < InData.Num(); ++Index)
510     Объявляет — uint8* RawData = Helper.GetRawPtr(Index);
511     Записывает в *reinterpret_cast<StorageType*>(RawData) значение InData[Index]
513   Вызывает EnumAddFlags(Entry->Flags, EEntryFlags::Written | EEntryFlags::WrittenThisFrame)
514   Возвращает true
516 Возвращает false
```

<a id="sym-106801"></a>

## UE::Cameras::TCameraContextDataTraits::GetDataType

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 520 · function

```
ECameraContextDataType UE::Cameras::TCameraContextDataTraits::GetDataType()
```

AST · строки 520–555

```
522 Если (std::is_same_v<DataType, FName>)
524   Возвращает ECameraContextDataType::Name
526 Иначе
526   Если (std::is_same_v<DataType, FString>)
528     Возвращает ECameraContextDataType::String
530   Иначе
530     Если (std::is_enum_v<DataType>)
532       Возвращает ECameraContextDataType::Enum
534     Иначе
534       Если (TPointerIsConvertibleFromTo<DataType, UClass>::Value)
536         Возвращает ECameraContextDataType::Class
538       Иначе
538         Если (TPointerIsConvertibleFromTo<DataType, UObject>::Value)
540           Возвращает ECameraContextDataType::Object
542         Иначе
542           Если (std::is_same_v<decltype(DataType::StaticStruct()), UScriptStruct*>)
544             Возвращает ECameraContextDataType::Struct
546           Иначе
553             Операция — static_assert(!sizeof(DataType*), "DataType must be FName, FString, an enum, or a UClass, UObject, or UStruct type.");
```

<a id="sym-106802"></a>

## UE::Cameras::TCameraContextDataTraits::GetDataTypeObject

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTable.h, строка 558 · function

```
const UObject * UE::Cameras::TCameraContextDataTraits::GetDataTypeObject()
```

AST · строки 558–572

```
560 Если (std::is_enum_v<DataType>)
562   Возвращает StaticEnum<DataType>()
564 Иначе
564   Если (std::is_same_v<decltype(DataType::StaticStruct()), UScriptStruct*>)
566     Возвращает DataType::StaticStruct()
568   Иначе
570     Возвращает nullptr
```

<a id="sym-106803"></a>

## FCameraContextDataDefinition::operator ==

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTableAllocationInfo.h, строка 48 · prototype

```
bool FCameraContextDataDefinition::operator ==(const FCameraContextDataDefinition & Other) const
```

Явное объявление · строки 48–48

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-106804"></a>

## FCameraContextDataTableAllocationInfo::Combine

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTableAllocationInfo.h, строка 64 · prototype

```
void FCameraContextDataTableAllocationInfo::Combine(const FCameraContextDataTableAllocationInfo & OtherInfo)
```

[Разбор связанной реализации](symbols-0105.md#sym-104215)

Комментарий исходника

```
Combines the given allocation info with this one.
```

<a id="sym-106805"></a>

## FCameraContextDataTableAllocationInfo::Contains

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTableAllocationInfo.h, строка 67 · prototype

```
bool FCameraContextDataTableAllocationInfo::Contains(const FCameraContextDataTableAllocationInfo & OtherInfo) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104216)

Комментарий исходника

```
Returns whether the given data definitions already exist in our list.
```

<a id="sym-106806"></a>

## FCameraContextDataTableAllocationInfo::operator ==

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTableAllocationInfo.h, строка 69 · prototype

```
bool FCameraContextDataTableAllocationInfo::operator ==(const FCameraContextDataTableAllocationInfo & Other) const
```

Явное объявление · строки 69–69

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-106807"></a>

## FCameraContextDataID::FCameraContextDataID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTableFwd.h, строка 58 · function

```
FCameraContextDataID::FCameraContextDataID()
```

AST · строки 58–58

```
58 Инициализирует — : Value(INVALID)
58 Пустое тело функции.
```

<a id="sym-106808"></a>

## FCameraContextDataID::GetValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTableFwd.h, строка 60 · function

```
uint32 FCameraContextDataID::GetValue() const
```

AST · строки 60–60

```
60 Возвращает Value
```

<a id="sym-106809"></a>

## FCameraContextDataID::IsValid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTableFwd.h, строка 62 · function

```
bool FCameraContextDataID::IsValid() const
```

Результат определяет оператор != для левого операнда Value и правого операнда INVALID.

AST · строки 62–62

```
62 Возвращает Value != INVALID
```

<a id="sym-106810"></a>

## FCameraContextDataID::operator bool

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTableFwd.h, строка 64 · function

```
FCameraContextDataID::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 64–64

```
64 Возвращает IsValid()
```

<a id="sym-106811"></a>

## FCameraContextDataID::FromHashValue

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTableFwd.h, строка 66 · function

```
FCameraContextDataID FCameraContextDataID::FromHashValue(uint32 InValue)
```

Возвращает результат FCameraContextDataID с аргументами InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает FCameraContextDataID(InValue)
```

<a id="sym-106812"></a>

## operator <

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTableFwd.h, строка 73 · function

```
bool operator <(FCameraContextDataID A,FCameraContextDataID B)
```

Результат определяет оператор < для левого операнда A.Value и правого операнда B.Value.

AST · строки 73–76

```
75 Возвращает A.Value < B.Value
```

<a id="sym-106813"></a>

## operator ==

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTableFwd.h, строка 78 · function

```
bool operator ==(FCameraContextDataID A,FCameraContextDataID B)
```

Результат определяет оператор == для левого операнда A.Value и правого операнда B.Value.

AST · строки 78–81

```
80 Возвращает A.Value == B.Value
```

<a id="sym-106814"></a>

## operator !=

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTableFwd.h, строка 83 · function

```
bool operator !=(FCameraContextDataID A,FCameraContextDataID B)
```

Результат определяет оператор != для левого операнда A.Value и правого операнда B.Value.

AST · строки 83–86

```
85 Возвращает A.Value != B.Value
```

<a id="sym-106815"></a>

## GetTypeHash

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTableFwd.h, строка 88 · function

```
uint32 GetTypeHash(FCameraContextDataID In)
```

AST · строки 88–91

```
90 Возвращает In.Value
```

<a id="sym-106816"></a>

## operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTableFwd.h, строка 93 · function

```
FArchive & operator <<(FArchive & Ar,FCameraContextDataID & In)
```

Границы Ctags · строки 93–97

```
95 Операция — Ar << In.Value
96 Возвращает Ar
```

<a id="sym-106817"></a>

## FCameraContextDataID::FCameraContextDataID

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraContextDataTableFwd.h, строка 101 · function

```
FCameraContextDataID::FCameraContextDataID(uint32 InValue)
```

AST · строки 101–101

```
101 Инициализирует — : Value(InValue)
101 Пустое тело функции.
```

<a id="sym-106818"></a>

## UCameraDirector::BuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirector.h, строка 56 · prototype

```
UE_API FCameraDirectorEvaluatorPtr UCameraDirector::BuildEvaluator(FCameraDirectorEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104218)

Комментарий исходника

```
Build the evaluator for this director.
```

<a id="sym-106819"></a>

## UCameraDirector::BuildCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirector.h, строка 59 · prototype

```
UE_API void UCameraDirector::BuildCameraDirector(UE::Cameras::FCameraBuildContext & BuildContext)
```

[Разбор связанной реализации](symbols-0105.md#sym-104219)

Комментарий исходника

```
Builds and validates this camera director.
```

<a id="sym-106820"></a>

## UCameraDirector::GatherRigUsageInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirector.h, строка 62 · prototype

```
UE_API void UCameraDirector::GatherRigUsageInfo(FCameraDirectorRigUsageInfo & UsageInfo) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104220)

Комментарий исходника

```
Gets the list of camera rigs used by this camera director.
```

<a id="sym-106821"></a>

## UCameraDirector::ExtendAssetRegistryTags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirector.h, строка 65 · prototype

```
UE_API void UCameraDirector::ExtendAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104221)

Комментарий исходника

```
Extend the owning camera asset's tags.
```

<a id="sym-106822"></a>

## UCameraDirector::FactoryCreateAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirector.h, строка 69 · prototype

```
UE_API void UCameraDirector::FactoryCreateAsset(const FCameraDirectorFactoryCreateParams & InParams)
```

[Разбор связанной реализации](symbols-0105.md#sym-104222)

Комментарий исходника

```
Called by the asset factories to setup new data before the editor opens.
```

<a id="sym-106823"></a>

## UCameraDirector::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirector.h, строка 75 · prototype

```
UE_API void UCameraDirector::PostLoad()
```

[Разбор связанной реализации](symbols-0105.md#sym-104217)

Комментарий исходника

```
UObject interface.
```

<a id="sym-106824"></a>

## UCameraDirector::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirector.h, строка 80 · function

```
FCameraDirectorEvaluatorPtr UCameraDirector::OnBuildEvaluator(FCameraDirectorEvaluatorBuilder & Builder) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 80–80

```
80 Возвращает nullptr
```

<a id="sym-106825"></a>

## UCameraDirector::OnBuildCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirector.h, строка 83 · function

```
void UCameraDirector::OnBuildCameraDirector(UE::Cameras::FCameraBuildContext & BuildContext)
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-106826"></a>

## UCameraDirector::OnGatherRigUsageInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirector.h, строка 86 · function

```
void UCameraDirector::OnGatherRigUsageInfo(FCameraDirectorRigUsageInfo & UsageInfo) const
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-106827"></a>

## UCameraDirector::OnExtendAssetRegistryTags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirector.h, строка 89 · function

```
void UCameraDirector::OnExtendAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-106828"></a>

## UCameraDirector::OnFactoryCreateAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirector.h, строка 93 · function

```
void UCameraDirector::OnFactoryCreateAsset(const FCameraDirectorFactoryCreateParams & InParams)
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-106829"></a>

## UE::Cameras::FCameraRigActivationDeactivationRequest::FCameraRigActivationDeactivationRequest

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 93 · function

```
UE::Cameras::FCameraRigActivationDeactivationRequest::FCameraRigActivationDeactivationRequest()
```

AST · строки 93–94

```
94 Пустое тело функции.
```

<a id="sym-106830"></a>

## UE::Cameras::FCameraRigActivationDeactivationRequest::FCameraRigActivationDeactivationRequest

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 95 · function

```
UE::Cameras::FCameraRigActivationDeactivationRequest::FCameraRigActivationDeactivationRequest(TSharedPtr<const FCameraEvaluationContext> InContext,TObjectPtr<const UCameraRigAsset> InCameraRig)
```

AST · строки 95–100

```
98 Инициализирует — : EvaluationContext(InContext) , CameraRig(InCameraRig)
100 Пустое тело функции.
```

<a id="sym-106831"></a>

## UE::Cameras::FCameraRigActivationDeactivationRequest::FCameraRigActivationDeactivationRequest

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 101 · function

```
UE::Cameras::FCameraRigActivationDeactivationRequest::FCameraRigActivationDeactivationRequest(TSharedPtr<const FCameraEvaluationContext> InContext,TObjectPtr<const UCameraRigProxyAsset> InCameraRigProxy)
```

AST · строки 101–106

```
104 Инициализирует — : EvaluationContext(InContext) , CameraRigProxy(InCameraRigProxy)
106 Пустое тело функции.
```

<a id="sym-106832"></a>

## UE::Cameras::FCameraRigActivationDeactivationRequest::IsValid

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 108 · function

```
bool UE::Cameras::FCameraRigActivationDeactivationRequest::IsValid() const
```

AST · строки 108–111

```
110 Возвращает EvaluationContext != nullptr && CameraRig != nullptr
```

<a id="sym-106833"></a>

## UE::Cameras::FCameraRigActivationDeactivationRequest::ResolveCameraRigProxyIfNeeded

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 115 · prototype

```
bool UE::Cameras::FCameraRigActivationDeactivationRequest::ResolveCameraRigProxyIfNeeded(const FCameraDirectorEvaluator * InDirectorEvaluator)
```

[Разбор связанной реализации](symbols-0105.md#sym-104223)

<a id="sym-106834"></a>

## UE::Cameras::FCameraRigActivationDeactivationRequest::ResolveCameraRigProxyIfNeeded

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 116 · prototype

```
bool UE::Cameras::FCameraRigActivationDeactivationRequest::ResolveCameraRigProxyIfNeeded(const UCameraDirector * InDirector)
```

[Разбор связанной реализации](symbols-0105.md#sym-104224)

<a id="sym-106835"></a>

## UE::Cameras::FCameraDirectorEvaluationResult::Add

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 130 · function

```
void UE::Cameras::FCameraDirectorEvaluationResult::Add(TSharedPtr<const FCameraEvaluationContext> InEvaluationContext,TObjectPtr<const UCameraRigAsset> InCameraRig)
```

Передаёт управление Requests.Add с аргументами { InEvaluationContext, InCameraRig }. Сам вызов записан как отдельная инструкция.

AST · строки 130–135

```
134 Вызывает Requests.Add({ InEvaluationContext, InCameraRig })
```

<a id="sym-106836"></a>

## UE::Cameras::FCameraDirectorEvaluationResult::Add

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 138 · function

```
void UE::Cameras::FCameraDirectorEvaluationResult::Add(TSharedPtr<const FCameraEvaluationContext> InEvaluationContext,TObjectPtr<const UCameraRigProxyAsset> InCameraRigProxy)
```

Передаёт управление Requests.Add с аргументами { InEvaluationContext, InCameraRigProxy }. Сам вызов записан как отдельная инструкция.

AST · строки 138–143

```
142 Вызывает Requests.Add({ InEvaluationContext, InCameraRigProxy })
```

<a id="sym-106837"></a>

## UE::Cameras::FCameraDirectorEvaluationResult::Add

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 146 · function

```
void UE::Cameras::FCameraDirectorEvaluationResult::Add(TSharedPtr<const FCameraEvaluationContext> InEvaluationContext,TObjectPtr<const UCameraRigAsset> InCameraRig,ECameraRigLayer Layer,int32 OrderKey)
```

AST · строки 146–155

```
152 Объявляет — FCameraRigActivationDeactivationRequest& Request = Requests.Add_GetRef({ InEvaluationContext, InCameraRig });
153 Записывает в Request.Layer значение Layer
154 Записывает в Request.OrderKey значение OrderKey
```

<a id="sym-106838"></a>

## UE::Cameras::FCameraDirectorEvaluationResult::Remove

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 158 · function

```
void UE::Cameras::FCameraDirectorEvaluationResult::Remove(TSharedPtr<const FCameraEvaluationContext> InEvaluationContext,TObjectPtr<const UCameraRigAsset> InCameraRig,ECameraRigLayer Layer)
```

AST · строки 158–166

```
163 Объявляет — FCameraRigActivationDeactivationRequest& Request = Requests.Add_GetRef({ InEvaluationContext, InCameraRig });
164 Записывает в Request.Layer значение Layer
165 Записывает в Request.RequestType значение ECameraRigActivationDeactivationRequestType::Deactivate
```

<a id="sym-106839"></a>

## UE::Cameras::FCameraDirectorEvaluationResult::Reset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 169 · function

```
void UE::Cameras::FCameraDirectorEvaluationResult::Reset()
```

Передаёт управление Requests.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 169–172

```
171 Вызывает Requests.Reset()
```

<a id="sym-106840"></a>

## UE::Cameras::FCameraDirectorEvaluatorBuilder::FCameraDirectorEvaluatorBuilder

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 180 · function

```
UE::Cameras::FCameraDirectorEvaluatorBuilder::FCameraDirectorEvaluatorBuilder(FCameraDirectorEvaluatorStorage & InStorage)
```

AST · строки 180–182

```
181 Инициализирует — : Storage(InStorage)
182 Пустое тело функции.
```

<a id="sym-106841"></a>

## UE::Cameras::FCameraDirectorEvaluatorBuilder::BuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 186 · prototype

```
EvaluatorType * UE::Cameras::FCameraDirectorEvaluatorBuilder::BuildEvaluator(ArgTypes &&...InArgs)
```

[Разбор связанной реализации](symbols-0107.md#sym-106869)

Комментарий исходника

```
Builds a director evaluator of the given type.
```

<a id="sym-106842"></a>

## UE::Cameras::FCameraDirectorEvaluatorStorage::GetEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 201 · function

```
FCameraDirectorEvaluator * UE::Cameras::FCameraDirectorEvaluatorStorage::GetEvaluator() const
```

Возвращает результат Evaluator.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–201

```
201 Возвращает Evaluator.Get()
```

<a id="sym-106843"></a>

## UE::Cameras::FCameraDirectorEvaluatorStorage::BuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 204 · prototype

```
EvaluatorType * UE::Cameras::FCameraDirectorEvaluatorStorage::BuildEvaluator(ArgTypes &&...InArgs)
```

[Разбор связанной реализации](symbols-0107.md#sym-106870)

<a id="sym-106844"></a>

## UE::Cameras::FCameraDirectorEvaluatorStorage::DestroyEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 206 · prototype

```
void UE::Cameras::FCameraDirectorEvaluatorStorage::DestroyEvaluator()
```

[Разбор связанной реализации](symbols-0105.md#sym-104225)

<a id="sym-106845"></a>

## UE::Cameras::FCameraDirectorEvaluator::FCameraDirectorEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 224 · prototype

```
UE::Cameras::FCameraDirectorEvaluator::FCameraDirectorEvaluator()
```

Реализация для этой записи пока не установлена.

<a id="sym-106846"></a>

## UE::Cameras::FCameraDirectorEvaluator::~FCameraDirectorEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 225 · prototype

```
UE::Cameras::FCameraDirectorEvaluator::~FCameraDirectorEvaluator()
```

Явное объявление · строки 225–225

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-106847"></a>

## UE::Cameras::FCameraDirectorEvaluator::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 228 · prototype

```
void UE::Cameras::FCameraDirectorEvaluator::Initialize(const FCameraDirectorInitializeParams & Params)
```

[Разбор связанной реализации](symbols-0105.md#sym-104228)

Комментарий исходника

```
Initializes a camera director evalutor.
```

<a id="sym-106848"></a>

## UE::Cameras::FCameraDirectorEvaluator::Activate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 231 · prototype

```
void UE::Cameras::FCameraDirectorEvaluator::Activate(const FCameraDirectorActivateParams & Params,FCameraDirectorEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104229)

Комментарий исходника

```
Activates the camera director evaluator.
```

<a id="sym-106849"></a>

## UE::Cameras::FCameraDirectorEvaluator::Deactivate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 234 · prototype

```
void UE::Cameras::FCameraDirectorEvaluator::Deactivate(const FCameraDirectorDeactivateParams & Params,FCameraDirectorEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104230)

Комментарий исходника

```
Deactivates the camera director evaluator.
```

<a id="sym-106850"></a>

## UE::Cameras::FCameraDirectorEvaluator::GetCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 237 · function

```
const UCameraDirector * UE::Cameras::FCameraDirectorEvaluator::GetCameraDirector() const
```

AST · строки 237–237

```
237 Возвращает PrivateCameraDirector
```

<a id="sym-106851"></a>

## UE::Cameras::FCameraDirectorEvaluator::GetCameraDirectorAs

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 241 · function

```
const CameraDirectorType * UE::Cameras::FCameraDirectorEvaluator::GetCameraDirectorAs() const
```

AST · строки 241–244

```
243 Возвращает Cast<CameraDirectorType>(PrivateCameraDirector)
```

<a id="sym-106852"></a>

## UE::Cameras::FCameraDirectorEvaluator::GetEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 247 · function

```
TSharedPtr<FCameraEvaluationContext> UE::Cameras::FCameraDirectorEvaluator::GetEvaluationContext() const
```

Возвращает результат WeakOwnerContext.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–247

```
247 Возвращает WeakOwnerContext.Pin()
```

<a id="sym-106853"></a>

## UE::Cameras::FCameraDirectorEvaluator::Run

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 252 · prototype

```
void UE::Cameras::FCameraDirectorEvaluator::Run(const FCameraDirectorEvaluationParams & Params,FCameraDirectorEvaluationResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104231)

Комментарий исходника

```
Runs the camera director to determine what camera rig(s) should be active this frame.
```

<a id="sym-106854"></a>

## UE::Cameras::FCameraDirectorEvaluator::OverrideNextActivationTransition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 255 · prototype

```
void UE::Cameras::FCameraDirectorEvaluator::OverrideNextActivationTransition(const UCameraRigTransition * TransitionOverride)
```

[Разбор связанной реализации](symbols-0105.md#sym-104234)

Комментарий исходника

```
Request that the next camera rig activation use the provided transition.
```

<a id="sym-106855"></a>

## UE::Cameras::FCameraDirectorEvaluator::ForceNextActivation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 258 · prototype

```
void UE::Cameras::FCameraDirectorEvaluator::ForceNextActivation()
```

[Разбор связанной реализации](symbols-0105.md#sym-104235)

Комментарий исходника

```
Request that the next camera rig activation be forced.
```

<a id="sym-106856"></a>

## UE::Cameras::FCameraDirectorEvaluator::AddChildEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 263 · prototype

```
bool UE::Cameras::FCameraDirectorEvaluator::AddChildEvaluationContext(TSharedRef<FCameraEvaluationContext> InContext)
```

[Разбор связанной реализации](symbols-0105.md#sym-104236)

Комментарий исходника

```
Add a child context to this camera director.
```

<a id="sym-106857"></a>

## UE::Cameras::FCameraDirectorEvaluator::RemoveChildEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 266 · prototype

```
bool UE::Cameras::FCameraDirectorEvaluator::RemoveChildEvaluationContext(TSharedRef<FCameraEvaluationContext> InContext)
```

[Разбор связанной реализации](symbols-0105.md#sym-104237)

Комментарий исходника

```
Remove the given child context from this camera director.
```

<a id="sym-106858"></a>

## UE::Cameras::FCameraDirectorEvaluator::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 269 · prototype

```
void UE::Cameras::FCameraDirectorEvaluator::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0105.md#sym-104238)

Комментарий исходника

```
Garbage collection pass.
```

<a id="sym-106859"></a>

## UE::Cameras::FCameraDirectorEvaluator::SetPrivateCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 275 · prototype

```
void UE::Cameras::FCameraDirectorEvaluator::SetPrivateCameraDirector(const UCameraDirector * InCameraDirector)
```

[Разбор связанной реализации](symbols-0105.md#sym-104227)

<a id="sym-106860"></a>

## UE::Cameras::FCameraDirectorEvaluator::FindCameraRigByProxy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 277 · prototype

```
const UCameraRigAsset * UE::Cameras::FCameraDirectorEvaluator::FindCameraRigByProxy(const UCameraRigProxyAsset * InProxy) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104232)

<a id="sym-106861"></a>

## UE::Cameras::FCameraDirectorEvaluator::OnEndCameraSystemUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 279 · prototype

```
void UE::Cameras::FCameraDirectorEvaluator::OnEndCameraSystemUpdate()
```

[Разбор связанной реализации](symbols-0105.md#sym-104233)

<a id="sym-106862"></a>

## UE::Cameras::FCameraDirectorEvaluator::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 310 · function

```
void UE::Cameras::FCameraDirectorEvaluator::OnInitialize(const FCameraDirectorInitializeParams & Params)
```

AST · строки 310–310

```
310 Пустое тело функции.
```

<a id="sym-106863"></a>

## UE::Cameras::FCameraDirectorEvaluator::OnActivate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 313 · function

```
void UE::Cameras::FCameraDirectorEvaluator::OnActivate(const FCameraDirectorActivateParams & Params,FCameraDirectorEvaluationResult & OutResult)
```

AST · строки 313–313

```
313 Пустое тело функции.
```

<a id="sym-106864"></a>

## UE::Cameras::FCameraDirectorEvaluator::OnDeactivate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 316 · function

```
void UE::Cameras::FCameraDirectorEvaluator::OnDeactivate(const FCameraDirectorDeactivateParams & Params,FCameraDirectorEvaluationResult & OutResult)
```

AST · строки 316–316

```
316 Пустое тело функции.
```

<a id="sym-106865"></a>

## UE::Cameras::FCameraDirectorEvaluator::OnRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 319 · function

```
void UE::Cameras::FCameraDirectorEvaluator::OnRun(const FCameraDirectorEvaluationParams & Params,FCameraDirectorEvaluationResult & OutResult)
```

AST · строки 319–319

```
319 Пустое тело функции.
```

<a id="sym-106866"></a>

## UE::Cameras::FCameraDirectorEvaluator::OnAddChildEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 322 · function

```
void UE::Cameras::FCameraDirectorEvaluator::OnAddChildEvaluationContext(const FChildContextManulationParams & Params,FChildContextManulationResult & Result)
```

AST · строки 322–322

```
322 Пустое тело функции.
```

<a id="sym-106867"></a>

## UE::Cameras::FCameraDirectorEvaluator::OnRemoveChildEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 325 · function

```
void UE::Cameras::FCameraDirectorEvaluator::OnRemoveChildEvaluationContext(const FChildContextManulationParams & Params,FChildContextManulationResult & Result)
```

AST · строки 325–325

```
325 Пустое тело функции.
```

<a id="sym-106868"></a>

## UE::Cameras::FCameraDirectorEvaluator::OnAddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 328 · function

```
void UE::Cameras::FCameraDirectorEvaluator::OnAddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 328–328

```
328 Пустое тело функции.
```

<a id="sym-106869"></a>

## UE::Cameras::FCameraDirectorEvaluatorBuilder::BuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 349 · function

```
EvaluatorType * UE::Cameras::FCameraDirectorEvaluatorBuilder::BuildEvaluator(ArgTypes &&...InArgs)
```

AST · строки 349–352

```
351 Возвращает Storage.BuildEvaluator<EvaluatorType>(Forward<ArgTypes>(InArgs)...)
```

<a id="sym-106870"></a>

## UE::Cameras::FCameraDirectorEvaluatorStorage::BuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraDirectorEvaluator.h, строка 355 · function

```
EvaluatorType * UE::Cameras::FCameraDirectorEvaluatorStorage::BuildEvaluator(ArgTypes &&...InArgs)
```

AST · строки 355–361

```
358 Вызывает ensure(Evaluator == nullptr)
359 Записывает в Evaluator значение MakeShared<EvaluatorType>(Forward<ArgTypes>(InArgs)...)
360 Возвращает Evaluator->CastThisChecked<EvaluatorType>()
```

<a id="sym-106871"></a>

## UE::Cameras::FCameraEvaluationContext::FCameraEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 74 · prototype

```
UE::Cameras::FCameraEvaluationContext::FCameraEvaluationContext()
```

Комментарий исходника

```
Constructs an evaluation context.
```

<a id="sym-106872"></a>

## UE::Cameras::FCameraEvaluationContext::FCameraEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 76 · prototype

```
UE::Cameras::FCameraEvaluationContext::FCameraEvaluationContext(const FCameraEvaluationContextInitializeParams & Params)
```

[Разбор связанной реализации](symbols-0105.md#sym-104246)

Комментарий исходника

```
Constructs an evaluation context.
```

<a id="sym-106873"></a>

## UE::Cameras::FCameraEvaluationContext::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 79 · prototype

```
void UE::Cameras::FCameraEvaluationContext::Initialize(const FCameraEvaluationContextInitializeParams & Params)
```

[Разбор связанной реализации](symbols-0105.md#sym-104247)

Комментарий исходника

```
Initializes the evaluation context, if it was created with the default constructor.
```

<a id="sym-106874"></a>

## UE::Cameras::FCameraEvaluationContext::~FCameraEvaluationContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 82 · prototype

```
UE::Cameras::FCameraEvaluationContext::~FCameraEvaluationContext()
```

[Разбор связанной реализации](symbols-0105.md#sym-104248)

Комментарий исходника

```
Destroys this evaluation context.
```

<a id="sym-106875"></a>

## UE::Cameras::FCameraEvaluationContext::GetOwner

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 85 · function

```
UObject * UE::Cameras::FCameraEvaluationContext::GetOwner() const
```

Возвращает результат WeakOwner.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает WeakOwner.Get()
```

<a id="sym-106876"></a>

## UE::Cameras::FCameraEvaluationContext::GetWorld

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 91 · prototype

```
UWorld * UE::Cameras::FCameraEvaluationContext::GetWorld() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104249)

Комментарий исходника

```
Gets the world in which this evaluation context runs. 
This is the owner's world.
```

<a id="sym-106877"></a>

## UE::Cameras::FCameraEvaluationContext::GetPlayerController

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 97 · function

```
APlayerController * UE::Cameras::FCameraEvaluationContext::GetPlayerController() const
```

Возвращает результат WeakPlayerController.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает WeakPlayerController.Get()
```

<a id="sym-106878"></a>

## UE::Cameras::FCameraEvaluationContext::GetCameraAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 100 · function

```
const UCameraAsset * UE::Cameras::FCameraEvaluationContext::GetCameraAsset() const
```

AST · строки 100–100

```
100 Возвращает CameraAsset
```

<a id="sym-106879"></a>

## UE::Cameras::FCameraEvaluationContext::GetInitialResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 103 · function

```
const FCameraNodeEvaluationResult & UE::Cameras::FCameraEvaluationContext::GetInitialResult() const
```

Границы Ctags · строки 103–103

```
103 Возвращает InitialResult
```

<a id="sym-106880"></a>

## UE::Cameras::FCameraEvaluationContext::GetInitialResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 106 · function

```
FCameraNodeEvaluationResult & UE::Cameras::FCameraEvaluationContext::GetInitialResult()
```

Границы Ctags · строки 106–106

```
106 Возвращает InitialResult
```

<a id="sym-106881"></a>

## UE::Cameras::FCameraEvaluationContext::GetDirectorEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 109 · function

```
FCameraDirectorEvaluator * UE::Cameras::FCameraEvaluationContext::GetDirectorEvaluator() const
```

AST · строки 109–109

```
109 Возвращает DirectorEvaluator
```

<a id="sym-106882"></a>

## UE::Cameras::FCameraEvaluationContext::GetParentContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 112 · function

```
TSharedPtr<const FCameraEvaluationContext> UE::Cameras::FCameraEvaluationContext::GetParentContext() const
```

Возвращает результат WeakParent.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает WeakParent.Pin()
```

<a id="sym-106883"></a>

## UE::Cameras::FCameraEvaluationContext::GetParentContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 115 · function

```
TSharedPtr<FCameraEvaluationContext> UE::Cameras::FCameraEvaluationContext::GetParentContext()
```

Возвращает результат WeakParent.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает WeakParent.Pin()
```

<a id="sym-106884"></a>

## UE::Cameras::FCameraEvaluationContext::GetChildrenContexts

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 118 · function

```
TArrayView<const TSharedPtr<FCameraEvaluationContext>> UE::Cameras::FCameraEvaluationContext::GetChildrenContexts() const
```

AST · строки 118–118

```
118 Возвращает ChildrenContexts
```

<a id="sym-106885"></a>

## UE::Cameras::FCameraEvaluationContext::GetViewportSize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 121 · prototype

```
FIntPoint UE::Cameras::FCameraEvaluationContext::GetViewportSize() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104250)

Комментарий исходника

```
Gets the size of the viewport that cameras inside the context are being viewed through.
```

<a id="sym-106886"></a>

## UE::Cameras::FCameraEvaluationContext::GetConditionalResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 126 · function

```
const FCameraNodeEvaluationResult * UE::Cameras::FCameraEvaluationContext::GetConditionalResult(ECameraEvaluationDataCondition Condition) const
```

Возвращает результат ConditionalResults.Find с аргументами Condition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает ConditionalResults.Find(Condition)
```

<a id="sym-106887"></a>

## UE::Cameras::FCameraEvaluationContext::GetConditionalResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 129 · function

```
FCameraNodeEvaluationResult * UE::Cameras::FCameraEvaluationContext::GetConditionalResult(ECameraEvaluationDataCondition Condition)
```

Возвращает результат ConditionalResults.Find с аргументами Condition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает ConditionalResults.Find(Condition)
```

<a id="sym-106888"></a>

## UE::Cameras::FCameraEvaluationContext::GetOrAddConditionalResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 132 · prototype

```
FCameraNodeEvaluationResult & UE::Cameras::FCameraEvaluationContext::GetOrAddConditionalResult(ECameraEvaluationDataCondition Condition)
```

[Разбор связанной реализации](symbols-0105.md#sym-104256)

Комментарий исходника

```
Gets or adds an evaluation result that will be conditionally overlaid on some camera rigs in this context.
```

<a id="sym-106889"></a>

## UE::Cameras::FCameraEvaluationContext::Activate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 140 · prototype

```
void UE::Cameras::FCameraEvaluationContext::Activate(const FCameraEvaluationContextActivateParams & Params)
```

[Разбор связанной реализации](symbols-0105.md#sym-104257)

Комментарий исходника

```
Activates this evaluation context.
This will create the camera director evaluator if necessary.
```

<a id="sym-106890"></a>

## UE::Cameras::FCameraEvaluationContext::Deactivate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 145 · prototype

```
void UE::Cameras::FCameraEvaluationContext::Deactivate(const FCameraEvaluationContextDeactivateParams & Params)
```

[Разбор связанной реализации](symbols-0105.md#sym-104258)

Комментарий исходника

```
Deactivates this evaluation context.
```

<a id="sym-106891"></a>

## UE::Cameras::FCameraEvaluationContext::IsActive

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 148 · function

```
bool UE::Cameras::FCameraEvaluationContext::IsActive() const
```

AST · строки 148–148

```
148 Возвращает bActivated
```

<a id="sym-106892"></a>

## UE::Cameras::FCameraEvaluationContext::GetCameraSystemEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 154 · prototype

```
TSharedPtr<FCameraSystemEvaluator> UE::Cameras::FCameraEvaluationContext::GetCameraSystemEvaluator() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104260)

Комментарий исходника

```
Returns the camera system for which this context was activated, or null if this
context is currently not active.
```

<a id="sym-106893"></a>

## UE::Cameras::FCameraEvaluationContext::AddChildContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 159 · prototype

```
bool UE::Cameras::FCameraEvaluationContext::AddChildContext(TSharedRef<FCameraEvaluationContext> ChildContext)
```

[Разбор связанной реализации](symbols-0105.md#sym-104261)

Комментарий исходника

```
Adds a child context.
```

<a id="sym-106894"></a>

## UE::Cameras::FCameraEvaluationContext::RemoveChildContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 162 · prototype

```
bool UE::Cameras::FCameraEvaluationContext::RemoveChildContext(TSharedRef<FCameraEvaluationContext> ChildContext)
```

[Разбор связанной реализации](symbols-0105.md#sym-104262)

Комментарий исходника

```
Removes a child context.
```

<a id="sym-106895"></a>

## UE::Cameras::FCameraEvaluationContext::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 167 · prototype

```
void UE::Cameras::FCameraEvaluationContext::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0105.md#sym-104251)

Комментарий исходника

```
Internal API.
```

<a id="sym-106896"></a>

## UE::Cameras::FCameraEvaluationContext::OnEndCameraSystemUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 169 · prototype

```
void UE::Cameras::FCameraEvaluationContext::OnEndCameraSystemUpdate()
```

[Разбор связанной реализации](symbols-0105.md#sym-104252)

<a id="sym-106897"></a>

## UE::Cameras::FCameraEvaluationContext::RegisterChildContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 171 · prototype

```
bool UE::Cameras::FCameraEvaluationContext::RegisterChildContext(TSharedRef<FCameraEvaluationContext> ChildContext)
```

[Разбор связанной реализации](symbols-0105.md#sym-104263)

<a id="sym-106898"></a>

## UE::Cameras::FCameraEvaluationContext::UnregisterChildContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 172 · prototype

```
bool UE::Cameras::FCameraEvaluationContext::UnregisterChildContext(TSharedRef<FCameraEvaluationContext> ChildContext)
```

[Разбор связанной реализации](symbols-0105.md#sym-104264)

<a id="sym-106899"></a>

## UE::Cameras::FCameraEvaluationContext::SetEditorPreviewCameraRigIndex

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 175 · prototype

```
void UE::Cameras::FCameraEvaluationContext::SetEditorPreviewCameraRigIndex(int32 Index)
```

[Разбор связанной реализации](symbols-0105.md#sym-104255)

<a id="sym-106900"></a>

## UE::Cameras::FCameraEvaluationContext::OnActivate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 180 · function

```
void UE::Cameras::FCameraEvaluationContext::OnActivate(const FCameraEvaluationContextActivateParams & Params)
```

AST · строки 180–180

```
180 Пустое тело функции.
```

<a id="sym-106901"></a>

## UE::Cameras::FCameraEvaluationContext::OnDeactivate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 181 · function

```
void UE::Cameras::FCameraEvaluationContext::OnDeactivate(const FCameraEvaluationContextDeactivateParams & Params)
```

AST · строки 181–181

```
181 Пустое тело функции.
```

<a id="sym-106902"></a>

## UE::Cameras::FCameraEvaluationContext::OnAddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 182 · function

```
void UE::Cameras::FCameraEvaluationContext::OnAddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 182–182

```
182 Пустое тело функции.
```

<a id="sym-106903"></a>

## UE::Cameras::FCameraEvaluationContext::GetPrivateCameraSystemEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 184 · function

```
FCameraSystemEvaluator * UE::Cameras::FCameraEvaluationContext::GetPrivateCameraSystemEvaluator() const
```

AST · строки 184–184

```
184 Возвращает CameraSystemEvaluator
```

<a id="sym-106904"></a>

## UE::Cameras::FCameraEvaluationContext::AutoCreateDirectorEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 186 · prototype

```
void UE::Cameras::FCameraEvaluationContext::AutoCreateDirectorEvaluator()
```

[Разбор связанной реализации](symbols-0105.md#sym-104253)

<a id="sym-106905"></a>

## UE::Cameras::FCameraEvaluationContext::AutoCreateEditorPreviewDirectorEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 189 · prototype

```
void UE::Cameras::FCameraEvaluationContext::AutoCreateEditorPreviewDirectorEvaluator(const FCameraEvaluationContextActivateParams & Params)
```

[Разбор связанной реализации](symbols-0105.md#sym-104254)

<a id="sym-106906"></a>

## UE::Cameras::FCameraEvaluationContext::ExecuteSetupAndTeardownRequests

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContext.h, строка 194 · prototype

```
void UE::Cameras::FCameraEvaluationContext::ExecuteSetupAndTeardownRequests(FCameraDirectorEvaluationResult & DirectorResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104259)

<a id="sym-106907"></a>

## UE::Cameras::FCameraEvaluationContextStack::~FCameraEvaluationContextStack

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContextStack.h, строка 27 · prototype

```
UE::Cameras::FCameraEvaluationContextStack::~FCameraEvaluationContextStack()
```

[Разбор связанной реализации](symbols-0105.md#sym-104265)

<a id="sym-106908"></a>

## UE::Cameras::FCameraEvaluationContextStack::GetActiveContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContextStack.h, строка 32 · prototype

```
TSharedPtr<FCameraEvaluationContext> UE::Cameras::FCameraEvaluationContextStack::GetActiveContext() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104266)

Комментарий исходника

```
Gets the active (top) context.
```

<a id="sym-106909"></a>

## UE::Cameras::FCameraEvaluationContextStack::HasContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContextStack.h, строка 35 · prototype

```
bool UE::Cameras::FCameraEvaluationContextStack::HasContext(TSharedRef<FCameraEvaluationContext> Context) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104267)

Комментарий исходника

```
Returns whether the given context exists in the stack.
```

<a id="sym-106910"></a>

## UE::Cameras::FCameraEvaluationContextStack::PushContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContextStack.h, строка 38 · prototype

```
void UE::Cameras::FCameraEvaluationContextStack::PushContext(TSharedRef<FCameraEvaluationContext> Context)
```

[Разбор связанной реализации](symbols-0105.md#sym-104268)

Комментарий исходника

```
Push a new context on the stack and instantiate its director.
```

<a id="sym-106911"></a>

## UE::Cameras::FCameraEvaluationContextStack::AddChildContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContextStack.h, строка 48 · prototype

```
bool UE::Cameras::FCameraEvaluationContextStack::AddChildContext(TSharedRef<FCameraEvaluationContext> Context,TSharedPtr<FCameraEvaluationContext> ParentContext=nullptr)
```

[Разбор связанной реализации](symbols-0105.md#sym-104270)

Комментарий исходника

```
Tries to add a context inside the given context. This will query the active context's
director in order to find an "available spot" for the child context.

@param Context  The new context to activate.
@param ParentContext  The parent context to activate inside of, or the active context (if any) if null.
@return Whether the child context was acccepted.
```

<a id="sym-106912"></a>

## UE::Cameras::FCameraEvaluationContextStack::RemoveContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContextStack.h, строка 51 · prototype

```
bool UE::Cameras::FCameraEvaluationContextStack::RemoveContext(TSharedRef<FCameraEvaluationContext> Context)
```

[Разбор связанной реализации](symbols-0105.md#sym-104272)

Комментарий исходника

```
Remove an existing context from the stack.
```

<a id="sym-106913"></a>

## UE::Cameras::FCameraEvaluationContextStack::RemoveContextsOwnedBy

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContextStack.h, строка 54 · prototype

```
bool UE::Cameras::FCameraEvaluationContextStack::RemoveContextsOwnedBy(UObject * ContextOwner,bool bAlsoRemoveInnerOwners=false)
```

[Разбор связанной реализации](symbols-0105.md#sym-104273)

Комментарий исходника

```
Remove contexts owned by the given object.
```

<a id="sym-106914"></a>

## UE::Cameras::FCameraEvaluationContextStack::PopContext

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContextStack.h, строка 57 · prototype

```
void UE::Cameras::FCameraEvaluationContextStack::PopContext()
```

[Разбор связанной реализации](symbols-0105.md#sym-104274)

Комментарий исходника

```
Pop the active (top) context.
```

<a id="sym-106915"></a>

## UE::Cameras::FCameraEvaluationContextStack::NumContexts

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContextStack.h, строка 60 · function

```
int32 UE::Cameras::FCameraEvaluationContextStack::NumContexts() const
```

Возвращает результат Entries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает Entries.Num()
```

<a id="sym-106916"></a>

## UE::Cameras::FCameraEvaluationContextStack::GetAllContexts

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContextStack.h, строка 63 · prototype

```
void UE::Cameras::FCameraEvaluationContextStack::GetAllContexts(TArray<TSharedPtr<FCameraEvaluationContext>> & OutContexts) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104275)

Комментарий исходника

```
Gets all the contexts in the stack, from bottom to top.
```

<a id="sym-106917"></a>

## UE::Cameras::FCameraEvaluationContextStack::FindContextByOwner

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContextStack.h, строка 66 · prototype

```
TSharedPtr<FCameraEvaluationContext> UE::Cameras::FCameraEvaluationContextStack::FindContextByOwner(const UObject * InOwner) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104276)

Комментарий исходника

```
Finds a context owned by the given object, if any.
```

<a id="sym-106918"></a>

## UE::Cameras::FCameraEvaluationContextStack::FindContextByPredicate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContextStack.h, строка 74 · prototype

```
TSharedPtr<FCameraEvaluationContext> UE::Cameras::FCameraEvaluationContextStack::FindContextByPredicate(Predicate Pred) const
```

[Разбор связанной реализации](symbols-0107.md#sym-106924)

Комментарий исходника

```
Finds a context that fulfills the given predicate.

The predicate function must have the signature: (TSharedRef<FCameraEvaluationContext>) -> bool
```

<a id="sym-106919"></a>

## UE::Cameras::FCameraEvaluationContextStack::Reset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContextStack.h, строка 77 · prototype

```
void UE::Cameras::FCameraEvaluationContextStack::Reset()
```

[Разбор связанной реализации](symbols-0105.md#sym-104277)

Комментарий исходника

```
Empties the stack of all contexts.
```

<a id="sym-106920"></a>

## UE::Cameras::FCameraEvaluationContextStack::OnStackChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContextStack.h, строка 80 · function

```
FSimpleMulticastDelegate & UE::Cameras::FCameraEvaluationContextStack::OnStackChanged()
```

Границы Ctags · строки 80–80

```
80 Возвращает OnStackChangedEvent
```

<a id="sym-106921"></a>

## UE::Cameras::FCameraEvaluationContextStack::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContextStack.h, строка 85 · prototype

```
void UE::Cameras::FCameraEvaluationContextStack::Initialize(FCameraSystemEvaluator & InEvaluator)
```

[Разбор связанной реализации](symbols-0105.md#sym-104278)

Комментарий исходника

```
Internal API
```

<a id="sym-106922"></a>

## UE::Cameras::FCameraEvaluationContextStack::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContextStack.h, строка 86 · prototype

```
void UE::Cameras::FCameraEvaluationContextStack::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0105.md#sym-104279)

<a id="sym-106923"></a>

## UE::Cameras::FCameraEvaluationContextStack::OnEndCameraSystemUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContextStack.h, строка 87 · prototype

```
void UE::Cameras::FCameraEvaluationContextStack::OnEndCameraSystemUpdate()
```

[Разбор связанной реализации](symbols-0105.md#sym-104280)

<a id="sym-106924"></a>

## UE::Cameras::FCameraEvaluationContextStack::FindContextByPredicate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationContextStack.h, строка 111 · function

```
TSharedPtr<FCameraEvaluationContext> UE::Cameras::FCameraEvaluationContextStack::FindContextByPredicate(Predicate Pred) const
```

AST · строки 111–124

```
113 Перебор — for (const FContextEntry& Entry : Entries)
115   Если (TSharedPtr<FCameraEvaluationContext> Context = Entry.WeakContext.Pin())
117     Если (::Invoke(Pred, Context.ToSharedRef()))
119       Возвращает Context
123 Возвращает TSharedPtr<FCameraEvaluationContext>()
```

<a id="sym-106925"></a>

## UE::Cameras::ENUM_CLASS_FLAGS

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationService.h, строка 31 · prototype

```
UE::Cameras::ENUM_CLASS_FLAGS(ECameraEvaluationServiceFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-106926"></a>

## UE::Cameras::FCameraEvaluationServiceUpdateResult::FCameraEvaluationServiceUpdateResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationService.h, строка 56 · function

```
UE::Cameras::FCameraEvaluationServiceUpdateResult::FCameraEvaluationServiceUpdateResult(FCameraNodeEvaluationResult & InEvaluationResult)
```

AST · строки 56–58

```
57 Инициализирует — : EvaluationResult(InEvaluationResult)
58 Пустое тело функции.
```

<a id="sym-106927"></a>

## UE::Cameras::FCameraEvaluationService::FCameraEvaluationService

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationService.h, строка 75 · prototype

```
UE::Cameras::FCameraEvaluationService::FCameraEvaluationService()
```

Реализация для этой записи пока не установлена.

<a id="sym-106928"></a>

## UE::Cameras::FCameraEvaluationService::~FCameraEvaluationService

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationService.h, строка 77 · prototype

```
UE::Cameras::FCameraEvaluationService::~FCameraEvaluationService()
```

[Разбор связанной реализации](symbols-0105.md#sym-104282)

<a id="sym-106929"></a>

## UE::Cameras::FCameraEvaluationService::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationService.h, строка 82 · prototype

```
void UE::Cameras::FCameraEvaluationService::Initialize(const FCameraEvaluationServiceInitializeParams & Params)
```

[Разбор связанной реализации](symbols-0105.md#sym-104283)

Комментарий исходника

```
Initializes the evaluation service.
```

<a id="sym-106930"></a>

## UE::Cameras::FCameraEvaluationService::PreUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationService.h, строка 84 · prototype

```
void UE::Cameras::FCameraEvaluationService::PreUpdate(const FCameraEvaluationServiceUpdateParams & Params,FCameraEvaluationServiceUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104284)

Комментарий исходника

```
Runs at the start of the camera system update.
```

<a id="sym-106931"></a>

## UE::Cameras::FCameraEvaluationService::PostCameraDirectorUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationService.h, строка 86 · prototype

```
void UE::Cameras::FCameraEvaluationService::PostCameraDirectorUpdate(const FCameraEvaluationServiceUpdateParams & Params,FCameraEvaluationServiceUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104285)

Комментарий исходника

```
Runs after the camera director update.
```

<a id="sym-106932"></a>

## UE::Cameras::FCameraEvaluationService::PostUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationService.h, строка 88 · prototype

```
void UE::Cameras::FCameraEvaluationService::PostUpdate(const FCameraEvaluationServiceUpdateParams & Params,FCameraEvaluationServiceUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104286)

Комментарий исходника

```
Runs at the end of the camera system update.
```

<a id="sym-106933"></a>

## UE::Cameras::FCameraEvaluationService::Teardown

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationService.h, строка 90 · prototype

```
void UE::Cameras::FCameraEvaluationService::Teardown(const FCameraEvaluationServiceTeardownParams & Params)
```

[Разбор связанной реализации](symbols-0105.md#sym-104287)

Комментарий исходника

```
Tears down the evaluation service.
```

<a id="sym-106934"></a>

## UE::Cameras::FCameraEvaluationService::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationService.h, строка 93 · prototype

```
void UE::Cameras::FCameraEvaluationService::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0105.md#sym-104289)

Комментарий исходника

```
Collect referenced UObjects.
```

<a id="sym-106935"></a>

## UE::Cameras::FCameraEvaluationService::BuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationService.h, строка 97 · prototype

```
void UE::Cameras::FCameraEvaluationService::BuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

[Разбор связанной реализации](symbols-0105.md#sym-104292)

Комментарий исходника

```
Called to create debug blocks for this node evaluator.
```

<a id="sym-106936"></a>

## UE::Cameras::FCameraEvaluationService::GetEvaluationServiceFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationService.h, строка 104 · function

```
ECameraEvaluationServiceFlags UE::Cameras::FCameraEvaluationService::GetEvaluationServiceFlags() const
```

AST · строки 104–104

```
104 Возвращает PrivateFlags
```

<a id="sym-106937"></a>

## UE::Cameras::FCameraEvaluationService::HasAllEvaluationServiceFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationService.h, строка 105 · prototype

```
bool UE::Cameras::FCameraEvaluationService::HasAllEvaluationServiceFlags(ECameraEvaluationServiceFlags InFlags) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104290)

<a id="sym-106938"></a>

## UE::Cameras::FCameraEvaluationService::OnInitialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationService.h, строка 110 · function

```
void UE::Cameras::FCameraEvaluationService::OnInitialize(const FCameraEvaluationServiceInitializeParams & Params)
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-106939"></a>

## UE::Cameras::FCameraEvaluationService::OnPreUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationService.h, строка 112 · function

```
void UE::Cameras::FCameraEvaluationService::OnPreUpdate(const FCameraEvaluationServiceUpdateParams & Params,FCameraEvaluationServiceUpdateResult & OutResult)
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-106940"></a>

## UE::Cameras::FCameraEvaluationService::OnPostCameraDirectorUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationService.h, строка 114 · function

```
void UE::Cameras::FCameraEvaluationService::OnPostCameraDirectorUpdate(const FCameraEvaluationServiceUpdateParams & Params,FCameraEvaluationServiceUpdateResult & OutResult)
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-106941"></a>

## UE::Cameras::FCameraEvaluationService::OnPostUpdate

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationService.h, строка 116 · function

```
void UE::Cameras::FCameraEvaluationService::OnPostUpdate(const FCameraEvaluationServiceUpdateParams & Params,FCameraEvaluationServiceUpdateResult & OutResult)
```

AST · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-106942"></a>

## UE::Cameras::FCameraEvaluationService::OnTeardown

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationService.h, строка 118 · function

```
void UE::Cameras::FCameraEvaluationService::OnTeardown(const FCameraEvaluationServiceTeardownParams & Params)
```

AST · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-106943"></a>

## UE::Cameras::FCameraEvaluationService::OnAddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationService.h, строка 121 · function

```
void UE::Cameras::FCameraEvaluationService::OnAddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 121–121

```
121 Пустое тело функции.
```

<a id="sym-106944"></a>

## UE::Cameras::FCameraEvaluationService::OnRootCameraNodeEvent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationService.h, строка 124 · function

```
void UE::Cameras::FCameraEvaluationService::OnRootCameraNodeEvent(const FRootCameraNodeCameraRigEvent & InEvent)
```

AST · строки 124–124

```
124 Пустое тело функции.
```

<a id="sym-106945"></a>

## UE::Cameras::FCameraEvaluationService::OnBuildDebugBlocks

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationService.h, строка 128 · function

```
void UE::Cameras::FCameraEvaluationService::OnBuildDebugBlocks(const FCameraDebugBlockBuildParams & Params,FCameraDebugBlockBuilder & Builder)
```

AST · строки 128–128

```
128 Пустое тело функции.
```

<a id="sym-106946"></a>

## UE::Cameras::FCameraEvaluationService::RootCameraNodeEventHandler

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationService.h, строка 133 · prototype

```
void UE::Cameras::FCameraEvaluationService::RootCameraNodeEventHandler(const FRootCameraNodeCameraRigEvent & InEvent)
```

[Разбор связанной реализации](symbols-0105.md#sym-104288)

<a id="sym-106947"></a>

## UE::Cameras::FCameraEvaluationService::SetEvaluationServiceFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEvaluationService.h, строка 141 · prototype

```
void UE::Cameras::FCameraEvaluationService::SetEvaluationServiceFlags(ECameraEvaluationServiceFlags InFlags)
```

[Разбор связанной реализации](symbols-0105.md#sym-104291)

Комментарий исходника

```
Sets the flags on this service.
Can be called from the constructor, or during OnInitialize().
```

<a id="sym-106948"></a>

## UE::Cameras::TCameraArrayChangedEvent::TCameraArrayChangedEvent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEventHandler.h, строка 34 · function

```
UE::Cameras::TCameraArrayChangedEvent::TCameraArrayChangedEvent()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-106949"></a>

## UE::Cameras::TCameraArrayChangedEvent::TCameraArrayChangedEvent

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEventHandler.h, строка 35 · function

```
UE::Cameras::TCameraArrayChangedEvent::TCameraArrayChangedEvent(EPropertyChangeType::Type InPropertyChangeType)
```

AST · строки 35–49

```
37 Выбор ветви — switch (InPropertyChangeType)
39   Ветка EPropertyChangeType::ArrayAdd
40     Записывает в EventType значение ECameraArrayChangedEventType::Add
41     Выходит из ближайшего цикла или switch — break;
42   Ветка EPropertyChangeType::ArrayRemove
43     Записывает в EventType значение ECameraArrayChangedEventType::Remove
44     Выходит из ближайшего цикла или switch — break;
45   Ветка default
46     Записывает в EventType значение ECameraArrayChangedEventType::Change
47     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-106950"></a>

## UE::Cameras::TCameraEventHandler::TCameraEventHandler

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEventHandler.h, строка 61 · function

```
UE::Cameras::TCameraEventHandler::TCameraEventHandler()
```

AST · строки 61–62

```
62 Пустое тело функции.
```

<a id="sym-106951"></a>

## UE::Cameras::TCameraEventHandler::TCameraEventHandler

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEventHandler.h, строка 64 · function

```
UE::Cameras::TCameraEventHandler::TCameraEventHandler(HandlerInterface * InInterface)
```

AST · строки 64–66

```
65 Инициализирует — : TLinkedList<HandlerInterface*>(InInterface)
66 Пустое тело функции.
```

<a id="sym-106952"></a>

## UE::Cameras::TCameraEventHandler::~TCameraEventHandler

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEventHandler.h, строка 68 · function

```
UE::Cameras::TCameraEventHandler::~TCameraEventHandler()
```

Передаёт управление this->Unlink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает this->Unlink()
```

<a id="sym-106953"></a>

## UE::Cameras::TCameraEventHandlerContainer::Notify

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEventHandler.h, строка 86 · function

```
void UE::Cameras::TCameraEventHandlerContainer::Notify(FuncType && Func,ArgTypes &&...Args) const
```

AST · строки 86–92

```
88 Цикл — for (typename TCameraEventHandler<HandlerInterface>::TIterator It(EventHandlers); It; ++It)
90   Вызывает Invoke(Func, *It, Forward<ArgTypes>(Args)...)
```

<a id="sym-106954"></a>

## UE::Cameras::TCameraEventHandlerContainer::Register

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraEventHandler.h, строка 95 · function

```
void UE::Cameras::TCameraEventHandlerContainer::Register(TCameraEventHandler<HandlerInterface> & InOutEventHandler,HandlerInterface * InInterface) const
```

AST · строки 95–100

```
97 Вызывает ensure(!InOutEventHandler.IsLinked())
98 Записывает в InOutEventHandler значение TCameraEventHandler<HandlerInterface>(InInterface)
99 Вызывает InOutEventHandler.LinkHead(EventHandlers)
```

<a id="sym-106955"></a>

## UE::Cameras::FCameraIKAimDebugInfo::DebugDraw

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraIKAim.h, строка 68 · prototype

```
void UE::Cameras::FCameraIKAimDebugInfo::DebugDraw(const FCameraDebugBlockDrawParams & Params,FCameraDebugRenderer & Renderer) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104301)

<a id="sym-106956"></a>

## UE::Cameras::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraIKAim.h, строка 71 · prototype

```
FArchive & UE::Cameras::operator <<(FArchive & Ar,FCameraIKAimIterationDebugInfo & IterationDebugInfo)
```

[Разбор связанной реализации](symbols-0105.md#sym-104302)

<a id="sym-106957"></a>

## UE::Cameras::operator <<

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraIKAim.h, строка 72 · prototype

```
FArchive & UE::Cameras::operator <<(FArchive & Ar,FCameraIKAimDebugInfo & DebugInfo)
```

[Разбор связанной реализации](symbols-0105.md#sym-104303)

<a id="sym-106958"></a>

## UE::Cameras::FCameraIKAim::Run

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraIKAim.h, строка 84 · prototype

```
bool UE::Cameras::FCameraIKAim::Run(const FCameraIKAimParams & Params,const FCameraRigEvaluationInfo & CameraRigInfo)
```

[Разбор связанной реализации](symbols-0105.md#sym-104293)

Комментарий исходника

```
Executes the aiming.
```

<a id="sym-106959"></a>

## UE::Cameras::FCameraIKAim::GetLastRunDebugInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraIKAim.h, строка 87 · prototype

```
void UE::Cameras::FCameraIKAim::GetLastRunDebugInfo(FCameraIKAimDebugInfo & OutDebugInfo) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104300)

<a id="sym-106960"></a>

## UE::Cameras::FCameraIKAim::DoRun

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraIKAim.h, строка 108 · prototype

```
bool UE::Cameras::FCameraIKAim::DoRun(const FCameraIKAimParams & Params,const FCameraRigEvaluationInfo & CameraRigInfo)
```

[Разбор связанной реализации](symbols-0105.md#sym-104294)

<a id="sym-106961"></a>

## UE::Cameras::FCameraIKAim::DoRunIteration

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraIKAim.h, строка 109 · prototype

```
void UE::Cameras::FCameraIKAim::DoRunIteration(const FCameraIKAimParams & Params,const FCameraRigEvaluationInfo & CameraRigInfo,FAimIterationInfo & IterationInfo)
```

[Разбор связанной реализации](symbols-0105.md#sym-104295)

<a id="sym-106962"></a>

## UE::Cameras::FCameraIKAim::AimTwoBonesCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraIKAim.h, строка 111 · prototype

```
void UE::Cameras::FCameraIKAim::AimTwoBonesCameraRig(const FCameraIKAimParams & Params,const FCameraRigEvaluationInfo & CameraRigInfo,const FTransform3d & PivotTransform,FAimIterationInfo & IterationInfo)
```

[Разбор связанной реализации](symbols-0105.md#sym-104298)

<a id="sym-106963"></a>

## UE::Cameras::FCameraIKAim::RunRootCameraNode

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraIKAim.h, строка 113 · prototype

```
void UE::Cameras::FCameraIKAim::RunRootCameraNode(const FCameraIKAimParams & Params,const FCameraRigEvaluationInfo & CameraRigInfo)
```

[Разбор связанной реализации](symbols-0105.md#sym-104296)

<a id="sym-106964"></a>

## UE::Cameras::FCameraIKAim::CheckTolerance

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraIKAim.h, строка 114 · prototype

```
bool UE::Cameras::FCameraIKAim::CheckTolerance(const FCameraIKAimParams & Params,const FCameraRigEvaluationInfo & CameraRigInfo,FAimIterationInfo & IterationInfo)
```

[Разбор связанной реализации](symbols-0105.md#sym-104297)

<a id="sym-106965"></a>

## UCameraNode::GetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNode.h, строка 53 · prototype

```
UE_API FCameraNodeChildrenView UCameraNode::GetChildren()
```

[Разбор связанной реализации](symbols-0105.md#sym-104305)

Комментарий исходника

```
Get the list of children under this node.
```

<a id="sym-106966"></a>

## UCameraNode::PreBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNode.h, строка 56 · prototype

```
UE_API void UCameraNode::PreBuild(FCameraBuildContext & BuildContext)
```

[Разбор связанной реализации](symbols-0105.md#sym-104306)

Комментарий исходника

```
Optional build step executed at the beginning of the build process.
```

<a id="sym-106967"></a>

## UCameraNode::Build

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNode.h, строка 59 · prototype

```
UE_API void UCameraNode::Build(FCameraObjectBuildContext & BuildContext)
```

[Разбор связанной реализации](symbols-0105.md#sym-104307)

Комментарий исходника

```
Gets optional info about this node's required allocations at runtime.
```

<a id="sym-106968"></a>

## UCameraNode::BuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNode.h, строка 62 · prototype

```
UE_API FCameraNodeEvaluatorPtr UCameraNode::BuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104308)

Комментарий исходника

```
Builds the evaluator for this node.
```

<a id="sym-106969"></a>

## UCameraNode::AddNodeFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNode.h, строка 67 · function

```
void UCameraNode::AddNodeFlags(ECameraNodeFlags InFlags)
```

AST · строки 67–67

```
67 Обновляет PrivateFlags операцией |= с InFlags
```

<a id="sym-106970"></a>

## UCameraNode::SetNodeFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNode.h, строка 70 · function

```
void UCameraNode::SetNodeFlags(ECameraNodeFlags InFlags)
```

Выполняет присваивание PrivateFlags из InFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–70

```
70 Записывает в PrivateFlags значение InFlags
```

<a id="sym-106971"></a>

## UCameraNode::OnGetChildren

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNode.h, строка 75 · function

```
FCameraNodeChildrenView UCameraNode::OnGetChildren()
```

Возвращает результат FCameraNodeChildrenView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает FCameraNodeChildrenView()
```

<a id="sym-106972"></a>

## UCameraNode::OnPreBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNode.h, строка 78 · function

```
void UCameraNode::OnPreBuild(FCameraBuildContext & BuildContext)
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-106973"></a>

## UCameraNode::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNode.h, строка 81 · function

```
void UCameraNode::OnBuild(FCameraObjectBuildContext & BuildContext)
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-106974"></a>

## UCameraNode::OnBuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNode.h, строка 84 · function

```
FCameraNodeEvaluatorPtr UCameraNode::OnBuildEvaluator(FCameraNodeEvaluatorBuilder & Builder) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 84–84

```
84 Возвращает nullptr
```

<a id="sym-106975"></a>

## UCameraNode::PostLoad

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNode.h, строка 89 · prototype

```
UE_API void UCameraNode::PostLoad()
```

[Разбор связанной реализации](symbols-0105.md#sym-104304)

Комментарий исходника

```
UObject interface.
```

<a id="sym-106976"></a>

## UCameraNode::GetGraphNodePosition

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNode.h, строка 93 · prototype

```
UE_API void UCameraNode::GetGraphNodePosition(FName InGraphName,int32 & NodePosX,int32 & NodePosY) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104309)

<a id="sym-106977"></a>

## UCameraNode::OnGraphNodeMoved

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNode.h, строка 94 · prototype

```
UE_API void UCameraNode::OnGraphNodeMoved(FName InGraphName,int32 NodePosX,int32 NodePosY,bool bMarkDirty)
```

[Разбор связанной реализации](symbols-0105.md#sym-104310)

<a id="sym-106978"></a>

## UCameraNode::GetSupportFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNode.h, строка 95 · function

```
EObjectTreeGraphObjectSupportFlags UCameraNode::GetSupportFlags(FName InGraphName) const
```

AST · строки 95–95

```
95 Возвращает EObjectTreeGraphObjectSupportFlags::CommentText
```

<a id="sym-106979"></a>

## UCameraNode::GetGraphNodeCommentText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNode.h, строка 96 · prototype

```
UE_API const FString & UCameraNode::GetGraphNodeCommentText(FName InGraphName) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104311)

<a id="sym-106980"></a>

## UCameraNode::OnUpdateGraphNodeCommentText

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNode.h, строка 97 · prototype

```
UE_API void UCameraNode::OnUpdateGraphNodeCommentText(FName InGraphName,const FString & NewComment)
```

[Разбор связанной реализации](symbols-0105.md#sym-104312)

<a id="sym-106981"></a>

## UE::Cameras::FCameraNodeEvaluatorBuildParams::FCameraNodeEvaluatorBuildParams

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 58 · function

```
UE::Cameras::FCameraNodeEvaluatorBuildParams::FCameraNodeEvaluatorBuildParams(FCameraNodeEvaluatorBuilder & InBuilder)
```

AST · строки 58–60

```
59 Инициализирует — : Builder(InBuilder)
60 Пустое тело функции.
```

<a id="sym-106982"></a>

## UE::Cameras::FCameraNodeEvaluatorBuildParams::BuildEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 63 · prototype

```
FCameraNodeEvaluator * UE::Cameras::FCameraNodeEvaluatorBuildParams::BuildEvaluator(const UCameraNode * InNode) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104325)

Комментарий исходника

```
Builds an evaluator for the given camera node.
```

<a id="sym-106983"></a>

## UE::Cameras::FCameraNodeEvaluatorBuildParams::BuildEvaluatorAs

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 67 · prototype

```
EvaluatorType * UE::Cameras::FCameraNodeEvaluatorBuildParams::BuildEvaluatorAs(const UCameraNode * InNode) const
```

[Разбор связанной реализации](symbols-0108.md#sym-107031)

Комментарий исходника

```
Builds an evaluator for the given camera node, and down-cast it to the given type.
```

<a id="sym-106984"></a>

## UE::Cameras::FCameraNodeEvaluatorInitializeParams::FCameraNodeEvaluatorInitializeParams

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 96 · prototype

```
UE::Cameras::FCameraNodeEvaluatorInitializeParams::FCameraNodeEvaluatorInitializeParams()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-106985"></a>

## UE::Cameras::FCameraNodeEvaluatorInitializeParams::FCameraNodeEvaluatorInitializeParams

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 97 · prototype

```
UE::Cameras::FCameraNodeEvaluatorInitializeParams::FCameraNodeEvaluatorInitializeParams(FCameraNodeEvaluatorHierarchy * InHierarchy)
```

Реализация для этой записи пока не установлена.

<a id="sym-106986"></a>

## UE::Cameras::FCameraBlendedParameterUpdateParams::FCameraBlendedParameterUpdateParams

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 126 · function

```
UE::Cameras::FCameraBlendedParameterUpdateParams::FCameraBlendedParameterUpdateParams(const FCameraNodeEvaluationParams & InEvaluationParams,const FCameraPose & InLastCameraPose)
```

AST · строки 126–129

```
127 Инициализирует — : EvaluationParams(InEvaluationParams) , LastCameraPose(InLastCameraPose)
129 Пустое тело функции.
```

<a id="sym-106987"></a>

## UE::Cameras::FCameraBlendedParameterUpdateResult::FCameraBlendedParameterUpdateResult

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 142 · function

```
UE::Cameras::FCameraBlendedParameterUpdateResult::FCameraBlendedParameterUpdateResult(FCameraVariableTable & InVariableTable)
```

AST · строки 142–144

```
143 Инициализирует — : VariableTable(InVariableTable)
144 Пустое тело функции.
```

<a id="sym-106988"></a>

## UE::Cameras::FCameraNodeEvaluationParams::IsStatelessEvaluation

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 184 · function

```
bool UE::Cameras::FCameraNodeEvaluationParams::IsStatelessEvaluation() const
```

AST · строки 184–188

```
186 Возвращает EvaluationType == ECameraNodeEvaluationType::IK || EvaluationType == ECameraNodeEvaluationType::ViewRotationPreview
```

<a id="sym-106989"></a>

## UE::Cameras::FCameraNodeEvaluationResult::Reset

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 220 · prototype

```
UE_API void UE::Cameras::FCameraNodeEvaluationResult::Reset()
```

[Разбор связанной реализации](symbols-0105.md#sym-104314)

Комментарий исходника

```
Reset this result to its default (non-valid) state.
```

<a id="sym-106990"></a>

## UE::Cameras::FCameraNodeEvaluationResult::ResetFrameFlags

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 223 · prototype

```
UE_API void UE::Cameras::FCameraNodeEvaluationResult::ResetFrameFlags()
```

[Разбор связанной реализации](symbols-0105.md#sym-104315)

Комментарий исходника

```
Reset all written-this-frame flags on the camera pose and tables.
```

<a id="sym-106991"></a>

## UE::Cameras::FCameraNodeEvaluationResult::OverrideAll

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 226 · prototype

```
UE_API void UE::Cameras::FCameraNodeEvaluationResult::OverrideAll(const FCameraNodeEvaluationResult & OtherResult,bool bIncludePrivateValues=false)
```

[Разбор связанной реализации](symbols-0105.md#sym-104316)

Комментарий исходника

```
Override this result with the given other result.
```

<a id="sym-106992"></a>

## UE::Cameras::FCameraNodeEvaluationResult::LerpAll

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 229 · prototype

```
UE_API void UE::Cameras::FCameraNodeEvaluationResult::LerpAll(const FCameraNodeEvaluationResult & ToResult,float BlendFactor,bool bIncludePrivateValues=false)
```

[Разбор связанной реализации](symbols-0105.md#sym-104317)

Комментарий исходника

```
Interpolate this result towards the other given result.
```

<a id="sym-106993"></a>

## UE::Cameras::FCameraNodeEvaluationResult::GetViewInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 234 · prototype

```
UE_API void UE::Cameras::FCameraNodeEvaluationResult::GetViewInfo(FMinimalViewInfo & OutViewInfo) const
```

[Разбор связанной реализации](symbols-0105.md#sym-104318)

Комментарий исходника

```
Export this result into the given view info.
```

<a id="sym-106994"></a>

## UE::Cameras::FCameraNodeEvaluationResult::Serialize

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 237 · prototype

```
UE_API void UE::Cameras::FCameraNodeEvaluationResult::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0105.md#sym-104319)

Комментарий исходника

```
Serializes this result to the given archive.
```

<a id="sym-106995"></a>

## UE::Cameras::FCameraNodeEvaluationResult::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 240 · prototype

```
UE_API void UE::Cameras::FCameraNodeEvaluationResult::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0105.md#sym-104320)

Комментарий исходника

```
Collects objects from the context data table.
```

<a id="sym-106996"></a>

## UE::Cameras::FCameraNodeEvaluationResult::AddCameraPoseTrailPointIfNeeded

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 248 · prototype

```
UE_API void UE::Cameras::FCameraNodeEvaluationResult::AddCameraPoseTrailPointIfNeeded()
```

[Разбор связанной реализации](symbols-0105.md#sym-104321)

<a id="sym-106997"></a>

## UE::Cameras::FCameraNodeEvaluationResult::AddCameraPoseTrailPointIfNeeded

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 249 · prototype

```
UE_API void UE::Cameras::FCameraNodeEvaluationResult::AddCameraPoseTrailPointIfNeeded(const FVector3d & Point)
```

[Разбор связанной реализации](symbols-0105.md#sym-104322)

<a id="sym-106998"></a>

## UE::Cameras::FCameraNodeEvaluationResult::AppendCameraPoseLocationTrail

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 250 · prototype

```
UE_API void UE::Cameras::FCameraNodeEvaluationResult::AppendCameraPoseLocationTrail(const FCameraNodeEvaluationResult & InResult)
```

[Разбор связанной реализации](symbols-0105.md#sym-104323)

<a id="sym-106999"></a>

## UE::Cameras::FCameraNodeEvaluationResult::GetCameraPoseLocationTrail

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 251 · prototype

```
UE_API TConstArrayView<FVector3d> UE::Cameras::FCameraNodeEvaluationResult::GetCameraPoseLocationTrail() const
```

[Разбор связанной реализации](symbols-0105.md#sym-104324)

<a id="sym-107000"></a>

## UE::Cameras::FCameraNodeEvaluator::FCameraNodeEvaluator

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/Public/Core/CameraNodeEvaluator.h, строка 298 · prototype

```
UE::Cameras::FCameraNodeEvaluator::FCameraNodeEvaluator()
```

Явное объявление · строки 298–298

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

