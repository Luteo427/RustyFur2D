# AnimGraphRuntime

[Все модули](README.md)

## `` AnimExecutionContextLibrary:ConvertToComponentSpacePoseContext ``

Преобразовать в контекст позы компонента в пространстве

Результат — `` FAnimComponentSpacePoseContext ``.

Категория — Animation|Utilities.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FAnimExecutionContext `` | out, reference, const | — |
| `` Result `` | `` EAnimExecutionContextConversionResult `` | out | — |

`` /Script/AnimGraphRuntime.AnimExecutionContextLibrary:ConvertToComponentSpacePoseContext ``

## `` AnimExecutionContextLibrary:ConvertToInitializationContext ``

Преобразовать в контекст инициализации

Результат — `` FAnimInitializationContext ``.

Категория — Animation|Utilities.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FAnimExecutionContext `` | out, reference, const | — |
| `` Result `` | `` EAnimExecutionContextConversionResult `` | out | — |

`` /Script/AnimGraphRuntime.AnimExecutionContextLibrary:ConvertToInitializationContext ``

## `` AnimExecutionContextLibrary:ConvertToPoseContext ``

Преобразовать в контекст позы

Результат — `` FAnimPoseContext ``.

Категория — Animation|Utilities.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FAnimExecutionContext `` | out, reference, const | — |
| `` Result `` | `` EAnimExecutionContextConversionResult `` | out | — |

`` /Script/AnimGraphRuntime.AnimExecutionContextLibrary:ConvertToPoseContext ``

## `` AnimExecutionContextLibrary:ConvertToUpdateContext ``

Преобразовать в контекст обновления

Результат — `` FAnimUpdateContext ``.

Категория — Animation|Utilities.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FAnimExecutionContext `` | out, reference, const | — |
| `` Result `` | `` EAnimExecutionContextConversionResult `` | out | — |

`` /Script/AnimGraphRuntime.AnimExecutionContextLibrary:ConvertToUpdateContext ``

## `` AnimExecutionContextLibrary:GetAnimInstance ``

Выдать экземпляр анимации, служащий хостом для этого контекста

Результат — `` UAnimInstance* ``.

Категория — Animation|Utilities.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FAnimExecutionContext `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.AnimExecutionContextLibrary:GetAnimInstance ``

## `` AnimExecutionContextLibrary:GetAnimNodeReference ``

Используется только внутри компилятора — получить ссылку на узел анимации по индексу

Результат — `` FAnimNodeReference ``.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Instance `` | `` UAnimInstance* `` | — | — |
| `` Index `` | `` int32 `` | — | — |

`` /Script/AnimGraphRuntime.AnimExecutionContextLibrary:GetAnimNodeReference ``

## `` AnimExecutionContextLibrary:GetCurrentWeight ``

Получить текущий вес этой ветки графов

Результат — `` float ``.

Категория — Animation|Utilities.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FAnimUpdateContext `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.AnimExecutionContextLibrary:GetCurrentWeight ``

## `` AnimExecutionContextLibrary:GetDeltaTime ``

Выдать текущую дельту времени в секундах

Результат — `` float ``.

Категория — Animation|Utilities.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FAnimUpdateContext `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.AnimExecutionContextLibrary:GetDeltaTime ``

## `` AnimExecutionContextLibrary:IsActive ``

Получить информацию о том, активна ли эта ветка графа (например, ОТСУТСТВУЕТ смешивание).

Результат — `` bool ``.

Категория — Animation|Utilities.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FAnimExecutionContext `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.AnimExecutionContextLibrary:IsActive ``

## `` AnimExecutionContextLibrary:Prototype_ThreadSafeAnimNodeCall ``

Функция прототипа для потокобезопасных вызовов узлов анимации

Результат — `` void ``.

Флаги — Final, Native, Public, HasOutParms, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FAnimExecutionContext `` | out, reference, const | — |
| `` Node `` | `` FAnimNodeReference `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.AnimExecutionContextLibrary:Prototype_ThreadSafeAnimNodeCall ``

## `` AnimExecutionContextLibrary:Prototype_ThreadSafeAnimUpdateCall ``

Функция прототипа для потокобезопасных вызовов обновления анимации

Результат — `` void ``.

Флаги — Final, Native, Public, HasOutParms, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FAnimUpdateContext `` | out, reference, const | — |
| `` Node `` | `` FAnimNodeReference `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.AnimExecutionContextLibrary:Prototype_ThreadSafeAnimUpdateCall ``

## `` AnimNodeRigidBodyLibrary:ConvertToRigidBodyAnimNode ``

Получить контекст узла анимации твёрдого тела из контекста узла анимации

Результат — `` FRigidBodyAnimNodeReference ``.

Категория — Animation|Dynamics.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FAnimNodeReference `` | out, reference, const | — |
| `` Result `` | `` EAnimNodeReferenceConversionResult `` | out | — |

`` /Script/AnimGraphRuntime.AnimNodeRigidBodyLibrary:ConvertToRigidBodyAnimNode ``

## `` AnimNodeRigidBodyLibrary:ConvertToRigidBodyAnimNodePure ``

Получить контекст узла анимации твёрдого тела из контекста узла анимации (чистая)

Результат — `` void ``.

Категория — Animation|Dynamics.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FAnimNodeReference `` | out, reference, const | — |
| `` RigidBodyAnimNode `` | `` FRigidBodyAnimNodeReference `` | out | — |
| `` Result `` | `` bool `` | out | — |

`` /Script/AnimGraphRuntime.AnimNodeRigidBodyLibrary:ConvertToRigidBodyAnimNodePure ``

## `` AnimNodeRigidBodyLibrary:SetOverridePhysicsAsset ``

Установить ресурс физики на узле графа анимации твёрдого тела (RBAN).

Результат — `` FRigidBodyAnimNodeReference ``.

Категория — Animation|Dynamics.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FRigidBodyAnimNodeReference `` | out, reference, const | — |
| `` PhysicsAsset `` | `` UPhysicsAsset* `` | — | — |

`` /Script/AnimGraphRuntime.AnimNodeRigidBodyLibrary:SetOverridePhysicsAsset ``

## `` AnimationStateMachineLibrary:ConvertToAnimationStateMachine ``

Получить конечный автомат анимации из ссылки на узел анимации

Результат — `` void ``.

Категория — State Machine.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FAnimNodeReference `` | out, reference, const | — |
| `` AnimationState `` | `` FAnimationStateMachineReference `` | out | — |
| `` Result `` | `` EAnimNodeReferenceConversionResult `` | out | — |

`` /Script/AnimGraphRuntime.AnimationStateMachineLibrary:ConvertToAnimationStateMachine ``

## `` AnimationStateMachineLibrary:ConvertToAnimationStateMachinePure ``

Получить конечный автомат анимации из ссылки на узел анимации (чистой)

Результат — `` void ``.

Категория — State Machine.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FAnimNodeReference `` | out, reference, const | — |
| `` AnimationState `` | `` FAnimationStateMachineReference `` | out | — |
| `` Result `` | `` bool `` | out | — |

`` /Script/AnimGraphRuntime.AnimationStateMachineLibrary:ConvertToAnimationStateMachinePure ``

## `` AnimationStateMachineLibrary:ConvertToAnimationStateResult ``

Получить ссылку на состояние анимации из ссылки на узел анимации

Результат — `` void ``.

Категория — State Machine.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FAnimNodeReference `` | out, reference, const | — |
| `` AnimationState `` | `` FAnimationStateResultReference `` | out | — |
| `` Result `` | `` EAnimNodeReferenceConversionResult `` | out | — |

