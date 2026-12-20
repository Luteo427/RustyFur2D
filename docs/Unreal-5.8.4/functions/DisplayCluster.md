# DisplayCluster

[Все модули](README.md)

## `` DisplayClusterBlueprintLib:AddClusterEventListener ``

Добавляет слушатель событий кластера.

`` /Script/DisplayCluster.DisplayClusterBlueprintLib:AddClusterEventListener ``

## `` DisplayClusterBlueprintLib:CreateLightCard ``

Создать новый виртуальный источник освещения для данного родительского корневого актора nDisplay.

`` /Script/DisplayCluster.DisplayClusterBlueprintLib:CreateLightCard ``

## `` DisplayClusterBlueprintLib:DuplicateLightCards ``

Создать копии списка существующих карт освещения.

`` /Script/DisplayCluster.DisplayClusterBlueprintLib:DuplicateLightCards ``

## `` DisplayClusterBlueprintLib:EmitClusterEventBinary ``

Транслирует событие бинарного кластера.

`` /Script/DisplayCluster.DisplayClusterBlueprintLib:EmitClusterEventBinary ``

## `` DisplayClusterBlueprintLib:EmitClusterEventJson ``

Транслирует событие кластера JSON.

`` /Script/DisplayCluster.DisplayClusterBlueprintLib:EmitClusterEventJson ``

## `` DisplayClusterBlueprintLib:FindChromakeyCardsForRootActor ``

Получает список всех акторов карты цветового ключа на уровне, связанном с указанным корневым актором.

`` /Script/DisplayCluster.DisplayClusterBlueprintLib:FindChromakeyCardsForRootActor ``

## `` DisplayClusterBlueprintLib:FindLightCardsForRootActor ``

Получает список всех акторов карты освещения на уровне, связанном с указанным корневым актором.

`` /Script/DisplayCluster.DisplayClusterBlueprintLib:FindLightCardsForRootActor ``

## `` DisplayClusterBlueprintLib:GetActiveNodeIds ``

Возвращает список активных узлов в узле кластера среды выполнения.

`` /Script/DisplayCluster.DisplayClusterBlueprintLib:GetActiveNodeIds ``

## `` DisplayClusterBlueprintLib:GetActiveNodesAmount ``

Возвращает количество активных узлов в кластере.

`` /Script/DisplayCluster.DisplayClusterBlueprintLib:GetActiveNodesAmount ``

## `` DisplayClusterBlueprintLib:GetClusterRole ``

Возвращает роль текущего узла кластера.

`` /Script/DisplayCluster.DisplayClusterBlueprintLib:GetClusterRole ``

## `` DisplayClusterBlueprintLib:GetNodeId ``

Возвращает идентификатор текущего узла в кластере.

`` /Script/DisplayCluster.DisplayClusterBlueprintLib:GetNodeId ``

## `` DisplayClusterBlueprintLib:GetOperationMode ``

Возвращает текущий режим работы.

`` /Script/DisplayCluster.DisplayClusterBlueprintLib:GetOperationMode ``

## `` DisplayClusterBlueprintLib:GetRootActor ``

Возвращает текущий активный корневой актор.

`` /Script/DisplayCluster.DisplayClusterBlueprintLib:GetRootActor ``

## `` DisplayClusterBlueprintLib:HasClusterRole ``

Проверяет, назначена ли узлу определённая роль.

`` /Script/DisplayCluster.DisplayClusterBlueprintLib:HasClusterRole ``

## `` DisplayClusterBlueprintLib:IsBackup ``

Возвращает значение true, если текущий узел является резервным в кластере.

`` /Script/DisplayCluster.DisplayClusterBlueprintLib:IsBackup ``

## `` DisplayClusterBlueprintLib:IsPrimary ``

Возвращает значение true, если текущий узел является основным в кластере.

`` /Script/DisplayCluster.DisplayClusterBlueprintLib:IsPrimary ``

## `` DisplayClusterBlueprintLib:IsSecondary ``

Возвращает значение true, если текущий узел является дополнительным в кластере.

`` /Script/DisplayCluster.DisplayClusterBlueprintLib:IsSecondary ``

## `` DisplayClusterBlueprintLib:RemoveClusterEventListener ``

Удаляет слушатель событий кластера.

`` /Script/DisplayCluster.DisplayClusterBlueprintLib:RemoveClusterEventListener ``

## `` DisplayClusterBlueprintLib:SendClusterEventBinaryTo ``

Отправляет событие бинарного кластера в определённый целевой объект (может находиться за пределами кластера).

