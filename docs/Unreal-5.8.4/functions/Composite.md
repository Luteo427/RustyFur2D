# Composite

[Все модули](README.md)

## `` CompositeActor:ClearCameraActor ``

Очистить актор камеры и все сохранённые временные привязки. Используйте это вместо SetCameraActor(nullptr) для полного сброса привязки камеры; SetCameraActor(nullptr) сохраняет привязку, поэтому во время обновления (очередного Tick) система может повторно восстановить объект после его удаления Sequencer.

`` /Script/Composite.CompositeActor:ClearCameraActor ``

## `` CompositeActor:GetCameraActor ``

Получатель актора камеры.

`` /Script/Composite.CompositeActor:GetCameraActor ``

## `` CompositeActor:GetCameraComponent ``

Получатель компонента камеры.

`` /Script/Composite.CompositeActor:GetCameraComponent ``

## `` CompositeActor:GetCompositeLayers ``

Получить комбинированные слои.

`` /Script/Composite.CompositeActor:GetCompositeLayers ``

## `` CompositeActor:GetIsActive ``

Получить (локально) активное состояние.

`` /Script/Composite.CompositeActor:GetIsActive ``

## `` CompositeActor:GetIsEnabled ``

Получить включённое состояние.

`` /Script/Composite.CompositeActor:GetIsEnabled ``

## `` CompositeActor:GetVPRole ``

Получить роль VP.

`` /Script/Composite.CompositeActor:GetVPRole ``

## `` CompositeActor:SetCameraActor ``

Метод установки актора камеры.

`` /Script/Composite.CompositeActor:SetCameraActor ``

## `` CompositeActor:SetCameraComponent ``

Метод установки компонента камеры.

`` /Script/Composite.CompositeActor:SetCameraComponent ``

## `` CompositeActor:SetCompositeLayers ``

Задать комбинированные слои.

`` /Script/Composite.CompositeActor:SetCompositeLayers ``

## `` CompositeActor:SetIsActive ``

Задать (локально) активное состояние.

`` /Script/Composite.CompositeActor:SetIsActive ``

## `` CompositeActor:SetIsEnabled ``

Перевести во включённое состояние.

`` /Script/Composite.CompositeActor:SetIsEnabled ``

## `` CompositeActor:SetVPRole ``

Задайте роль точки показа.

`` /Script/Composite.CompositeActor:SetVPRole ``

## `` CompositeLayerPlanarReflection:GetActors ``

Получить акторы для отражений и источника теней.

`` /Script/Composite.CompositeLayerPlanarReflection:GetActors ``

## `` CompositeLayerPlanarReflection:GetReflectionStrength ``

Получить силу плоскостного отражения.

`` /Script/Composite.CompositeLayerPlanarReflection:GetReflectionStrength ``

## `` CompositeLayerPlanarReflection:GetRenderTargetResolution ``

Получить разрешение динамической текстуры для отражения от плоскости.

`` /Script/Composite.CompositeLayerPlanarReflection:GetRenderTargetResolution ``

## `` CompositeLayerPlanarReflection:IsCustomRenderPass ``

Возвращает значение, указывающее, отрисовывается ли плоское отражение как пользовательский проход отрисовки.

`` /Script/Composite.CompositeLayerPlanarReflection:IsCustomRenderPass ``

## `` CompositeLayerPlanarReflection:SetActors ``

Задать акторы для отражений и источника теней.

`` /Script/Composite.CompositeLayerPlanarReflection:SetActors ``

## `` CompositeLayerPlanarReflection:SetCustomRenderPass ``

Установить, отрисовывается ли отражение на плоскости как пользовательский проход отрисовки.

`` /Script/Composite.CompositeLayerPlanarReflection:SetCustomRenderPass ``

## `` CompositeLayerPlanarReflection:SetReflectionStrength ``

Задать интенсивность отражения от плоскости.

`` /Script/Composite.CompositeLayerPlanarReflection:SetReflectionStrength ``

## `` CompositeLayerPlanarReflection:SetRenderTargetResolution ``

Задать разрешение динамической текстуры для отражения от плоскости.

`` /Script/Composite.CompositeLayerPlanarReflection:SetRenderTargetResolution ``

## `` CompositeLayerPlate:GetCompositeMeshes ``

Получить комбинированные сетки.

`` /Script/Composite.CompositeLayerPlate:GetCompositeMeshes ``

## `` CompositeLayerPlate:GetCompositeTexture ``

Возвращает текстуру медиа, которая может быть предварительно обработана для получения цели отрисовки, используя только проходы слоёв и сцен.

