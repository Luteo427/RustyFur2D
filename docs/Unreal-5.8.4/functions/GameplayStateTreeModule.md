# GameplayStateTreeModule

[Все модули](README.md)

## `` GameplayStateTreeBlueprintFunctionLibrary:RunStateTree ``

Запускает выполнение экземпляра предоставленного ресурса State Tree для указанного актора.
При этом будет использован существующий требуемый компонент, если он присутствует, или добавлен, если он отсутствует.
@param Actor Актор, в котором должно выполняться StateTree.
@param StateTreeAsset Ресурс State Tree, который необходимо выполнить
@return Возвращает данные об успешном запуске экземпляра State Tree

`` /Script/GameplayStateTreeModule.GameplayStateTreeBlueprintFunctionLibrary:RunStateTree ``

## `` StateTreeComponent:AddLinkedStateTreeOverrides ``

Добавить переопределение связанного State Tree.
Переопределение не будет установлено, если не используется схема StateTreeComponentSchema.

`` /Script/GameplayStateTreeModule.StateTreeComponent:AddLinkedStateTreeOverrides ``

## `` StateTreeComponent:GetStateTreeRunStatus ``

Возвращает текущий статус выполнения StateTree.

`` /Script/GameplayStateTreeModule.StateTreeComponent:GetStateTreeRunStatus ``

## `` StateTreeComponent:RemoveLinkedStateTreeOverrides ``

Удалить переопределение связанного State Tree.

`` /Script/GameplayStateTreeModule.StateTreeComponent:RemoveLinkedStateTreeOverrides ``

## `` StateTreeComponent:SendStateTreeEvent ``

Отправляет событие в активное StateTree.

`` /Script/GameplayStateTreeModule.StateTreeComponent:SendStateTreeEvent ``

## `` StateTreeComponent:SetStartLogicAutomatically ``

Устанавливает необходимость автоматического запуска State Tree в начале воспроизведения.
Эта функция задаёт свойство bStartLogicAutomatically и в основном используется в сценариях конструирования.
Чтобы запустить логику вручную, вызовите StartLogic().

`` /Script/GameplayStateTreeModule.StateTreeComponent:SetStartLogicAutomatically ``

## `` StateTreeComponent:SetStateTree ``

Устанавливает новое State Tree.
State Tree невозможно установить во время выполнения логики.

`` /Script/GameplayStateTreeModule.StateTreeComponent:SetStateTree ``

## `` StateTreeComponent:SetStateTreeReference ``

Устанавливает новую ссылку на State Tree.
Ссылку на State Tree невозможно установить во время выполнения логики.

`` /Script/GameplayStateTreeModule.StateTreeComponent:SetStateTreeReference ``

