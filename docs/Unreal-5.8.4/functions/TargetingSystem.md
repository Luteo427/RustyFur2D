# TargetingSystem

[Все модули](README.md)

## `` AbilityTask_PerformTargeting:PerformFilteringRequest ``

Выполняет запрос фильтрации цели с учётом заготовки прицеливания из GameplayAbility

`` /Script/TargetingSystem.AbilityTask_PerformTargeting:PerformFilteringRequest ``

## `` AbilityTask_PerformTargeting:PerformTargetingRequest ``

Выполняет запрос прицеливания с учетом заготовки прицеливания из GameplayAbility

`` /Script/TargetingSystem.AbilityTask_PerformTargeting:PerformTargetingRequest ``

## `` SimpleTargetingFilterTask:BP_ShouldFilterTarget ``

Возвращает значение true, если цель нужно удалить из результатов в TargetingRequest

`` /Script/TargetingSystem.SimpleTargetingFilterTask:BP_ShouldFilterTarget ``

## `` SimpleTargetingSelectionTask:AddHitResult ``

Добавляет HitResult к результатам прицеливания для данного TargetingRequestHandle.
Возвращает значение False, если актор, в которого попали, уже находится в списке

`` /Script/TargetingSystem.SimpleTargetingSelectionTask:AddHitResult ``

## `` SimpleTargetingSelectionTask:AddTargetActor ``

Добавляет одного актора к результатам прицеливания для данного TargetingRequestHandle.
Возвращает значение false, если актор уже находится в списке.

Примечание: если уже есть HitResult, связанные с этим выбором, то вместо этого следует использовать AddHitResult.

`` /Script/TargetingSystem.SimpleTargetingSelectionTask:AddTargetActor ``

## `` SimpleTargetingSortTask:BP_GetScoreForTarget ``

Вызывается для каждой цели для получения счёта путём сортировки. Этот счёт будет добавляться к значению баллов с плавающей запятой в FTargetingDefaultResultData

`` /Script/TargetingSystem.SimpleTargetingSortTask:BP_GetScoreForTarget ``

## `` TargetingSelectionTask_AOE:GetSourceLocation ``

Собственное событие для получения исходного местоположения площади воздействия

`` /Script/TargetingSystem.TargetingSelectionTask_AOE:GetSourceLocation ``

## `` TargetingSelectionTask_AOE:GetSourceOffset ``

Собственное событие для получения смещения исходного местоположения площади воздействия

`` /Script/TargetingSystem.TargetingSelectionTask_AOE:GetSourceOffset ``

## `` TargetingSelectionTask_AOE:GetSourceRotation ``

Собственное событие для получения исходного вращения площади воздействия

`` /Script/TargetingSystem.TargetingSelectionTask_AOE:GetSourceRotation ``

## `` TargetingSelectionTask_AOE:GetSourceRotationOffset ``

Собственное событие для получения смещения исходного вращения площади воздействия

`` /Script/TargetingSystem.TargetingSelectionTask_AOE:GetSourceRotationOffset ``

## `` TargetingSelectionTask_Trace:GetAdditionalActorsToIgnore ``

Исходное событие получения дополнительных акторов, которые должен игнорировать трассировщик

`` /Script/TargetingSystem.TargetingSelectionTask_Trace:GetAdditionalActorsToIgnore ``

## `` TargetingSelectionTask_Trace:GetSourceLocation ``

Исходное событие для получения местоположения источника для трассировки

`` /Script/TargetingSystem.TargetingSelectionTask_Trace:GetSourceLocation ``

## `` TargetingSelectionTask_Trace:GetSourceOffset ``

Исходное событие для получения смещения исходного местоположения для трассировки

`` /Script/TargetingSystem.TargetingSelectionTask_Trace:GetSourceOffset ``

## `` TargetingSelectionTask_Trace:GetSweptTraceBoxHalfExtents ``