`` /Script/AnimGraphRuntime.AnimationStateMachineLibrary:ConvertToAnimationStateResult ``

## `` AnimationStateMachineLibrary:ConvertToAnimationStateResultPure ``

Получить ссылку на состояние анимации из ссылки на узел анимации (чистой)

Результат — `` void ``.

Категория — State Machine.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FAnimNodeReference `` | out, reference, const | — |
| `` AnimationState `` | `` FAnimationStateResultReference `` | out | — |
| `` Result `` | `` bool `` | out | — |

`` /Script/AnimGraphRuntime.AnimationStateMachineLibrary:ConvertToAnimationStateResultPure ``

## `` AnimationStateMachineLibrary:GetRelevantAnimTimeRemaining ``

Возвращает оставшееся время анимации наиболее актуального проигрывателя ресурсов состояния

Результат — `` float ``.

Категория — State Machine.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` UpdateContext `` | `` FAnimUpdateContext `` | out, reference, const | — |
| `` Node `` | `` FAnimationStateResultReference `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.AnimationStateMachineLibrary:GetRelevantAnimTimeRemaining ``

## `` AnimationStateMachineLibrary:GetRelevantAnimTimeRemainingFraction ``

Возвращает оставшееся время анимации как долю от продолжительности наиболее актуального проигрывателя ресурсов состояния

Результат — `` float ``.

Категория — State Machine.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` UpdateContext `` | `` FAnimUpdateContext `` | out, reference, const | — |
| `` Node `` | `` FAnimationStateResultReference `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.AnimationStateMachineLibrary:GetRelevantAnimTimeRemainingFraction ``

## `` AnimationStateMachineLibrary:GetState ``

Возвращает название текущего состояния этого конечного автомата

Результат — `` FName ``.

Категория — State Machine.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` UpdateContext `` | `` FAnimUpdateContext `` | out, reference, const | — |
| `` Node `` | `` FAnimationStateMachineReference `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.AnimationStateMachineLibrary:GetState ``

## `` AnimationStateMachineLibrary:IsStateBlendingIn ``

Возвращает значение, указывающее, выполняется или нет для состояния, которому принадлежит узел, начало смешивания

Результат — `` bool ``.

Категория — State Machine.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` UpdateContext `` | `` FAnimUpdateContext `` | out, reference, const | — |
| `` Node `` | `` FAnimationStateResultReference `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.AnimationStateMachineLibrary:IsStateBlendingIn ``

## `` AnimationStateMachineLibrary:IsStateBlendingOut ``

Возвращает значение, указывающее, выполняется или нет для состояния, которому принадлежит узел, завершение смешивания

Результат — `` bool ``.

Категория — State Machine.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` UpdateContext `` | `` FAnimUpdateContext `` | out, reference, const | — |
| `` Node `` | `` FAnimationStateResultReference `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.AnimationStateMachineLibrary:IsStateBlendingOut ``

## `` AnimationStateMachineLibrary:SetState ``

Вручную установить текущее состояние конечного автомата
              ПРИМЕЧАНИЕ: пользовательский тип смешивания не поддерживается

Результат — `` void ``.

Категория — State Machine.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` UpdateContext `` | `` FAnimUpdateContext `` | out, reference, const | — |
| `` Node `` | `` FAnimationStateMachineReference `` | out, reference, const | — |
| `` TargetState `` | `` FName `` | — | — |
| `` Duration `` | `` float `` | — | — |
| `` BlendType `` | `` TEnumAsByte<ETransitionLogicType::Type> `` | — | — |
| `` BlendProfile `` | `` UBlendProfile* `` | — | — |
| `` AlphaBlendOption `` | `` EAlphaBlendOption `` | — | — |
| `` CustomBlendCurve `` | `` UCurveFloat* `` | — | — |

`` /Script/AnimGraphRuntime.AnimationStateMachineLibrary:SetState ``

## `` BlendListBaseLibrary:ConvertToBlendListBase ``

Получить базовый контекст списка смешивания из контекста узла анимации.

Результат — `` FBlendListBaseReference ``.

Категория — Blend List Base.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FAnimNodeReference `` | out, reference, const | — |
| `` Result `` | `` EAnimNodeReferenceConversionResult `` | out | — |

`` /Script/AnimGraphRuntime.BlendListBaseLibrary:ConvertToBlendListBase ``

## `` BlendListBaseLibrary:ResetNode ``

Сбросить узел целевого списка смешивания для выполнения следующего смешивания из пустого состояния

Результат — `` void ``.

Категория — Blend List Base.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BlendListBase `` | `` FBlendListBaseReference `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.BlendListBaseLibrary:ResetNode ``

## `` BlendSpaceLibrary:ConvertToBlendSpace ``

Получить контекст пространства смешивания из контекста узла анимации.

Результат — `` FBlendSpaceReference ``.

Категория — Blend Space.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FAnimNodeReference `` | out, reference, const | — |
| `` Result `` | `` EAnimNodeReferenceConversionResult `` | out | — |

`` /Script/AnimGraphRuntime.BlendSpaceLibrary:ConvertToBlendSpace ``

## `` BlendSpaceLibrary:ConvertToBlendSpacePure ``

Получить контекст пространства смешивания из контекста узла анимации (чистое значение).

Результат — `` void ``.

Категория — Blend Space.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FAnimNodeReference `` | out, reference, const | — |
| `` BlendSpace `` | `` FBlendSpaceReference `` | out | — |
| `` Result `` | `` bool `` | out | — |

`` /Script/AnimGraphRuntime.BlendSpaceLibrary:ConvertToBlendSpacePure ``

## `` BlendSpaceLibrary:GetFilteredPosition ``

Получить текущие координаты образца после фильтрации.

Результат — `` FVector ``.

Категория — Blend Space.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BlendSpace `` | `` FBlendSpaceReference `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.BlendSpaceLibrary:GetFilteredPosition ``

## `` BlendSpaceLibrary:GetPosition ``

Получить текущее положение пространства смешивания.

Результат — `` FVector ``.

Категория — Blend Space.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BlendSpace `` | `` FBlendSpaceReference `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.BlendSpaceLibrary:GetPosition ``

## `` BlendSpaceLibrary:SnapToPosition ``

Задаёт указанное значение для положения

Результат — `` void ``.

Категория — Blend Space.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BlendSpace `` | `` FBlendSpaceReference `` | out, reference, const | — |
| `` NewPosition `` | `` FVector `` | — | — |

`` /Script/AnimGraphRuntime.BlendSpaceLibrary:SnapToPosition ``

## `` BlendSpacePlayerLibrary:ConvertToBlendSpacePlayer ``

Получить контекст плеера пространства смешивания из контекста узла анимации.

Результат — `` FBlendSpacePlayerReference ``.

Категория — Blend Space Player.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FAnimNodeReference `` | out, reference, const | — |
| `` Result `` | `` EAnimNodeReferenceConversionResult `` | out | — |

`` /Script/AnimGraphRuntime.BlendSpacePlayerLibrary:ConvertToBlendSpacePlayer ``

## `` BlendSpacePlayerLibrary:ConvertToBlendSpacePlayerPure ``

Получить контекст плеера пространства смешивания из контекста узла анимации (чистый).

Результат — `` void ``.

Категория — Blend Space Player.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FAnimNodeReference `` | out, reference, const | — |
| `` BlendSpacePlayer `` | `` FBlendSpacePlayerReference `` | out | — |
| `` Result `` | `` bool `` | out | — |

`` /Script/AnimGraphRuntime.BlendSpacePlayerLibrary:ConvertToBlendSpacePlayerPure ``