`` /Script/DisplayCluster.DisplayClusterBlueprintLib:SendClusterEventBinaryTo ``

## `` DisplayClusterBlueprintLib:SendClusterEventJsonTo ``

Отправляет событие кластера JSON в определённый целевой объект (может находиться за пределами кластера).

`` /Script/DisplayCluster.DisplayClusterBlueprintLib:SendClusterEventJsonTo ``

## `` DisplayClusterCameraComponent:GetInterpupillaryDistance ``

Получить расстояние между зрачками

@return — Расстояние между зрачками

`` /Script/DisplayCluster.DisplayClusterCameraComponent:GetInterpupillaryDistance ``

## `` DisplayClusterCameraComponent:GetStereoOffset ``

Получить тип смещения стерео

@return — Текущий тип принудительного смещения стерео

`` /Script/DisplayCluster.DisplayClusterCameraComponent:GetStereoOffset ``

## `` DisplayClusterCameraComponent:GetSwapEyes ``

Получить состояние смены глаз местами

@return — Состояние смены глаз местами. False — нормальное расположение лево|право, true — изменение на право|лево

`` /Script/DisplayCluster.DisplayClusterCameraComponent:GetSwapEyes ``

## `` DisplayClusterCameraComponent:SetInterpupillaryDistance ``

Установить расстояние между зрачками

@param Distance — Новое расстояние между зрачками

`` /Script/DisplayCluster.DisplayClusterCameraComponent:SetInterpupillaryDistance ``

## `` DisplayClusterCameraComponent:SetStereoOffset ``

Установить тип стерео смещения

@param StereoOffset — Новый тип принудительного стерео смещения

`` /Script/DisplayCluster.DisplayClusterCameraComponent:SetStereoOffset ``

## `` DisplayClusterCameraComponent:SetSwapEyes ``

Установить состояние смены глаз местами

@param SwapEyes Новое состояние смены глаз местами. False — нормальное расположение лево|право, true — изменение на право|лево

`` /Script/DisplayCluster.DisplayClusterCameraComponent:SetSwapEyes ``

## `` DisplayClusterCameraComponent:ToggleSwapEyes ``

Переключает состояние смены глаз местами

@return — Новое состояние смены глаз местами. False — нормальное расположение лево|право, true — изменение на право|лево

`` /Script/DisplayCluster.DisplayClusterCameraComponent:ToggleSwapEyes ``

## `` DisplayClusterClusterEventListener:OnClusterEventBinary ``

Реакция на входящие события бинарного кластера

`` /Script/DisplayCluster.DisplayClusterClusterEventListener:OnClusterEventBinary ``

## `` DisplayClusterClusterEventListener:OnClusterEventJson ``

Реакция на события кластера JSON

`` /Script/DisplayCluster.DisplayClusterClusterEventListener:OnClusterEventJson ``

## `` DisplayClusterICVFXCameraComponent:GetActualCineCameraComponent ``

Вернуть фактическую камеру источника, например, компонент камеры отмеченной кинокамеры.
Использовать функцию GetCameraView() для получения визуальных сведений о положении текущей камеры, постобработке, включая ICVFX

`` /Script/DisplayCluster.DisplayClusterICVFXCameraComponent:GetActualCineCameraComponent ``

## `` DisplayClusterICVFXCameraComponent:IsICVFXEnabled ``

Возвращает true, если эта камера активна в текущем узле.

`` /Script/DisplayCluster.DisplayClusterICVFXCameraComponent:IsICVFXEnabled ``

## `` DisplayClusterICVFXCameraComponent:SetDepthOfFieldParameters ``

Задаёт новые параметры глубины резкости и при необходимости обновляет динамически генерируемые значения компенсационной таблицы поиска

`` /Script/DisplayCluster.DisplayClusterICVFXCameraComponent:SetDepthOfFieldParameters ``

## `` DisplayClusterPreviewShareComponent:SetMode ``

Устанавливает режим совместного использования

`` /Script/DisplayCluster.DisplayClusterPreviewShareComponent:SetMode ``

## `` DisplayClusterPreviewShareComponent:SetUniqueName ``

Устанавливает уникальное название, которое должно совпадать между отправителем и получателем текстур окна просмотра

`` /Script/DisplayCluster.DisplayClusterPreviewShareComponent:SetUniqueName ``

## `` DisplayClusterRootActor:GetCommonViewPoint ``

