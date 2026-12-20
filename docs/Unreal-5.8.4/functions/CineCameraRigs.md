# CineCameraRigs

[Все модули](README.md)

## `` CineCameraAttachMount:GetConstraint ``

Получить объект ParentConstraint Возвращает значение nullptr, если ограничения нет

`` /Script/CineCameraRigs.CineCameraAttachMount:GetConstraint ``

## `` CineCameraAttachMount:ResetLocationOffset ``

Сбросить ограничение смещения для расположения

`` /Script/CineCameraRigs.CineCameraAttachMount:ResetLocationOffset ``

## `` CineCameraAttachMount:ResetRotationOffset ``

Сбросить ограничение смещения для вращения

`` /Script/CineCameraRigs.CineCameraAttachMount:ResetRotationOffset ``

## `` CineCameraAttachMount:SetEnableLocationLag ``

Задать bEnableLocationLag

`` /Script/CineCameraRigs.CineCameraAttachMount:SetEnableLocationLag ``

## `` CineCameraAttachMount:SetEnableRotationLag ``

Задать bEnableRotationLag

`` /Script/CineCameraRigs.CineCameraAttachMount:SetEnableRotationLag ``

## `` CineCameraAttachMount:SetLocationLagSpeed ``

Задать LocationLagSpeed

`` /Script/CineCameraRigs.CineCameraAttachMount:SetLocationLagSpeed ``

## `` CineCameraAttachMount:SetRotationLagSpeed ``

Задать RotationLagSpeed

`` /Script/CineCameraRigs.CineCameraAttachMount:SetRotationLagSpeed ``

## `` CineCameraAttachMount:SetTransformFilter ``

Задать TransformFilter для внутреннего ограничения

`` /Script/CineCameraRigs.CineCameraAttachMount:SetTransformFilter ``

## `` CineCameraAttachMount:ZeroRoll ``

Обнуление rotationX в пространстве мира. Может использоваться для расположения установки параллельно земле.

`` /Script/CineCameraRigs.CineCameraAttachMount:ZeroRoll ``

## `` CineCameraAttachMount:ZeroTilt ``

Обнуление rotationY в пространстве мира. Может использоваться для расположения установки параллельно земле.

`` /Script/CineCameraRigs.CineCameraAttachMount:ZeroTilt ``

## `` CineCameraRigRail:GetCineSplineComponent ``

Возвращает CineSplineComponent

`` /Script/CineCameraRigs.CineCameraRigRail:GetCineSplineComponent ``

## `` CineCameraRigRail:GetVelocityAtPosition ``

Вычислить внутреннюю скорость в заданном положении

`` /Script/CineCameraRigs.CineCameraRigRail:GetVelocityAtPosition ``

## `` CineCameraRigRail:IsSequencerDriven ``

Возвращает значение true, если рельс каркаса управляется с помощью Sequencer.

`` /Script/CineCameraRigs.CineCameraRigRail:IsSequencerDriven ``

## `` CineCameraRigRail:OnSequencerCheck ``

Проверьте, управляется ли рельс каркаса с помощью Sequencer

`` /Script/CineCameraRigs.CineCameraRigRail:OnSequencerCheck ``

## `` CineCameraRigRail:SetAbsolutePositionOnRail ``

Задать значение AbsolutePositionOnRail

`` /Script/CineCameraRigs.CineCameraRigRail:SetAbsolutePositionOnRail ``

## `` CineCameraRigRail:SetDisplaySpeedHeatmap ``

Включить отображение карты ресурсов памяти

`` /Script/CineCameraRigs.CineCameraRigRail:SetDisplaySpeedHeatmap ``

## `` CineCameraRigRail:SetDriveMode ``

Установить режим управления

`` /Script/CineCameraRigs.CineCameraRigRail:SetDriveMode ``

## `` CineCameraRigRail:SetSplineMeshMaterial ``

Установить материал сетки сплайна

`` /Script/CineCameraRigs.CineCameraRigRail:SetSplineMeshMaterial ``

## `` CineCameraRigRail:SetSplineMeshTexture ``

Установить текстуру, используемую в материале сетки сплайна

`` /Script/CineCameraRigs.CineCameraRigRail:SetSplineMeshTexture ``

## `` CineCameraRigRailHelpers:CreateOrUpdateSplineHeatmapTexture ``

Создать переходную текстуру ресурсов памяти из значений данных

`` /Script/CineCameraRigs.CineCameraRigRailHelpers:CreateOrUpdateSplineHeatmapTexture ``

## `` CineSplineComponent:AddSplineDataAtPosition ``

Добавить новые данные точки сплайна в указанную пользовательскую позицию

`` /Script/CineCameraRigs.CineSplineComponent:AddSplineDataAtPosition ``

## `` CineSplineComponent:FindSplineDataAtPosition ``

Возвращает значение true, если для данного настраиваемого положения существует точка сплайна

`` /Script/CineCameraRigs.CineSplineComponent:FindSplineDataAtPosition ``

## `` CineSplineComponent:GetInputKeyAtPosition ``

Получить значение ключа входа из произвольного положения

`` /Script/CineCameraRigs.CineSplineComponent:GetInputKeyAtPosition ``

## `` CineSplineComponent:GetPointRotationAtSplineInputKey ``

Получить значение метаданных вращения камеры по сплайну в опорной точке ввода сплайна

`` /Script/CineCameraRigs.CineSplineComponent:GetPointRotationAtSplineInputKey ``

## `` CineSplineComponent:GetPointRotationAtSplinePoint ``

Получить значение свойства метаданных вращения камеры по сплайну в точке сплайна

`` /Script/CineCameraRigs.CineSplineComponent:GetPointRotationAtSplinePoint ``

## `` CineSplineComponent:GetPositionAtInputKey ``

Получить значение настраиваемого положения по ключу ввода сплайна

`` /Script/CineCameraRigs.CineSplineComponent:GetPositionAtInputKey ``

## `` CineSplineComponent:GetSplineDataAtPosition ``

Получить данные точек сплайна по указанному настраиваемому положению

`` /Script/CineCameraRigs.CineSplineComponent:GetSplineDataAtPosition ``

## `` CineSplineComponent:SetAbsolutePositionAtSplinePoint ``

Установить метаданные настраиваемого положения в данной точке сплайна

`` /Script/CineCameraRigs.CineSplineComponent:SetAbsolutePositionAtSplinePoint ``

## `` CineSplineComponent:SetApertureAtSplinePoint ``

Установить метаданные апертуры в данной точке сплайна

`` /Script/CineCameraRigs.CineSplineComponent:SetApertureAtSplinePoint ``

## `` CineSplineComponent:SetFocalLengthAtSplinePoint ``

Установить метаданные глубины фокуса в данной точке сплайна

`` /Script/CineCameraRigs.CineSplineComponent:SetFocalLengthAtSplinePoint ``

## `` CineSplineComponent:SetFocusDistanceAtSplinePoint ``

Установить метаданные фокусного расстояния в данной точке сплайна

`` /Script/CineCameraRigs.CineSplineComponent:SetFocusDistanceAtSplinePoint ``

## `` CineSplineComponent:SetPointRotationAtSplinePoint ``

Установить метаданные поворота камеры в заданной точке сплайна

`` /Script/CineCameraRigs.CineSplineComponent:SetPointRotationAtSplinePoint ``

## `` CineSplineComponent:UpdateSplineDataAtIndex ``

Обновить данные точки сплайна в заданной точке сплайна

`` /Script/CineCameraRigs.CineSplineComponent:UpdateSplineDataAtIndex ``