## `` BlendSpacePlayerLibrary:GetAccumulatedTime ``

Получает текущее накопленное время плеера пространства смешивания. Для пространств смешивания это значение нормализовано (0–1)

Результат — `` float ``.

Категория — Blend Space Player.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BlendSpacePlayer `` | `` FBlendSpacePlayerReference `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.BlendSpacePlayerLibrary:GetAccumulatedTime ``

## `` BlendSpacePlayerLibrary:GetBlendSpace ``

Получить текущее BlendSpace плеера пространства смешивания.

Результат — `` UBlendSpace* ``.

Категория — Blend Space Player.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BlendSpacePlayer `` | `` FBlendSpacePlayerReference `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.BlendSpacePlayerLibrary:GetBlendSpace ``

## `` BlendSpacePlayerLibrary:GetLoop ``

Получить текущий цикл плеера пространства смешивания.

Результат — `` bool ``.

Категория — Blend Space Player.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BlendSpacePlayer `` | `` FBlendSpacePlayerReference `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.BlendSpacePlayerLibrary:GetLoop ``

## `` BlendSpacePlayerLibrary:GetPlayRate ``

Получить текущую скорость воспроизведения плеера пространства смешивания.

Результат — `` float ``.

Категория — Blend Space Player.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BlendSpacePlayer `` | `` FBlendSpacePlayerReference `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.BlendSpacePlayerLibrary:GetPlayRate ``

## `` BlendSpacePlayerLibrary:GetPosition ``

Получить текущее положение плеера пространства смешивания.

Результат — `` FVector ``.

Категория — Blend Space Player.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BlendSpacePlayer `` | `` FBlendSpacePlayerReference `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.BlendSpacePlayerLibrary:GetPosition ``

## `` BlendSpacePlayerLibrary:GetStartPosition ``

Получить текущее начальное положение плеера пространства смешивания.

Результат — `` float ``.

Категория — Blend Space Player.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BlendSpacePlayer `` | `` FBlendSpacePlayerReference `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.BlendSpacePlayerLibrary:GetStartPosition ``

## `` BlendSpacePlayerLibrary:SetAccumulatedTime ``

Установить текущее накопленное время плеера пространства смешивания. Для пространств смешивания это значение нормализовано (0–1)

Результат — `` FBlendSpacePlayerReference ``.

Категория — Blend Space Player.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BlendSpacePlayer `` | `` FBlendSpacePlayerReference `` | out, reference, const | — |
| `` Time `` | `` float `` | — | — |

`` /Script/AnimGraphRuntime.BlendSpacePlayerLibrary:SetAccumulatedTime ``

## `` BlendSpacePlayerLibrary:SetBlendSpace ``

Задать текущее BlendSpace плеера пространства смешивания.

Результат — `` FBlendSpacePlayerReference ``.

Категория — Blend Space Player.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BlendSpacePlayer `` | `` FBlendSpacePlayerReference `` | out, reference, const | — |
| `` BlendSpace `` | `` UBlendSpace* `` | — | — |

`` /Script/AnimGraphRuntime.BlendSpacePlayerLibrary:SetBlendSpace ``

## `` BlendSpacePlayerLibrary:SetBlendSpaceWithInertialBlending ``

Задать текущее значение BlendSpace плеера пространства смешивания с внутренним временем смешивания.

Результат — `` FBlendSpacePlayerReference ``.

Категория — Blend Space Player.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` UpdateContext `` | `` FAnimUpdateContext `` | out, reference, const | — |
| `` BlendSpacePlayer `` | `` FBlendSpacePlayerReference `` | out, reference, const | — |
| `` BlendSpace `` | `` UBlendSpace* `` | — | — |
| `` BlendTime `` | `` float `` | — | `` 0.200000 `` |

`` /Script/AnimGraphRuntime.BlendSpacePlayerLibrary:SetBlendSpaceWithInertialBlending ``

## `` BlendSpacePlayerLibrary:SetLoop ``

Задать цикл плеера пространства смешивания.

Результат — `` FBlendSpacePlayerReference ``.

Категория — Blend Space Player.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BlendSpacePlayer `` | `` FBlendSpacePlayerReference `` | out, reference, const | — |
| `` bLoop `` | `` bool `` | — | — |

`` /Script/AnimGraphRuntime.BlendSpacePlayerLibrary:SetLoop ``

## `` BlendSpacePlayerLibrary:SetPlayRate ``

Задать скорость воспроизведения плеера пространства смешивания.

Результат — `` FBlendSpacePlayerReference ``.

Категория — Blend Space Player.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BlendSpacePlayer `` | `` FBlendSpacePlayerReference `` | out, reference, const | — |
| `` PlayRate `` | `` float `` | — | — |

`` /Script/AnimGraphRuntime.BlendSpacePlayerLibrary:SetPlayRate ``

## `` BlendSpacePlayerLibrary:SetResetPlayTimeWhenBlendSpaceChanges ``

Сбрасывать или нет текущее время воспроизведения, если BlendSpace изменит плеер пространства смешивания.

Результат — `` FBlendSpacePlayerReference ``.

Категория — Blend Space Player.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BlendSpacePlayer `` | `` FBlendSpacePlayerReference `` | out, reference, const | — |
| `` bReset `` | `` bool `` | — | — |

`` /Script/AnimGraphRuntime.BlendSpacePlayerLibrary:SetResetPlayTimeWhenBlendSpaceChanges ``

## `` BlendSpacePlayerLibrary:ShouldResetPlayTimeWhenBlendSpaceChanges ``

Получить текущее значение, указывающее необходимость сброса текущего времени воспроизведения при смене плеера пространства смешивания BlendSpace.

Результат — `` bool ``.

Категория — Blend Space Player.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BlendSpacePlayer `` | `` FBlendSpacePlayerReference `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.BlendSpacePlayerLibrary:ShouldResetPlayTimeWhenBlendSpaceChanges ``

## `` BlendSpacePlayerLibrary:SnapToPosition ``

Задаёт указанное значение для положения

Результат — `` void ``.

Категория — Blend Space Player.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BlendSpacePlayer `` | `` FBlendSpacePlayerReference `` | out, reference, const | — |
| `` NewPosition `` | `` FVector `` | — | — |

`` /Script/AnimGraphRuntime.BlendSpacePlayerLibrary:SnapToPosition ``

## `` KismetAnimationLibrary:CalculateDirection ``

Возвращает градус угла между векторами скорости и вращения при движении вперёд
Диапазон возврата [–180, 180]. Помогает заполнять данными направленные пространства смешивания.
@param       Velocity                Скорость, используемая как направление по отношению к BaseRotation
@param       BaseRotation    Базовое вращение (например, пешки)

Результат — `` float ``.

