# StateTreeModule

[Все модули](README.md)

## `` StateTree:K2_GetExtension ``

Найти первое расширение требуемого типа.

Результат — `` UStateTreeExtension* ``.

Категория — StateTree|Extension.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ExtensionType `` | `` TSubclassOf<UStateTreeExtension> `` | — | — |

`` /Script/StateTreeModule.StateTree:K2_GetExtension ``

## `` StateTreeConditionBlueprintBase:ReceiveTestCondition ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — RequiredAPI, Event, Public, BlueprintEvent, Const.

`` /Script/StateTreeModule.StateTreeConditionBlueprintBase:ReceiveTestCondition ``

## `` StateTreeConsiderationBlueprintBase:ReceiveGetScore ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Флаги — RequiredAPI, Event, Public, BlueprintEvent, Const.

`` /Script/StateTreeModule.StateTreeConsiderationBlueprintBase:ReceiveGetScore ``

## `` StateTreeDynamicDelegate__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Public, Delegate.

`` /Script/StateTreeModule.StateTreeDynamicDelegate__DelegateSignature ``

## `` StateTreeEvaluatorBlueprintBase:ReceiveTick ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — RequiredAPI, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DeltaTime `` | `` float `` | const | — |

`` /Script/StateTreeModule.StateTreeEvaluatorBlueprintBase:ReceiveTick ``

## `` StateTreeEvaluatorBlueprintBase:ReceiveTreeStart ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — RequiredAPI, Event, Public, BlueprintEvent.

`` /Script/StateTreeModule.StateTreeEvaluatorBlueprintBase:ReceiveTreeStart ``

## `` StateTreeEvaluatorBlueprintBase:ReceiveTreeStop ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — RequiredAPI, Event, Public, BlueprintEvent.

`` /Script/StateTreeModule.StateTreeEvaluatorBlueprintBase:ReceiveTreeStop ``

## `` StateTreeFunctionLibrary:K2_GetParametersProperty ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — StateTree|Reference.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Reference `` | `` FStateTreeReference `` | out, reference, const | — |
| `` PropertyID `` | `` FGuid `` | — | — |
| `` ReturnValue `` | `` int32 `` | out | — |

`` /Script/StateTreeModule.StateTreeFunctionLibrary:K2_GetParametersProperty ``

## `` StateTreeFunctionLibrary:K2_SetParametersProperty ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — StateTree|Reference.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Reference `` | `` FStateTreeReference `` | out, reference | — |
| `` PropertyID `` | `` FGuid `` | — | — |
| `` NewValue `` | `` int32 `` | out, reference, const | — |

`` /Script/StateTreeModule.StateTreeFunctionLibrary:K2_SetParametersProperty ``

## `` StateTreeFunctionLibrary:MakeStateTreeReference ``

В метаданных движка назначение этой функции не описано.

Результат — `` FStateTreeReference ``.

Категория — StateTree|Reference.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StateTree `` | `` UStateTree* `` | — | — |

`` /Script/StateTreeModule.StateTreeFunctionLibrary:MakeStateTreeReference ``

## `` StateTreeFunctionLibrary:SetStateTree ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — StateTree|Reference.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Reference `` | `` FStateTreeReference `` | out, reference | — |
| `` StateTree `` | `` UStateTree* `` | — | — |

`` /Script/StateTreeModule.StateTreeFunctionLibrary:SetStateTree ``

## `` StateTreeNodeBlueprintBase:GetPropertyDescriptionByPropertyName ``

@return текст, описывающий свойство, либо прямое значение, либо описание привязки. Используется для внутренний операций.

Результат — `` FText ``.

Категория — StateTree.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PropertyName `` | `` FName `` | — | — |

`` /Script/StateTreeModule.StateTreeNodeBlueprintBase:GetPropertyDescriptionByPropertyName ``

## `` StateTreeNodeBlueprintBase:GetPropertyReference ``