Получить точку обзора, чаще всего используемую окнами просмотра в этом кластере.
Если нет окон просмотра, которые перехватывают управление камерой, то возвращает стандартную камеру, а если её нет, то корневой компонент актора.

`` /Script/DisplayCluster.DisplayClusterRootActor:GetCommonViewPoint ``

## `` DisplayClusterRootActor:GetDefaultDisplayDevice ``

Получить устройство отображения по умолчанию либо создать его, если оно не существует

`` /Script/DisplayCluster.DisplayClusterRootActor:GetDefaultDisplayDevice ``

## `` DisplayClusterRootActor:GetDistanceToStageGeometry ``

Получает расстояние от положения в мире до геометрии сцены вдоль указанного направления, если есть пересечение
@param WorldPosition - Положение в мире для измерения расстояния
@param WorldDirection - Направление для нахождения расстояния до геометрии
@param OutDistance - Расстояние до геометрии сцены от указанной точки
@return Принимает значение true, если была найдена точка пересечения от WorldPosition вдоль WorldDirection, иначе — false

`` /Script/DisplayCluster.DisplayClusterRootActor:GetDistanceToStageGeometry ``

## `` DisplayClusterRootActor:SetPreviewEnableHoldoutComposite ``

Метод задания схемы для свойства PreviewEnableHoldoutComposite. Обеспечивает надлежащее обновление конвейера предпросмотра.

@param bNewbPreviewEnableHoldoutComposite — Желаемое значение нового свойства.

`` /Script/DisplayCluster.DisplayClusterRootActor:SetPreviewEnableHoldoutComposite ``

## `` DisplayClusterRootActor:SetPreviewEnablePostProcess ``

Метод задания схемы для свойства PreviewEnablePostProcess. Обеспечивает надлежащее обновление конвейера предпросмотра.

@param bNewPreviewEnablePostProcess — Желаемое значение нового свойства.

`` /Script/DisplayCluster.DisplayClusterRootActor:SetPreviewEnablePostProcess ``

## `` DisplayClusterRootActor:UpdateProceduralMeshComponentData ``

Обновить геометрию компонента(-ов) процедурной сетки, на который(-ые) имеются ссылки внутри nDisplay

@param InProceduralMeshComponent — (необязательно) Отметить указанный компонент процедурной сетки, а не все

`` /Script/DisplayCluster.DisplayClusterRootActor:UpdateProceduralMeshComponentData ``

## `` DisplayClusterScreenComponent:GetScreenSize ``

Вернуть размер экрана, подогнанный под масштаб преобразования.

`` /Script/DisplayCluster.DisplayClusterScreenComponent:GetScreenSize ``

## `` DisplayClusterScreenComponent:SetScreenSize ``

Задать размер экрана (обновить масштаб преобразования).

`` /Script/DisplayCluster.DisplayClusterScreenComponent:SetScreenSize ``

## `` DisplayClusterStageGeometryComponent:GetStageBoundingRadius ``

Получает ограничительный радиус геометрии сцены

`` /Script/DisplayCluster.DisplayClusterStageGeometryComponent:GetStageBoundingRadius ``

## `` DisplayClusterStageGeometryComponent:GetStageDistanceAndNormal ``

Получает расстояние и вектор нормали (в радиальном пространстве) геометрии сцены в указанном направлении мира
@param InDirection Направление в координатах мира для запроса карты геометрии сцены
@param OutDistance Расстояние от точки просмотра сцены по умолчанию до ближайшей геометрии сцены в указанном направлении
@param OutNormal Вектор нормали в радиальном пространстве (с осью x, указывающей в направлении точки просмотра сцены по умолчанию) ближайшей геометрии сцены в указанном направлении
@return Возвращает true, если карта геометрии сцены была успешно запрошена, в ином случае — false

`` /Script/DisplayCluster.DisplayClusterStageGeometryComponent:GetStageDistanceAndNormal ``

## `` DisplayClusterStageGeometryComponent:Invalidate ``

Аннулирует и создаёт заново кэшированную карту геометрии сцены
@param bForceImmediateRedraw Указывает, создаётся ли карта геометрии заново немедленно, или встаёт в очередь для повторной отрисовки при следующем такте

`` /Script/DisplayCluster.DisplayClusterStageGeometryComponent:Invalidate ``

## `` DisplayClusterStageGeometryComponent:IsGeometryMapValid ``

Определяет, действительна или нет карта геометрии, а также пригодна она к использованию или нет

`` /Script/DisplayCluster.DisplayClusterStageGeometryComponent:IsGeometryMapValid ``