Категория — Animation|Utilities.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Velocity `` | `` FVector `` | out, reference, const | — |
| `` BaseRotation `` | `` FRotator `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.KismetAnimationLibrary:CalculateDirection ``

## `` KismetAnimationLibrary:K2_CalculateVelocityFromPositionHistory ``

Эта функция рассчитывает скорость изменения положения с течением времени.
Необходимо привязать к этой функции действительную переменную PositionHistory для хранения данных.

@param DeltaSeconds Прошедшее время в секундах.
@param Position Положение для отслеживания с течением времени.
@param History История для хранения данных.
@param NumberOfSamples Количество образцов для истории. Чем больше образцов, тем плавнее изменяется скорость.
@param VelocityMin Минимальная скорость для нормализации (если минимальное и максимальное значения равны 0, нормализация отключена).
@param VelocityMax Максимальная скорость для нормализации (если минимальное и максимальное значения равны 0, нормализация отключена)

Результат — `` float ``.

Категория — Animation|Utilities.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DeltaSeconds `` | `` float `` | — | — |
| `` Position `` | `` FVector `` | — | — |
| `` History `` | `` FPositionHistory `` | out, reference | — |
| `` NumberOfSamples `` | `` int32 `` | — | — |
| `` VelocityMin `` | `` float `` | — | — |
| `` VelocityMax `` | `` float `` | — | — |

`` /Script/AnimGraphRuntime.KismetAnimationLibrary:K2_CalculateVelocityFromPositionHistory ``

## `` KismetAnimationLibrary:K2_CalculateVelocityFromSockets ``

Эта функция рассчитывает скорость смещения положения кости/держателя с течением времени.
Движение кости/держателя может быть описано относительно опорного кадра (другой кости/держателя).
Необходимо привязать к этой функции действительную переменную PositionHistory для хранения данных.

@param DeltaSeconds Прошедшее время в секундах
@param Component Компонент скелета, в котором производится поиск костей/держателей
@param SocketOrBoneName Название отслеживаемой кости/держателя.
@param ReferenceSocketOrBone Название кости/держателя, используемого в качестве опорного кадра (или "None", если опорный кадр отсутствует, в таком случае == пространство мира).
@param SocketSpace Пространство, используемое для этих двух держателей/костей
@param OffsetInBoneSpace Относительное положение в пространстве кости/держателя для отслеживания во времени.
@param History История для хранения данных.
@param NumberOfSamples Количество образцов для истории. Чем больше образцов, тем плавнее изменяется скорость.
@param VelocityMin Минимальная скорость для нормализации (если минимальное и максимальное значения равны 0, нормализация отключена)
@param VelocityMax Максимальная скорость для нормализации (если минимальное и максимальное значения равны 0, нормализация отключена)
@param EasingType Используемая функция сглаживания
@param CustomCurve Кривая, используемая при выборе типа сглаживания "Пользовательская"

Результат — `` float ``.

Категория — Animation|Utilities.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DeltaSeconds `` | `` float `` | — | — |
| `` Component `` | `` USkeletalMeshComponent* `` | — | — |
| `` SocketOrBoneName `` | `` FName `` | const | — |
| `` ReferenceSocketOrBone `` | `` FName `` | const | — |
| `` SocketSpace `` | `` TEnumAsByte<ERelativeTransformSpace> `` | — | — |
| `` OffsetInBoneSpace `` | `` FVector `` | — | — |
| `` History `` | `` FPositionHistory `` | out, reference | — |
| `` NumberOfSamples `` | `` int32 `` | — | — |
| `` VelocityMin `` | `` float `` | — | — |
| `` VelocityMax `` | `` float `` | — | — |
| `` EasingType `` | `` EEasingFuncType `` | — | — |
| `` CustomCurve `` | `` FRuntimeFloatCurve `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.KismetAnimationLibrary:K2_CalculateVelocityFromSockets ``

## `` KismetAnimationLibrary:K2_DirectionBetweenSockets ``

Вычисляет направление между двумя костями / держателями.

@param Component Компонент скелета, в котором выполняется поиск держателей / костей
@param SocketOrBoneNameFrom Название первого держателя / кости
@param SocketOrBoneNameTo Название второго держателя / кости

Результат — `` FVector ``.

Категория — Animation|Utilities.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Component `` | `` USkeletalMeshComponent* `` | const | — |
| `` SocketOrBoneNameFrom `` | `` FName `` | const | — |
| `` SocketOrBoneNameTo `` | `` FName `` | const | — |

`` /Script/AnimGraphRuntime.KismetAnimationLibrary:K2_DirectionBetweenSockets ``

## `` KismetAnimationLibrary:K2_DistanceBetweenTwoSocketsAndMapRange ``

Вычисляет расстояние между двумя костями/держателями и может преобразовать диапазон.

@param Component Компонент скелета, в котором выполняется поиск держателей / костей
@param SocketOrBoneNameA Название первой кости / держателя
@param SocketSpaceA Пространство для первого держателя / кости
@param SocketOrBoneNameB Название второго держателя / кости
@param SocketSpaceB Пространство для второго держателя / кости
@param bRemapRange Если true, расстояние будет пересчитано с использованием параметров диапазона
@param InRangeMin Минимум входного диапазона (обычно == 0.0)
@param InRangeMax Максимум входного диапазона (макс. ожидаемое расстояние)
@param OutRangeMin Минимум выходного диапазона (обычно == 0.0)
@param OutRangeMax Максимум выходного диапазона (обычно == 1.0)

Результат — `` float ``.

Категория — Animation|Utilities.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Component `` | `` USkeletalMeshComponent* `` | const | — |
| `` SocketOrBoneNameA `` | `` FName `` | const | — |
| `` SocketSpaceA `` | `` TEnumAsByte<ERelativeTransformSpace> `` | — | — |
| `` SocketOrBoneNameB `` | `` FName `` | const | — |
| `` SocketSpaceB `` | `` TEnumAsByte<ERelativeTransformSpace> `` | — | — |
| `` bRemapRange `` | `` bool `` | — | — |
| `` InRangeMin `` | `` float `` | — | — |
| `` InRangeMax `` | `` float `` | — | — |
| `` OutRangeMin `` | `` float `` | — | — |
| `` OutRangeMax `` | `` float `` | — | — |

`` /Script/AnimGraphRuntime.KismetAnimationLibrary:K2_DistanceBetweenTwoSocketsAndMapRange ``

## `` KismetAnimationLibrary:K2_EndProfilingTimer ``

Эта функция завершает измерение диапазона профилирования и при необходимости регистрирует результат

@param bLog Если true, результат регистрируется в OutputLog
@param LogPrefix Префикс, используемый для журнала
@result Затраченное время в миллисекундах

Результат — `` float ``.

Категория — Animation|Utilities.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bLog `` | `` bool `` | — | `` true `` |
| `` LogPrefix `` | `` FString `` | — | — |

`` /Script/AnimGraphRuntime.KismetAnimationLibrary:K2_EndProfilingTimer ``

## `` KismetAnimationLibrary:K2_LookAt ``

Вычисляет преобразование, при котором локальная ось "смотрит" на целевое положение.

@param CurrentTransform Входное преобразование для изменения
@param TargetPosition Положение, на которое должно быть направлено преобразование
@param LookAtVector Локальный вектор для выравнивания с целью
@param bUseUpVector Если true, lookat также выполнит вращение с закруткой
@param UpVector Позиция для использования в качестве цели для вектора, направленного вверх (используется только если bUseUpVector активирован)
@param ClampConeInDegree Ограничение, позволяющее lookat вращаться только на величину, определённую значением с плавающей запятой

Результат — `` FTransform ``.

Категория — Animation|Utilities.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CurrentTransform `` | `` FTransform `` | out, reference, const | — |
| `` TargetPosition `` | `` FVector `` | out, reference, const | — |
| `` LookAtVector `` | `` FVector `` | — | — |
| `` bUseUpVector `` | `` bool `` | — | — |
| `` UpVector `` | `` FVector `` | — | — |
| `` ClampConeInDegree `` | `` float `` | — | — |

`` /Script/AnimGraphRuntime.KismetAnimationLibrary:K2_LookAt ``

## `` KismetAnimationLibrary:K2_MakePerlinNoiseAndRemap ``

Эта функция создаёт шум Перлина для одного числа с плавающей запятой, а затем привязывает диапазон к RangeOut