`` /Script/Composite.CompositeLayerPlate:GetCompositeTexture ``

## `` CompositeLayerPlate:GetControlMeshVisibility ``

Получить, управляют ли слои проектора автоматически видимостью зарегистрированных комбинированных сеток.

`` /Script/Composite.CompositeLayerPlate:GetControlMeshVisibility ``

## `` CompositeLayerPlate:GetIsHoldoutEnabled ``

Определить, активно ли выборочное применение альфа-канала примитива для комбинированных сеток при основной отрисовке.

`` /Script/Composite.CompositeLayerPlate:GetIsHoldoutEnabled ``

## `` CompositeLayerPlate:GetPlateMode ``

Получить режим выборки и отрисовки отдельных кадров.

`` /Script/Composite.CompositeLayerPlate:GetPlateMode ``

## `` CompositeLayerPlate:SetCompositeMeshes ``

Задать комбинированные сетки.

`` /Script/Composite.CompositeLayerPlate:SetCompositeMeshes ``

## `` CompositeLayerPlate:SetControlMeshVisibility ``

Установить, должны ли слои проектора автоматически контролировать видимость зарегистрированных комбинированных сеток: становятся
невидимым, если слой или актор отключён или скрыт. При отключении восстанавливается видимость на всех зарегистрированных комбинированных сетках.

`` /Script/Composite.CompositeLayerPlate:SetControlMeshVisibility ``

## `` CompositeLayerPlate:SetIsHoldoutEnabled ``

Установить, активно ли выборочное применение альфа-канала примитива для комбинированных сеток при основной отрисовке.

`` /Script/Composite.CompositeLayerPlate:SetIsHoldoutEnabled ``

## `` CompositeLayerPlate:SetPlateMode ``

Установить режим выборки и отрисовки отдельных кадров.

`` /Script/Composite.CompositeLayerPlate:SetPlateMode ``

## `` CompositeLayerSceneCapture:GetActors ``

Получить акторы для отражений и источника теней.

`` /Script/Composite.CompositeLayerSceneCapture:GetActors ``

## `` CompositeLayerSceneCapture:GetRenderTargetResolution ``

Получить разрешение динамической текстуры для захвата сцены.

`` /Script/Composite.CompositeLayerSceneCapture:GetRenderTargetResolution ``

## `` CompositeLayerSceneCapture:IsCustomRenderPass ``

Получить значение, указывающее, отрисовывается или нет запись сцены как пользовательский проход отрисовки.

`` /Script/Composite.CompositeLayerSceneCapture:IsCustomRenderPass ``

## `` CompositeLayerSceneCapture:IsVisibleInSceneCaptureOnly ``

Получает, отображаются зарегистрированные сетки только при записи сцены или нет.

`` /Script/Composite.CompositeLayerSceneCapture:IsVisibleInSceneCaptureOnly ``

## `` CompositeLayerSceneCapture:SetActors ``

Задать акторы для отражений и источника теней.

`` /Script/Composite.CompositeLayerSceneCapture:SetActors ``

## `` CompositeLayerSceneCapture:SetCustomRenderPass ``

Определяет, отрисовывается ли запись сцены как пользовательский проход отрисовки.

`` /Script/Composite.CompositeLayerSceneCapture:SetCustomRenderPass ``

## `` CompositeLayerSceneCapture:SetRenderTargetResolution ``

Задать разрешение динамической текстуры для захвата сцены.

`` /Script/Composite.CompositeLayerSceneCapture:SetRenderTargetResolution ``

## `` CompositeLayerSceneCapture:SetVisibleInSceneCaptureOnly ``

Определяет, отображаются ли зарегистрированные сетки только при записи сцены.

`` /Script/Composite.CompositeLayerSceneCapture:SetVisibleInSceneCaptureOnly ``

## `` CompositeLayerShadowReflection:GetActors ``

Получить акторы для отражений и источника теней.

`` /Script/Composite.CompositeLayerShadowReflection:GetActors ``

## `` CompositeLayerShadowReflection:GetRenderTargetResolution ``

Получить разрешение динамической структуры для захватов сцены.

`` /Script/Composite.CompositeLayerShadowReflection:GetRenderTargetResolution ``

## `` CompositeLayerShadowReflection:SetActors ``

Задать акторы для отражений и источника теней.

`` /Script/Composite.CompositeLayerShadowReflection:SetActors ``

## `` CompositeLayerShadowReflection:SetRenderTargetResolution ``

Задать разрешение динамической текстуры для захвата сцены.

`` /Script/Composite.CompositeLayerShadowReflection:SetRenderTargetResolution ``