Исходное событие для получения половинных значений трассировки перемещаемого кубоида (вызывается только в случае, если TraceType = ETargetingTraceType::Box)

`` /Script/TargetingSystem.TargetingSelectionTask_Trace:GetSweptTraceBoxHalfExtents ``

## `` TargetingSelectionTask_Trace:GetSweptTraceCapsuleHalfHeight ``

Исходное событие для получения половинной высоты капсулы трассировки при перемещении (вызывается только в случае, если TraceType = ETargetingTraceType::Capsule)

`` /Script/TargetingSystem.TargetingSelectionTask_Trace:GetSweptTraceCapsuleHalfHeight ``

## `` TargetingSelectionTask_Trace:GetSweptTraceRadius ``

Исходное событие для получения радиуса трассировки при перемещении (вызывается только в случае, если TraceType = ETargetingTraceType::Sphere или TraceType = ETargetingTraceType::Capsule)

`` /Script/TargetingSystem.TargetingSelectionTask_Trace:GetSweptTraceRadius ``

## `` TargetingSelectionTask_Trace:GetSweptTraceRotation ``

Исходное событие для получения вращения трассировки при перемещении относительно направления трассировки
      (вызывается только в случае, если TraceType = ETargetingTraceType::Capsule или TraceType = ETargetingTraceType::Box)

`` /Script/TargetingSystem.TargetingSelectionTask_Trace:GetSweptTraceRotation ``

## `` TargetingSelectionTask_Trace:GetTraceDirection ``

Исходное событие для получения направления для трассировки

`` /Script/TargetingSystem.TargetingSelectionTask_Trace:GetTraceDirection ``

## `` TargetingSelectionTask_Trace:GetTraceLength ``

Исходное событие для получения длины для трассировки

`` /Script/TargetingSystem.TargetingSelectionTask_Trace:GetTraceLength ``

## `` TargetingSubsystem:ExecuteTargetingRequest ``

Метод выполнения запроса немедленного прицеливания на основе готовой настройки прицеливания в игровом процессе.

`` /Script/TargetingSystem.TargetingSubsystem:ExecuteTargetingRequest ``

## `` TargetingSubsystem:GetTargetingResults ``

Вспомогательный метод для получения набора результатов попадания для заданного дескриптора прицеливания

`` /Script/TargetingSystem.TargetingSubsystem:GetTargetingResults ``

## `` TargetingSubsystem:GetTargetingResultsActors ``

Метод для получения целей актора из заданного дескриптора запроса прицеливания

`` /Script/TargetingSystem.TargetingSubsystem:GetTargetingResultsActors ``

## `` TargetingSubsystem:GetTargetingSourceContext ``

Возвращает контекст источника прицеливания для дескриптора запроса прицеливания

`` /Script/TargetingSystem.TargetingSubsystem:GetTargetingSourceContext ``

## `` TargetingSubsystem:OverrideCollisionQueryTaskData ``

Функция, позволяющая установить хранилище данных из определённого дескриптора прицеливания, чтобы добавить переопределения параметров запроса на столкновение

`` /Script/TargetingSystem.TargetingSubsystem:OverrideCollisionQueryTaskData ``

## `` TargetingSubsystem:RemoveAsyncTargetingRequestWithHandle ``

Метод удаления асинхронного запроса прицеливания с указанным дескриптором прицеливания

`` /Script/TargetingSystem.TargetingSubsystem:RemoveAsyncTargetingRequestWithHandle ``

## `` TargetingSubsystem:StartAsyncTargetingRequest ``

Метод постановки в очередь асинхронного запроса прицеливания на основе заготовки прицеливания в игровом процессе.

`` /Script/TargetingSystem.TargetingSubsystem:StartAsyncTargetingRequest ``

## `` TargetingTask:GetTargetingSubsystem ``

Вспомогательный метод получения целевой подсистемы в типах схем TargetingTask

`` /Script/TargetingSystem.TargetingTask:GetTargetingSubsystem ``