@param Value Входное значение для функции шума
@param RangeOutMin Минимум выходного диапазона
@param RangeOutMax Максимум выходного диапазона

Результат — `` float ``.

Категория — Animation|Utilities.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Value `` | `` float `` | — | — |
| `` RangeOutMin `` | `` float `` | — | — |
| `` RangeOutMax `` | `` float `` | — | — |

`` /Script/AnimGraphRuntime.KismetAnimationLibrary:K2_MakePerlinNoiseAndRemap ``

## `` KismetAnimationLibrary:K2_MakePerlinNoiseVectorAndRemap ``

Эта функция создаёт шум Перлина, введённый по осям X, Y, Z, который распределяется по диапазону в RangeOut и выводится на каналы OutX, OutY, OutZ.

@param X Компонент X для входного положения шума
@param Y Компонент Y для входного положения шума
@param Z Компонент Z для входного положения шума
@param RangeOutMinX Минимальное значение выходного диапазона для компонента X
@param RangeOutMaxX Максимальное значение выходного диапазона для компонента X
@param RangeOutMinY Минимальное значение выходного диапазона для компонента Y
@param RangeOutMaxY Максимальное значение выходного диапазона для компонента Y
@param RangeOutMinZ Минимальное значение выходного диапазона для компонента Z
@param RangeOutMaxZ Максимальное значение выходного диапазона для компонента Z

Результат — `` FVector ``.

Категория — Animation|Utilities.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` X `` | `` float `` | — | — |
| `` Y `` | `` float `` | — | — |
| `` Z `` | `` float `` | — | — |
| `` RangeOutMinX `` | `` float `` | — | — |
| `` RangeOutMaxX `` | `` float `` | — | — |
| `` RangeOutMinY `` | `` float `` | — | — |
| `` RangeOutMaxY `` | `` float `` | — | — |
| `` RangeOutMinZ `` | `` float `` | — | — |
| `` RangeOutMaxZ `` | `` float `` | — | — |

`` /Script/AnimGraphRuntime.KismetAnimationLibrary:K2_MakePerlinNoiseVectorAndRemap ``

## `` KismetAnimationLibrary:K2_StartProfilingTimer ``

Эта функция запускает измерение времени для диапазона профилирования

Результат — `` void ``.

Категория — Animation|Utilities.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/AnimGraphRuntime.KismetAnimationLibrary:K2_StartProfilingTimer ``

## `` KismetAnimationLibrary:K2_TwoBoneIK ``

Вычисляет преобразование двух костей с использованием инверсной кинематики.

@param RootPos Ввод позиции корня цепочки из двух костей
@param JointPos Ввод позиции центра (локтя) цепочки из двух костей
@param EndPos Ввод позиции конца (запястья) цепочки из двух костей
@param JointTarget Цель с ИК, которую должна достичь запись
@param Effector Позиция целевого эффектора цепочки с ИК.
@param OutJointPos Получаемая позиция центра (локоть)
@param OutEndPos Получаемая позиция конца (запястье)
@param bAllowStretching Если true, растяжение костей разрешено
@param StartStretchRatio Соотношение, при котором должно начинаться растяжение костей. Чем выше значение, тем позднее начнётся растяжение.
@param MaxStretchScale Максимальный множитель растяжения.

Результат — `` void ``.

Категория — Animation|Utilities.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RootPos `` | `` FVector `` | out, reference, const | — |
| `` JointPos `` | `` FVector `` | out, reference, const | — |
| `` EndPos `` | `` FVector `` | out, reference, const | — |
| `` JointTarget `` | `` FVector `` | out, reference, const | — |
| `` Effector `` | `` FVector `` | out, reference, const | — |
| `` OutJointPos `` | `` FVector `` | out | — |
| `` OutEndPos `` | `` FVector `` | out | — |
| `` bAllowStretching `` | `` bool `` | — | — |
| `` StartStretchRatio `` | `` float `` | — | — |
| `` MaxStretchScale `` | `` float `` | — | — |

`` /Script/AnimGraphRuntime.KismetAnimationLibrary:K2_TwoBoneIK ``

## `` LayeredBoneBlendLibrary:ConvertToLayeredBlendPerBonePure ``

Получить контекст послойного смешивания костей из контекста узла анимации (чистый).

Результат — `` void ``.

Категория — Layered Bone Blend.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FAnimNodeReference `` | out, reference, const | — |
| `` LayeredBoneBlend `` | `` FLayeredBoneBlendReference `` | out | — |
| `` Result `` | `` bool `` | out | — |

`` /Script/AnimGraphRuntime.LayeredBoneBlendLibrary:ConvertToLayeredBlendPerBonePure ``

## `` LayeredBoneBlendLibrary:ConvertToLayeredBoneBlend ``

Получить контекст послойного смешивания костей из контекста узла анимации.

Результат — `` FLayeredBoneBlendReference ``.

Категория — Layered Bone Blend.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FAnimNodeReference `` | out, reference, const | — |
| `` Result `` | `` EAnimNodeReferenceConversionResult `` | out | — |

`` /Script/AnimGraphRuntime.LayeredBoneBlendLibrary:ConvertToLayeredBoneBlend ``

## `` LayeredBoneBlendLibrary:GetNumPoses ``

Получить количество поз, которые имеет узел послойного смешивания костей (не включая базовую позу)

Результат — `` int32 ``.

Категория — Layered Bone Blend.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LayeredBoneBlend `` | `` FLayeredBoneBlendReference `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.LayeredBoneBlendLibrary:GetNumPoses ``

## `` LayeredBoneBlendLibrary:SetBlendMask ``

Устанавливает используемую в настоящее время маску смешивания для смешанной входной позы по названию.
@param       UpdateContext           Контекст обновления для использования. Используется для извлечения текущего скелета, из которого маска смешивания получается как производная
@param       LayeredBoneBlend        Ссылка на узел
@param       PoseIndex                       Индекс позы, для которой устанавливается маска смешивания
@param       BlendMaskName   Название используемой маски смешивания

Результат — `` FLayeredBoneBlendReference ``.

Категория — Layered Bone Blend.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` UpdateContext `` | `` FAnimUpdateContext `` | out, reference, const | — |
| `` LayeredBoneBlend `` | `` FLayeredBoneBlendReference `` | out, reference, const | — |
| `` PoseIndex `` | `` int32 `` | — | — |
| `` BlendMaskName `` | `` FName `` | — | — |

`` /Script/AnimGraphRuntime.LayeredBoneBlendLibrary:SetBlendMask ``

## `` LinkedAnimGraphLibrary:ConvertToLinkedAnimGraph ``

Получить ссылку на связанную блок-схему анимации из ссылки на узел анимации

Результат — `` FLinkedAnimGraphReference ``.

Категория — Animation|Linked Anim Graphs.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FAnimNodeReference `` | out, reference, const | — |
| `` Result `` | `` EAnimNodeReferenceConversionResult `` | out | — |

`` /Script/AnimGraphRuntime.LinkedAnimGraphLibrary:ConvertToLinkedAnimGraph ``

## `` LinkedAnimGraphLibrary:ConvertToLinkedAnimGraphPure ``

Получить ссылку на связанную блок-схему анимации из ссылки на узел анимации (чистой)

Результат — `` void ``.

Категория — Animation|Linked Anim Graphs.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FAnimNodeReference `` | out, reference, const | — |
| `` LinkedAnimGraph `` | `` FLinkedAnimGraphReference `` | out | — |
| `` Result `` | `` bool `` | out | — |

`` /Script/AnimGraphRuntime.LinkedAnimGraphLibrary:ConvertToLinkedAnimGraphPure ``

## `` LinkedAnimGraphLibrary:GetLinkedAnimInstance ``

Получает связанный экземпляр, для которого этот узел является хостом. Если узел не является хостом для экземпляра, функция HasLinkedAnimInstance возвращает false

Результат — `` UAnimInstance* ``.

Категория — Animation|Linked Anim Graphs.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FLinkedAnimGraphReference `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.LinkedAnimGraphLibrary:GetLinkedAnimInstance ``

