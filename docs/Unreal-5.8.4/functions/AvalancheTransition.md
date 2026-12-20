# AvalancheTransition

[Все модули](README.md)

## `` AvaTransitionBehavior:GetInstancingMode ``

Определяет режим создания экземпляров поведения перехода

`` /Script/AvalancheTransition.AvaTransitionBehavior:GetInstancingMode ``

## `` AvaTransitionBehavior:GetTransitionLayer ``

Получает слой перехода, используемый этим поведением перехода

`` /Script/AvalancheTransition.AvaTransitionBehavior:GetTransitionLayer ``

## `` AvaTransitionLibrary:AreScenesTransitioning ``

Определяет наличие переходов сцен (уровней) (помимо тех, которые есть в этом контексте).
Примечание: игнорирует сцены с завершением перехода, которые удаляются.
@param InContextObject Контекст для получения активного перехода, связанного с этим контекстом.
@param InLayers Учитываемые слои
@param InScenesToIgnore Игнорируемые ресурсы мира
@return True, если указанные слои содержат ресурсы, участвующие в переходе.

`` /Script/AvalancheTransition.AvaTransitionLibrary:AreScenesTransitioning ``

## `` AvaTransitionLibrary:GetTransitionBehavior ``

Получает поведение перехода из этого контекста

`` /Script/AvalancheTransition.AvaTransitionLibrary:GetTransitionBehavior ``

## `` AvaTransitionLibrary:GetTransitionTree ``

Получает дерево переходов из данного контекста

`` /Script/AvalancheTransition.AvaTransitionLibrary:GetTransitionTree ``

## `` AvaTransitionLibrary:GetTransitionType ``

Возвращает тип перехода для текущего перехода, если он есть

`` /Script/AvalancheTransition.AvaTransitionLibrary:GetTransitionType ``

## `` AvaTransitionLibrary:IsTransitionActiveInLayers ``

Определяет, выполняется или нет в данный момент переход на заданном уровне
@param InContextObject Контекст для получения активного перехода, связанного с этим контекстом.
@param InLayerComparisonType Тип слоя для фильтра.
     "Тот же": тот же слой, что и в контексте.
     "Другой": слой, отличающийся от указанного в контексте.
     "Определённые слои": слои, указанные в "InSpecificLayers".
     "Любой": любой найденный слой.
@param InSpecificLayers Определённые слои, которые нужно отфильтровать. Чтобы они учитывались, для InLayerComparisonType should должно быть задано значение "Определённые слои".
@param InTransitionTypeFilter Тип перехода для фильтра (определяет, рассматривать только входящие или исходящие, или допускается любой тип)

`` /Script/AvalancheTransition.AvaTransitionLibrary:IsTransitionActiveInLayers ``