Возвращает ссылку на выбранное свойство в State Tree.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PropertyRef `` | `` FStateTreeBlueprintPropertyRef `` | out, reference, const | — |

`` /Script/StateTreeModule.StateTreeNodeBlueprintBase:GetPropertyReference ``

## `` StateTreeNodeBlueprintBase:IsPropertyRefValid ``

Возвращает true, если ссылка на выбранное свойство в State Tree доступна.

Результат — `` bool ``.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PropertyRef `` | `` FStateTreeBlueprintPropertyRef `` | out, reference, const | — |

`` /Script/StateTreeModule.StateTreeNodeBlueprintBase:IsPropertyRefValid ``

## `` StateTreeNodeBlueprintBase:ReceiveGetDescription ``

Событие, реализуемое для получения описания узла.

Результат — `` FText ``.

Флаги — RequiredAPI, Event, Protected, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Formatting `` | `` EStateTreeNodeFormatting `` | — | — |

`` /Script/StateTreeModule.StateTreeNodeBlueprintBase:ReceiveGetDescription ``

## `` StateTreeNodeBlueprintBase:RequestTransition ``

Переход состояния запроса.

Результат — `` void ``.

Категория — StateTree.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetState `` | `` FStateTreeStateLink `` | out, reference, const | — |
| `` Priority `` | `` EStateTreeTransitionPriority `` | const | `` Normal `` |

`` /Script/StateTreeModule.StateTreeNodeBlueprintBase:RequestTransition ``

## `` StateTreeNodeBlueprintBase:SendEvent ``

Отправляет событие в StateTree.

Результат — `` void ``.

Категория — StateTree.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Event `` | `` FStateTreeEvent `` | out, reference, const | — |

`` /Script/StateTreeModule.StateTreeNodeBlueprintBase:SendEvent ``

## `` StateTreeTaskBlueprintBase:BindDelegate ``

Регистрирует обратный вызов для слушателя.
Если слушатель был зарегистрирован ранее, то сначала нужно отменить его регистрацию, а затем зарегистрировать снова в новом обратном вызове делегата.
Слушатель привязывается к диспетчеру в редакторе.

Результат — `` void ``.

Категория — StateTree.

Флаги — Final, RequiredAPI, Native, Protected, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Listener `` | `` FStateTreeDelegateListener `` | out, reference, const | — |
| `` Delegate `` | `` FStateTreeDynamicDelegate `` | out, reference, const | — |

`` /Script/StateTreeModule.StateTreeTaskBlueprintBase:BindDelegate ``

## `` StateTreeTaskBlueprintBase:BroadcastDelegate ``

Транслирует диспетчер. Он активирует связанный обратный вызов (связанный с BindDelegate) и связанные переходы.

Результат — `` void ``.

Категория — StateTree.

Флаги — Final, RequiredAPI, Native, Protected, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Dispatcher `` | `` FStateTreeDelegateDispatcher `` | — | — |

`` /Script/StateTreeModule.StateTreeTaskBlueprintBase:BroadcastDelegate ``

## `` StateTreeTaskBlueprintBase:FinishTask ``

Завершить задачу и установить её статус.

Результат — `` void ``.

Категория — StateTree.

Флаги — Final, RequiredAPI, Native, Protected, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSucceeded `` | `` bool `` | const | `` true `` |

`` /Script/StateTreeModule.StateTreeTaskBlueprintBase:FinishTask ``

## `` StateTreeTaskBlueprintBase:ReceiveEnterState ``

В метаданных движка назначение этой функции не описано.

Результат — `` EStateTreeRunStatus ``.

Флаги — RequiredAPI, Event, Public, HasOutParms, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Transition `` | `` FStateTreeTransitionResult `` | out, reference, const | — |

`` /Script/StateTreeModule.StateTreeTaskBlueprintBase:ReceiveEnterState ``

## `` StateTreeTaskBlueprintBase:ReceiveExitState ``