## `` LinkedAnimGraphLibrary:HasLinkedAnimInstance ``

Возвращает сведения о том, является ли узел хостом для экземпляра (например связанный граф анимации или слой)

Результат — `` bool ``.

Категория — Animation|Linked Anim Graphs.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FLinkedAnimGraphReference `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.LinkedAnimGraphLibrary:HasLinkedAnimInstance ``

## `` MirrorAnimLibrary:ConvertToMirrorNode ``

Получить контекст узла зеркального отображения из контекста узла анимации

Результат — `` FMirrorAnimNodeReference ``.

Категория — Animation|Mirroring.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FAnimNodeReference `` | out, reference, const | — |
| `` Result `` | `` EAnimNodeReferenceConversionResult `` | out | — |

`` /Script/AnimGraphRuntime.MirrorAnimLibrary:ConvertToMirrorNode ``

## `` MirrorAnimLibrary:ConvertToMirrorNodePure ``

Получить контекст зеркального отображения из контекста узла анимации (чистое значение)

Результат — `` void ``.

Категория — Animation|Mirroring.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FAnimNodeReference `` | out, reference, const | — |
| `` MirrorNode `` | `` FMirrorAnimNodeReference `` | out | — |
| `` Result `` | `` bool `` | out | — |

`` /Script/AnimGraphRuntime.MirrorAnimLibrary:ConvertToMirrorNodePure ``

## `` MirrorAnimLibrary:GetMirror ``

Получить зеркальное состояние

Результат — `` bool ``.

Категория — Animation|Mirroring.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MirrorNode `` | `` FMirrorAnimNodeReference `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.MirrorAnimLibrary:GetMirror ``

## `` MirrorAnimLibrary:GetMirrorDataTable ``

Получить элемент MirrorDataTable, используемый для зеркального отображения

Результат — `` UMirrorDataTable* ``.

Категория — Animation|Mirroring.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MirrorNode `` | `` FMirrorAnimNodeReference `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.MirrorAnimLibrary:GetMirrorDataTable ``

## `` MirrorAnimLibrary:GetMirrorTransitionBlendTime ``

Узнать, как долго будет происходить смешивание с помощью инерциализации при переключении зеркального состояния

Результат — `` float ``.

Категория — Animation|Mirroring.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MirrorNode `` | `` FMirrorAnimNodeReference `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.MirrorAnimLibrary:GetMirrorTransitionBlendTime ``

## `` MirrorAnimLibrary:SetMirror ``

Задать зеркальное состояние

Результат — `` FMirrorAnimNodeReference ``.

Категория — Animation|Mirroring.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MirrorNode `` | `` FMirrorAnimNodeReference `` | out, reference, const | — |
| `` bInMirror `` | `` bool `` | — | — |

`` /Script/AnimGraphRuntime.MirrorAnimLibrary:SetMirror ``

## `` MirrorAnimLibrary:SetMirrorTransitionBlendTime ``

Задать, как долго будет происходить смешивание с помощью инерциализации при переключении зеркального состояния

Результат — `` FMirrorAnimNodeReference ``.

Категория — Animation|Mirroring.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MirrorNode `` | `` FMirrorAnimNodeReference `` | out, reference, const | — |
| `` InBlendTime `` | `` float `` | — | — |

`` /Script/AnimGraphRuntime.MirrorAnimLibrary:SetMirrorTransitionBlendTime ``

## `` ModifyCurveAnimLibrary:ConvertToModifyCurveNode ``

Получить контекст узла изменения кривых из контекста узла анимации

Результат — `` FModifyCurveAnimNodeReference ``.

Категория — Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FAnimNodeReference `` | out, reference, const | — |
| `` Result `` | `` EAnimNodeReferenceConversionResult `` | out | — |

`` /Script/AnimGraphRuntime.ModifyCurveAnimLibrary:ConvertToModifyCurveNode ``

## `` ModifyCurveAnimLibrary:ConvertToModifyCurveNodePure ``

Получить контекст изменения кривых из контекста узла анимации (чистое значение)

Результат — `` void ``.

Категория — Animation.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FAnimNodeReference `` | out, reference, const | — |
| `` ModifyCurveNode `` | `` FModifyCurveAnimNodeReference `` | out | — |
| `` Result `` | `` bool `` | out | — |

`` /Script/AnimGraphRuntime.ModifyCurveAnimLibrary:ConvertToModifyCurveNodePure ``

## `` ModifyCurveAnimLibrary:GetAlpha ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ModifyCurveNode `` | `` FModifyCurveAnimNodeReference `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.ModifyCurveAnimLibrary:GetAlpha ``

## `` ModifyCurveAnimLibrary:GetApplyMode ``

В метаданных движка назначение этой функции не описано.

Результат — `` EModifyCurveApplyMode ``.

Категория — Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ModifyCurveNode `` | `` FModifyCurveAnimNodeReference `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.ModifyCurveAnimLibrary:GetApplyMode ``

## `` ModifyCurveAnimLibrary:SetAlpha ``

В метаданных движка назначение этой функции не описано.

Результат — `` FModifyCurveAnimNodeReference ``.

Категория — Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ModifyCurveNode `` | `` FModifyCurveAnimNodeReference `` | out, reference, const | — |
| `` InAlpha `` | `` float `` | — | — |

`` /Script/AnimGraphRuntime.ModifyCurveAnimLibrary:SetAlpha ``

## `` ModifyCurveAnimLibrary:SetApplyMode ``

В метаданных движка назначение этой функции не описано.

Результат — `` FModifyCurveAnimNodeReference ``.

Категория — Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ModifyCurveNode `` | `` FModifyCurveAnimNodeReference `` | out, reference, const | — |
| `` InMode `` | `` EModifyCurveApplyMode `` | — | — |

`` /Script/AnimGraphRuntime.ModifyCurveAnimLibrary:SetApplyMode ``

## `` ModifyCurveAnimLibrary:SetCurveMap ``

В метаданных движка назначение этой функции не описано.

Результат — `` FModifyCurveAnimNodeReference ``.

Категория — Animation.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ModifyCurveNode `` | `` FModifyCurveAnimNodeReference `` | out, reference, const | — |
| `` InCurveMap `` | `` TMap<FName,float> `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.ModifyCurveAnimLibrary:SetCurveMap ``

## `` OnMontagePlayDelegate__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NotifyName `` | `` FName `` | — | — |

`` /Script/AnimGraphRuntime.OnMontagePlayDelegate__DelegateSignature ``

## `` PlayMontageCallbackProxy:CreateProxyObjectForPlayMontage ``

Вызывается для внутреннего выполнения запроса

Результат — `` UPlayMontageCallbackProxy* ``.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSkeletalMeshComponent `` | `` USkeletalMeshComponent* `` | — | — |
| `` MontageToPlay `` | `` UAnimMontage* `` | — | — |
| `` PlayRate `` | `` float `` | — | `` 1.000000 `` |
| `` StartingPosition `` | `` float `` | — | `` 0.000000 `` |
| `` StartingSection `` | `` FName `` | — | `` None `` |
| `` bShouldStopAllMontages `` | `` bool `` | — | `` true `` |

