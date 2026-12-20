# SceneState

[Все модули](README.md)

## `` SceneStateBlueprintableTask:FinishTask ``

Вызывается для указания на завершение задачи

`` /Script/SceneState.SceneStateBlueprintableTask:FinishTask ``

## `` SceneStateBlueprintableTask:GetContextObject ``

Получает объект контекста объекта состояния сцены

`` /Script/SceneState.SceneStateBlueprintableTask:GetContextObject ``

## `` SceneStateBlueprintableTask:GetEventStream ``

Получает поток событий объекта состояния сцены

`` /Script/SceneState.SceneStateBlueprintableTask:GetEventStream ``

## `` SceneStateBlueprintableTask:GetRootState ``

Получает объект состояния сцены, который владеет этой задачей схемы Blueprint

`` /Script/SceneState.SceneStateBlueprintableTask:GetRootState ``

## `` SceneStateBlueprintableTask:ReceiveStart ``

Вызывается один раз при запуске задачи

`` /Script/SceneState.SceneStateBlueprintableTask:ReceiveStart ``

## `` SceneStateBlueprintableTask:ReceiveStop ``

Вызывается один раз при завершении задачи

`` /Script/SceneState.SceneStateBlueprintableTask:ReceiveStop ``

## `` SceneStateBlueprintableTask:ReceiveTick ``

Вызывается в каждом кадре после запуска задачи
Для bCanTick должно быть задано значение true
@see См. USceneStateTask::CanTick

`` /Script/SceneState.SceneStateBlueprintableTask:ReceiveTick ``

## `` SceneStateObject:GetContextObject ``

Получает объект контекста проигрывателя состояния сцены

`` /Script/SceneState.SceneStateObject:GetContextObject ``

## `` SceneStateObject:IsActive ``

Возвращает true, если объект имеет активное корневое состояние

`` /Script/SceneState.SceneStateObject:IsActive ``

