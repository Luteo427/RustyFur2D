# Constraints

[Все модули](README.md)

## `` ConstraintSubsystem:OnConstraintAddedToSystem__DelegateSignature ``

Dynamic blueprintable delegates for knowing when a constraints are added or deleted

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mananger `` | `` UConstraintSubsystem* `` | — | — |
| `` Constraint `` | `` UTickableConstraint* `` | — | — |

`` /Script/Constraints.ConstraintSubsystem:OnConstraintAddedToSystem__DelegateSignature ``

## `` ConstraintSubsystem:OnConstraintRemovedFromSystem__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mananger `` | `` UConstraintSubsystem* `` | — | — |
| `` Constraint `` | `` UTickableConstraint* `` | — | — |
| `` bDoNotCompensate `` | `` bool `` | — | — |

`` /Script/Constraints.ConstraintSubsystem:OnConstraintRemovedFromSystem__DelegateSignature ``

## `` ConstraintsManager:OnConstraintAdded__DelegateSignature ``

Dynamic blueprintable delegates for knowing when a constraints are added or deleted

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mananger `` | `` UConstraintsManager* `` | — | — |
| `` Constraint `` | `` UTickableConstraint* `` | — | — |

`` /Script/Constraints.ConstraintsManager:OnConstraintAdded__DelegateSignature ``

## `` ConstraintsManager:OnConstraintRemoved__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Mananger `` | `` UConstraintsManager* `` | — | — |
| `` Constraint `` | `` UTickableConstraint* `` | — | — |
| `` bDoNotCompensate `` | `` bool `` | — | — |

`` /Script/Constraints.ConstraintsManager:OnConstraintRemoved__DelegateSignature ``

## `` ConstraintsScriptingLibrary:AddConstraint ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig | Constraints.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InWorld `` | `` UWorld* `` | — | — |
| `` InParentHandle `` | `` UTransformableHandle* `` | — | — |
| `` InChildHandle `` | `` UTransformableHandle* `` | — | — |
| `` InConstraint `` | `` UTickableTransformConstraint* `` | — | — |
| `` bMaintainOffset `` | `` bool `` | const | — |

`` /Script/Constraints.ConstraintsScriptingLibrary:AddConstraint ``

## `` ConstraintsScriptingLibrary:CreateFromType ``

Создание ограничения на основе указанного типа.
@param InWorld Мир для создания ограничения
@param InType Тип ограничения
@return return Объект ограничения

Результат — `` UTickableTransformConstraint* ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig | Constraints.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InWorld `` | `` UWorld* `` | — | — |
| `` InType `` | `` ETransformConstraintType `` | const | — |

`` /Script/Constraints.ConstraintsScriptingLibrary:CreateFromType ``

## `` ConstraintsScriptingLibrary:CreateTransformableComponentHandle ``

Создать пригодный для преобразования обработчик, получающий и устанавливающий преобразования для данного компонента сцены
@param InWorld Текущий мир
@param InSceneComponent Мир для создания ограничения
@param InSocketName Необязательное название держателя для получения преобразования
@return Возвращает обработчик для данного компонента сцены

Результат — `` UTransformableComponentHandle* ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig | Constraints.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InWorld `` | `` UWorld* `` | — | — |
| `` InSceneComponent `` | `` USceneComponent* `` | — | — |
| `` InSocketName `` | `` FName `` | out, reference, const | — |

`` /Script/Constraints.ConstraintsScriptingLibrary:CreateTransformableComponentHandle ``

## `` ConstraintsScriptingLibrary:CreateTransformableHandle ``

Создать пригодный для преобразования обработчик, получающий и устанавливающий преобразования для данного объекта
@param InWorld, текущий мир
@param InObject Мир для создания ограничения
@param InAttachmentName Необязательное название держателя для получения преобразования. Обратите внимание, что это может быть название держателя компонента сцены или элемент управления оснасткой, например.
@return Возвращает дескриптор этого компонента сцены

Результат — `` UTransformableHandle* ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig | Constraints.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InWorld `` | `` UWorld* `` | — | — |
| `` InObject `` | `` UObject* `` | — | — |
| `` InAttachmentName `` | `` FName `` | out, reference, const | `` None `` |

`` /Script/Constraints.ConstraintsScriptingLibrary:CreateTransformableHandle ``

## `` ConstraintsScriptingLibrary:GetConstraintsArray ``

Получить копию ограничений в текущем мире
      @param InWorld Текущий мир
      @return Возвращает копию ограничений на уровне

Результат — `` TArray<UTickableConstraint*> ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig | Constraints.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InWorld `` | `` UWorld* `` | — | — |

`` /Script/Constraints.ConstraintsScriptingLibrary:GetConstraintsArray ``

## `` ConstraintsScriptingLibrary:RemoveConstraint ``

Удалить ограничение по указанному индексу
@param InWorld Мир для удаления ограничения
@param InIndex Индекс, по которому будет выполнено удаление
@return Возвращает статус успешного удаления ограничения

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig | Constraints.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InWorld `` | `` UWorld* `` | — | — |
| `` InIndex `` | `` int32 `` | — | — |

`` /Script/Constraints.ConstraintsScriptingLibrary:RemoveConstraint ``

## `` ConstraintsScriptingLibrary:RemoveThisConstraint ``

Удалить указанное ограничение
@param InWorld Мир для удаления ограничения
@param InTickableConstraint Ограничение для удаления
@return Возвращает корректность удаления ограничения

Результат — `` bool ``.

Категория — Editor Scripting | Sequencer Tools | Control Rig | Constraints.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InWorld `` | `` UWorld* `` | — | — |
| `` InTickableConstraint `` | `` UTickableConstraint* `` | — | — |

`` /Script/Constraints.ConstraintsScriptingLibrary:RemoveThisConstraint ``