## `` CompositeLayerSingleLightShadow:GetRenderTargetResolution ``

Получить разрешение цели отрисовки для захвата глубины сцены.

`` /Script/Composite.CompositeLayerSingleLightShadow:GetRenderTargetResolution ``

## `` CompositeLayerSingleLightShadow:GetShadowCastingActors ``

Получить акторы-источники теней.

`` /Script/Composite.CompositeLayerSingleLightShadow:GetShadowCastingActors ``

## `` CompositeLayerSingleLightShadow:SetRenderTargetResolution ``

Задать разрешение динамической текстуры для захвата глубины сцены.

`` /Script/Composite.CompositeLayerSingleLightShadow:SetRenderTargetResolution ``

## `` CompositeLayerSingleLightShadow:SetShadowCastingActors ``

Задать акторы источников теней.

`` /Script/Composite.CompositeLayerSingleLightShadow:SetShadowCastingActors ``

## `` CompositeMeshComponent:GetMaterialType ``

Получить тип материала.

`` /Script/Composite.CompositeMeshComponent:GetMaterialType ``

## `` CompositeMeshComponent:SetMaterialType ``

Задать тип материала.

`` /Script/Composite.CompositeMeshComponent:SetMaterialType ``

## `` CompositePassBase:GetIsEnabled ``

Получить включённое состояние.

`` /Script/Composite.CompositePassBase:GetIsEnabled ``

## `` CompositePassBase:SetIsEnabled ``

Перевести во включённое состояние.

`` /Script/Composite.CompositePassBase:SetIsEnabled ``

## `` CompositePassMasking:GetMaskActors ``

Получить акторы маски.

`` /Script/Composite.CompositePassMasking:GetMaskActors ``

## `` CompositePassMasking:GetMaskingMode ``

Получить режим маскирования.

`` /Script/Composite.CompositePassMasking:GetMaskingMode ``

## `` CompositePassMasking:GetRenderTargetResolution ``

Получить разрешение динамической текстуры для маски геометрии.

`` /Script/Composite.CompositePassMasking:GetRenderTargetResolution ``

## `` CompositePassMasking:IsVisibleInSceneCaptureOnly ``

Получить значение, указывающее, видны ли сетки маски только при захвате сцены.

`` /Script/Composite.CompositePassMasking:IsVisibleInSceneCaptureOnly ``

## `` CompositePassMasking:SetMaskActors ``

Назначить акторы маски.

`` /Script/Composite.CompositePassMasking:SetMaskActors ``

## `` CompositePassMasking:SetMaskingMode ``

Установить режим маскирования.

`` /Script/Composite.CompositePassMasking:SetMaskingMode ``

## `` CompositePassMasking:SetRenderTargetResolution ``

Установить разрешение динамической текстуры для маски геометрии.

`` /Script/Composite.CompositePassMasking:SetRenderTargetResolution ``

## `` CompositePassMasking:SetVisibleInSceneCaptureOnly ``

Определить необходимость отображения сеток масок только при захвате сцены.

`` /Script/Composite.CompositePassMasking:SetVisibleInSceneCaptureOnly ``

## `` CompositePassTransform2D:CalculateScale ``

Рассчитать окончательный масштаб UV-развёртки текстуры

`` /Script/Composite.CompositePassTransform2D:CalculateScale ``

## `` CompositeSkySphereActor:GetTexture ``

Возвращает текущую текстуру небесной сферы.

`` /Script/Composite.CompositeSkySphereActor:GetTexture ``

## `` CompositeSkySphereActor:SetTexture ``

Задаёт текстуру небесной сферы и сразу обновляет материал.

`` /Script/Composite.CompositeSkySphereActor:SetTexture ``

## `` CompositeViewProjectionComponent:ForceUpdate ``

Обновить коллекцию параметров материала для этого кадра

`` /Script/Composite.CompositeViewProjectionComponent:ForceUpdate ``

## `` CompositeViewProjectionComponent:GetCameraActor ``

Получатель актора камеры.

`` /Script/Composite.CompositeViewProjectionComponent:GetCameraActor ``

## `` CompositeViewProjectionComponent:GetCameraComponent ``

Получатель компонента камеры.

`` /Script/Composite.CompositeViewProjectionComponent:GetCameraComponent ``

## `` CompositeViewProjectionComponent:SetCameraActor ``

Метод установки актора камеры.

`` /Script/Composite.CompositeViewProjectionComponent:SetCameraActor ``

## `` CompositeViewProjectionComponent:SetCameraComponent ``

Метод установки компонента камеры.

`` /Script/Composite.CompositeViewProjectionComponent:SetCameraComponent ``