Вызывается при выходе из текущего состояния, когда задача является частью активных состояний.
@param Transition Описывает состояния, вовлечённые в переход

Результат — `` void ``.

Флаги — RequiredAPI, Event, Public, HasOutParms, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Transition `` | `` FStateTreeTransitionResult `` | out, reference, const | — |

`` /Script/StateTreeModule.StateTreeTaskBlueprintBase:ReceiveExitState ``

## `` StateTreeTaskBlueprintBase:ReceiveLatentEnterState ``

Вызывается при входе в новое состояние, когда задача является частью активных состояний.
Для завершения выполнения задачи использовать метод FinishTask(). Завершение состояния определяется завершёнными задачами.

Как правило, GameplayTasks и другие скрытые действия должны срабатывать при наступлении состояния EnterState. При использовании GameplayTasks необходимо
вручную отменить активные задачи в состоянии ExitState, если срок существования GameplayTask связан с задачей State Tree.

@param Transition Описывает состояния, вовлечённые в переход

Результат — `` void ``.

Флаги — RequiredAPI, Event, Public, HasOutParms, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Transition `` | `` FStateTreeTransitionResult `` | out, reference, const | — |

`` /Script/StateTreeModule.StateTreeTaskBlueprintBase:ReceiveLatentEnterState ``

## `` StateTreeTaskBlueprintBase:ReceiveLatentTick ``

Вызывается во время такта State Tree, когда задача находится в активном состоянии.
Для завершения выполнения задачи использовать метод FinishTask(). Завершение состояния определяется завершёнными задачами.

Как правило, запуск GameplayTasks и других скрытых действий следует выполнять в EnterState. Такт инициируется при каждом обновлении (или событии)
и при неаккуратной логической обработке может привести к огромному количеству добавленных задач.
Обычно такт следует использовать для мониторинга, требующего опроса, или для действий, требующих постоянного тактирования.

Примечание: метод вызывается только в том случае, если установлено свойство bShouldCallTick или bShouldCallTickOnlyOnEvents.
@param DeltaTime Время с момента последнего такта StateTree.

Результат — `` void ``.

Флаги — RequiredAPI, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DeltaTime `` | `` float `` | const | — |

`` /Script/StateTreeModule.StateTreeTaskBlueprintBase:ReceiveLatentTick ``

## `` StateTreeTaskBlueprintBase:ReceiveStateCompleted ``

Вызывается сразу после завершения текущего состояния, но перед выбором нового. StateCompleted вызывается в обратном порядке, чтобы распространить состояние на другие задачи,
которые выполнялись ранее в дереве. Обратите внимание, что StateCompleted не вызывается, если условный переход изменяет состояние.
@param CompletionStatus Описывает текущий статус завершённого состояния (успешно/неудачно).
@param CompletedActiveStates Активные состояния на момент завершения.

Результат — `` void ``.

Флаги — RequiredAPI, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CompletionStatus `` | `` EStateTreeRunStatus `` | const | — |
| `` CompletedActiveStates `` | `` FStateTreeActiveStates `` | const | — |

`` /Script/StateTreeModule.StateTreeTaskBlueprintBase:ReceiveStateCompleted ``

## `` StateTreeTaskBlueprintBase:ReceiveTick ``

В метаданных движка назначение этой функции не описано.

Результат — `` EStateTreeRunStatus ``.

Флаги — RequiredAPI, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DeltaTime `` | `` float `` | const | — |

`` /Script/StateTreeModule.StateTreeTaskBlueprintBase:ReceiveTick ``

## `` StateTreeTaskBlueprintBase:UnbindDelegate ``

Отменяет регистрацию границу обратного вызова для слушателя.

Результат — `` void ``.

Категория — StateTree.

Флаги — Final, RequiredAPI, Native, Protected, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Listener `` | `` FStateTreeDelegateListener `` | out, reference, const | — |

`` /Script/StateTreeModule.StateTreeTaskBlueprintBase:UnbindDelegate ``