`` /Script/AnimGraphRuntime.PlayMontageCallbackProxy:CreateProxyObjectForPlayMontage ``

## `` PlayMontageCallbackProxy:OnMontageBlendingOut ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Protected.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Montage `` | `` UAnimMontage* `` | — | — |
| `` bInterrupted `` | `` bool `` | — | — |

`` /Script/AnimGraphRuntime.PlayMontageCallbackProxy:OnMontageBlendingOut ``

## `` PlayMontageCallbackProxy:OnMontageEnded ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Protected.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Montage `` | `` UAnimMontage* `` | — | — |
| `` bInterrupted `` | `` bool `` | — | — |

`` /Script/AnimGraphRuntime.PlayMontageCallbackProxy:OnMontageEnded ``

## `` PlayMontageCallbackProxy:OnNotifyBeginReceived ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Protected, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NotifyName `` | `` FName `` | — | — |
| `` BranchingPointNotifyPayload `` | `` FBranchingPointNotifyPayload `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.PlayMontageCallbackProxy:OnNotifyBeginReceived ``

## `` PlayMontageCallbackProxy:OnNotifyEndReceived ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Protected, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NotifyName `` | `` FName `` | — | — |
| `` BranchingPointNotifyPayload `` | `` FBranchingPointNotifyPayload `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.PlayMontageCallbackProxy:OnNotifyEndReceived ``

## `` SequenceEvaluatorLibrary:AdvanceTime ``

Увеличивает текущее накопленное время анализатора последовательностей

Результат — `` FSequenceEvaluatorReference ``.

Категория — Animation|Sequences.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` UpdateContext `` | `` FAnimUpdateContext `` | out, reference, const | — |
| `` SequenceEvaluator `` | `` FSequenceEvaluatorReference `` | out, reference, const | — |
| `` PlayRate `` | `` float `` | — | `` 1.000000 `` |

`` /Script/AnimGraphRuntime.SequenceEvaluatorLibrary:AdvanceTime ``

## `` SequenceEvaluatorLibrary:ConvertToSequenceEvaluator ``

Получить контекст расчёта последовательностей из контекста узла анимации

Результат — `` FSequenceEvaluatorReference ``.

Категория — Animation|Sequences.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FAnimNodeReference `` | out, reference, const | — |
| `` Result `` | `` EAnimNodeReferenceConversionResult `` | out | — |

`` /Script/AnimGraphRuntime.SequenceEvaluatorLibrary:ConvertToSequenceEvaluator ``

## `` SequenceEvaluatorLibrary:ConvertToSequenceEvaluatorPure ``

Получить контекст расчёта последовательностей из контекста узла анимации (чистое значение)

Результат — `` void ``.

Категория — Animation|Sequences.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FAnimNodeReference `` | out, reference, const | — |
| `` SequenceEvaluator `` | `` FSequenceEvaluatorReference `` | out | — |
| `` Result `` | `` bool `` | out | — |

`` /Script/AnimGraphRuntime.SequenceEvaluatorLibrary:ConvertToSequenceEvaluatorPure ``

## `` SequenceEvaluatorLibrary:GetAccumulatedTime ``

Получить текущее накопленное время средства расчёта последовательностей

Результат — `` float ``.

Категория — Sequence Evaluator.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SequenceEvaluator `` | `` FSequenceEvaluatorReference `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.SequenceEvaluatorLibrary:GetAccumulatedTime ``

## `` SequenceEvaluatorLibrary:GetSequence ``

Получить текущую последовательность средства расчёта последовательностей

Результат — `` UAnimSequenceBase* ``.

Категория — Sequence Evaluator.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SequenceEvaluator `` | `` FSequenceEvaluatorReference `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.SequenceEvaluatorLibrary:GetSequence ``

## `` SequenceEvaluatorLibrary:SetExplicitFrame ``

Установить текущее накопленное время анализатора последовательностей с использованием номера кадра

Результат — `` FSequenceEvaluatorReference ``.

Категория — Animation|Sequences.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SequenceEvaluator `` | `` FSequenceEvaluatorReference `` | out, reference, const | — |
| `` Frame `` | `` int32 `` | — | — |

`` /Script/AnimGraphRuntime.SequenceEvaluatorLibrary:SetExplicitFrame ``

## `` SequenceEvaluatorLibrary:SetExplicitTime ``

Установить текущее накопленное время расчёта последовательностей

Результат — `` FSequenceEvaluatorReference ``.

Категория — Animation|Sequences.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SequenceEvaluator `` | `` FSequenceEvaluatorReference `` | out, reference, const | — |
| `` Time `` | `` float `` | — | — |

`` /Script/AnimGraphRuntime.SequenceEvaluatorLibrary:SetExplicitTime ``

## `` SequenceEvaluatorLibrary:SetSequence ``

Установить текущую последовательность расчёта последовательностей

Результат — `` FSequenceEvaluatorReference ``.

Категория — Animation|Sequences.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SequenceEvaluator `` | `` FSequenceEvaluatorReference `` | out, reference, const | — |
| `` Sequence `` | `` UAnimSequenceBase* `` | — | — |

`` /Script/AnimGraphRuntime.SequenceEvaluatorLibrary:SetSequence ``

## `` SequenceEvaluatorLibrary:SetSequenceWithInertialBlending ``

Установить текущую последовательность расчёта последовательностей с временем инерционного смешивания

Результат — `` FSequenceEvaluatorReference ``.

Категория — Animation|Sequences.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` UpdateContext `` | `` FAnimUpdateContext `` | out, reference, const | — |
| `` SequenceEvaluator `` | `` FSequenceEvaluatorReference `` | out, reference, const | — |
| `` Sequence `` | `` UAnimSequenceBase* `` | — | — |
| `` BlendTime `` | `` float `` | — | `` 0.200000 `` |

`` /Script/AnimGraphRuntime.SequenceEvaluatorLibrary:SetSequenceWithInertialBlending ``

## `` SequencePlayerLibrary:ComputePlayRateFromDuration ``

Возвращает скорость воспроизведения для предоставления при воспроизведении этой анимации, если необходимо выбрать определённую длительность анимации

Результат — `` float ``.

Категория — Animation|Sequences.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SequencePlayer `` | `` FSequencePlayerReference `` | out, reference, const | — |
| `` Duration `` | `` float `` | — | `` 1.000000 `` |

`` /Script/AnimGraphRuntime.SequencePlayerLibrary:ComputePlayRateFromDuration ``

## `` SequencePlayerLibrary:ConvertToSequencePlayer ``

Получить контекст плеера последовательностей из контекста узла анимации

Результат — `` FSequencePlayerReference ``.

Категория — Animation|Sequences.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FAnimNodeReference `` | out, reference, const | — |
| `` Result `` | `` EAnimNodeReferenceConversionResult `` | out | — |

`` /Script/AnimGraphRuntime.SequencePlayerLibrary:ConvertToSequencePlayer ``

## `` SequencePlayerLibrary:ConvertToSequencePlayerPure ``

Получить контекст плеера последовательностей из контекста узла анимации (чистый)

Результат — `` void ``.

Категория — Animation|Sequences.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FAnimNodeReference `` | out, reference, const | — |
| `` SequencePlayer `` | `` FSequencePlayerReference `` | out | — |
| `` Result `` | `` bool `` | out | — |

`` /Script/AnimGraphRuntime.SequencePlayerLibrary:ConvertToSequencePlayerPure ``

## `` SequencePlayerLibrary:GetAccumulatedTime ``

Получает текущее накопленное время плеера последовательностей

