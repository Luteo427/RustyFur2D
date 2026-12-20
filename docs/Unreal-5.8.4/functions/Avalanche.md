# Avalanche

[Все модули](README.md)

## `` AvaGizmoObjectInterface:ToggleGizmo ``

Показывать вызываемый элемент как графический ориентир или нет

`` /Script/Avalanche.AvaGizmoObjectInterface:ToggleGizmo ``

## `` AvaSceneSubsystem:FlushBuilds ``

Завершает все ожидающие процессы в системах сборки моушн-дизайна (например, Text3D)

`` /Script/Avalanche.AvaSceneSubsystem:FlushBuilds ``

## `` AvaSceneSubsystem:GatherSceneTreeActors ``

Собирает акторов в порядке их появления в дереве
@param InContextObject Контекстный объект, из которого нужно получить уровень
@param InParentActor Если указано, будут учитываться только дочерние акторы этого актора (и, при необходимости, их потомки). Если не указано, будут использоваться все акторы на уровне контекста.
@param bInIncludeDescendants Если указано, также будут учитываться потомки заданного родительского актора.

`` /Script/Avalanche.AvaSceneSubsystem:GatherSceneTreeActors ``

## `` AvaSceneSubsystem:IsReadyToPlay ``

Определяет, готов ли моушн-дизайн к воспроизведению

`` /Script/Avalanche.AvaSceneSubsystem:IsReadyToPlay ``

## `` AvaTickerComponent:CanQueueElements ``

Возвращает информацию о возможности или невозможности добавления элементов в очередь

`` /Script/Avalanche.AvaTickerComponent:CanQueueElements ``

## `` AvaTickerComponent:QueueActor ``

Добавляет указанный актор в очередь
@param InActor актор в очереди
@param bInDestroyOnFailure уничтожать или нет актор, если он не был помещён в очередь
@return true, если актор успешно помещён в очередь

`` /Script/Avalanche.AvaTickerComponent:QueueActor ``