Результат — `` float ``.

Категория — Animation|Sequences.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SequencePlayer `` | `` FSequencePlayerReference `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.SequencePlayerLibrary:GetAccumulatedTime ``

## `` SequencePlayerLibrary:GetLoopAnimation ``

Получить состояние зацикливания плеера последовательностей

Результат — `` bool ``.

Категория — Animation|Sequences.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SequencePlayer `` | `` FSequencePlayerReference `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.SequencePlayerLibrary:GetLoopAnimation ``

## `` SequencePlayerLibrary:GetPlayRate ``

Получить скорость воспроизведения плеера последовательностей

Результат — `` float ``.

Категория — Animation|Sequences.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SequencePlayer `` | `` FSequencePlayerReference `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.SequencePlayerLibrary:GetPlayRate ``

## `` SequencePlayerLibrary:GetSequence ``

Получить текущую последовательность плеера последовательностей. НЕ ПОДДЕРЖИВАЕТСЯ. Используйте чистую версию

Результат — `` FSequencePlayerReference ``.

Категория — Animation|Sequences.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SequencePlayer `` | `` FSequencePlayerReference `` | out, reference, const | — |
| `` SequenceBase `` | `` UAnimSequenceBase* `` | out, reference | — |

`` /Script/AnimGraphRuntime.SequencePlayerLibrary:GetSequence ``

## `` SequencePlayerLibrary:GetSequencePure ``

Получить текущую последовательность плеера последовательностей

Результат — `` UAnimSequenceBase* ``.

Категория — Animation|Sequences.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SequencePlayer `` | `` FSequencePlayerReference `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.SequencePlayerLibrary:GetSequencePure ``

## `` SequencePlayerLibrary:GetStartPosition ``

Получить начальное положение плеера последовательностей

Результат — `` float ``.

Категория — Animation|Sequences.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SequencePlayer `` | `` FSequencePlayerReference `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.SequencePlayerLibrary:GetStartPosition ``

## `` SequencePlayerLibrary:SetAccumulatedTime ``

Установить текущее накопленное время плеера последовательностей

Результат — `` FSequencePlayerReference ``.

Категория — Animation|Sequences.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SequencePlayer `` | `` FSequencePlayerReference `` | out, reference, const | — |
| `` Time `` | `` float `` | — | — |

`` /Script/AnimGraphRuntime.SequencePlayerLibrary:SetAccumulatedTime ``

## `` SequencePlayerLibrary:SetPlayRate ``

Установить скорость воспроизведения плеера последовательностей

Результат — `` FSequencePlayerReference ``.

Категория — Animation|Sequences.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SequencePlayer `` | `` FSequencePlayerReference `` | out, reference, const | — |
| `` PlayRate `` | `` float `` | — | — |

`` /Script/AnimGraphRuntime.SequencePlayerLibrary:SetPlayRate ``

## `` SequencePlayerLibrary:SetSequence ``

Установить текущую последовательность плеера последовательностей

Результат — `` FSequencePlayerReference ``.

Категория — Animation|Sequences.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SequencePlayer `` | `` FSequencePlayerReference `` | out, reference, const | — |
| `` Sequence `` | `` UAnimSequenceBase* `` | — | — |

`` /Script/AnimGraphRuntime.SequencePlayerLibrary:SetSequence ``

## `` SequencePlayerLibrary:SetSequenceWithInertialBlending ``

Установить текущую последовательность в проигрывателе последовательностей с временем инерционного смешивания

Результат — `` FSequencePlayerReference ``.

Категория — Animation|Sequences.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` UpdateContext `` | `` FAnimUpdateContext `` | out, reference, const | — |
| `` SequencePlayer `` | `` FSequencePlayerReference `` | out, reference, const | — |
| `` Sequence `` | `` UAnimSequenceBase* `` | — | — |
| `` BlendTime `` | `` float `` | — | `` 0.200000 `` |

`` /Script/AnimGraphRuntime.SequencePlayerLibrary:SetSequenceWithInertialBlending ``

## `` SequencePlayerLibrary:SetStartPosition ``

Установить начальное положение плеера последовательностей.
Если это параметр вызывается при актуальности или при исходном обновлении, то он должен сопровождаться вызовом
SetAccumulatedTime для достижения необходимого эффекта сброса времени воспроизведения плеера последовательности.

Результат — `` FSequencePlayerReference ``.

Категория — Animation|Sequences.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SequencePlayer `` | `` FSequencePlayerReference `` | out, reference, const | — |
| `` StartPosition `` | `` float `` | — | — |

`` /Script/AnimGraphRuntime.SequencePlayerLibrary:SetStartPosition ``

## `` SequencerAnimationOverride:AllowsCinematicOverride ``

Эта схема с анимацией разрешает/запрещает Sequencer переопределять этот экземпляр анимации и заменять его во время воспроизведения Sequencer.

Результат — `` bool ``.

Категория — Sequencer.

Флаги — RequiredAPI, Native, Event, Public, BlueprintEvent, Const.

`` /Script/AnimGraphRuntime.SequencerAnimationOverride:AllowsCinematicOverride ``

## `` SequencerAnimationOverride:GetSequencerAnimSlotNames ``

Должна возвращать список допустимых названий ячеек для вывода в Sequencer в случае, если Sequencer запрещено переопределять экземпляр анимации.
Выбирается пользователем в выпадающем списке в свойствах раздела скелетной анимации. Название должно быть описательным, так как в некоторых контекстах (UEFN) пользователь
не сможет просмотреть саму схему с анимацией, чтобы понять поведение ячейки при смешивании.

Результат — `` TArray<FName> ``.

Категория — Sequencer.

Флаги — RequiredAPI, Native, Event, Public, BlueprintEvent, Const.

`` /Script/AnimGraphRuntime.SequencerAnimationOverride:GetSequencerAnimSlotNames ``

## `` SkeletalControlLibrary:ConvertToSkeletalControl ``

Получить элемент управления скелетом из узла анимации

Результат — `` FSkeletalControlReference ``.

Категория — Animation|Skeletal Controls.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FAnimNodeReference `` | out, reference, const | — |
| `` Result `` | `` EAnimNodeReferenceConversionResult `` | out | — |

`` /Script/AnimGraphRuntime.SkeletalControlLibrary:ConvertToSkeletalControl ``

## `` SkeletalControlLibrary:ConvertToSkeletalControlPure ``

Получить элемент управления скелетом из узла анимации (чистый)

Результат — `` void ``.

Категория — Animation|Skeletal Controls.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Node `` | `` FAnimNodeReference `` | out, reference, const | — |
| `` SkeletalControl `` | `` FSkeletalControlReference `` | out | — |
| `` Result `` | `` bool `` | out | — |

`` /Script/AnimGraphRuntime.SkeletalControlLibrary:ConvertToSkeletalControlPure ``

## `` SkeletalControlLibrary:GetAlpha ``

Получить значение альфа для этого управления скелета

Результат — `` float ``.

Категория — Animation|Skeletal Controls.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalControl `` | `` FSkeletalControlReference `` | out, reference, const | — |

`` /Script/AnimGraphRuntime.SkeletalControlLibrary:GetAlpha ``

## `` SkeletalControlLibrary:SetAlpha ``

Установить значение альфа для этого управления скелета

Результат — `` FSkeletalControlReference ``.

Категория — Animation|Skeletal Controls.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalControl `` | `` FSkeletalControlReference `` | out, reference, const | — |
| `` Alpha `` | `` float `` | — | — |

`` /Script/AnimGraphRuntime.SkeletalControlLibrary:SetAlpha ``

