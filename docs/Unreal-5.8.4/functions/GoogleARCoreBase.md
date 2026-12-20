# GoogleARCoreBase

[Все модули](README.md)

## `` GoogleARCoreAugmentedFace:GetLocalToTrackingTransformOfRegion ``

Возвращает последнее известное преобразование из локального в трассируемое для заданной области поверхности.

`` /Script/GoogleARCoreBase.GoogleARCoreAugmentedFace:GetLocalToTrackingTransformOfRegion ``

## `` GoogleARCoreAugmentedFace:GetLocalToWorldTransformOfRegion ``

Возвращает последнее известное преобразование из локального в мировое для заданной области поверхности.

`` /Script/GoogleARCoreBase.GoogleARCoreAugmentedFace:GetLocalToWorldTransformOfRegion ``

## `` GoogleARCoreCameraImage:GetHeight ``

Получить высоту изображения в пикселях.

@return Возвращает высоту.

`` /Script/GoogleARCoreBase.GoogleARCoreCameraImage:GetHeight ``

## `` GoogleARCoreCameraImage:GetPlaneCount ``

Получите количество плоскостей данных в изображении.

@return Количество плоскостей.

`` /Script/GoogleARCoreBase.GoogleARCoreCameraImage:GetPlaneCount ``

## `` GoogleARCoreCameraImage:GetWidth ``

Получить ширину изображения в пикселях.

@return Возвращает ширину.

`` /Script/GoogleARCoreBase.GoogleARCoreCameraImage:GetWidth ``

## `` GoogleARCoreCameraImage:Release ``

Явное высвобождение ресурсов ARCore, которыми владеет этот объект.

`` /Script/GoogleARCoreBase.GoogleARCoreCameraImage:Release ``

## `` GoogleARCoreCameraIntrinsics:GetFocalLength ``

Получить фокусное расстояние в пикселях.

@param OutFX  Фокусное расстояние по оси X.
@param OutFY  Фокусное расстояние по оси Y.

`` /Script/GoogleARCoreBase.GoogleARCoreCameraIntrinsics:GetFocalLength ``

## `` GoogleARCoreCameraIntrinsics:GetImageDimensions ``

Получить ширину и высоту изображения в пикселях.

@param OutWidth   Ширина.
@param OutHeight  Высота.

`` /Script/GoogleARCoreBase.GoogleARCoreCameraIntrinsics:GetImageDimensions ``

## `` GoogleARCoreCameraIntrinsics:GetPrincipalPoint ``

Получить главную точку в пикселях.

@param OutCX Главная точка по оси X.
@param OutCY Главная точка по оси Y.

`` /Script/GoogleARCoreBase.GoogleARCoreCameraIntrinsics:GetPrincipalPoint ``

## `` GoogleARCorePointCloud:GetPoint ``

Возвращает положение точки в мировом пространстве Unreal и её значение достоверности в диапазоне 0 ~ 1.

`` /Script/GoogleARCoreBase.GoogleARCorePointCloud:GetPoint ``

## `` GoogleARCorePointCloud:GetPointId ``

Возвращает идентификатор точки по заданному индексу.

У каждой точки есть уникальный идентификатор (в пределах сеанса), который сохраняется
во всех кадрах. Т. е. если точка из облака точек 1 имеет такой же идентификатор, что и
точка из облака точек 2, она представляет одну и ту же точку в пространстве.

`` /Script/GoogleARCoreBase.GoogleARCorePointCloud:GetPointId ``

## `` GoogleARCorePointCloud:GetPointInTrackingSpace ``

Возвращает положение точки в пространстве отслеживания AR Unreal.

`` /Script/GoogleARCoreBase.GoogleARCorePointCloud:GetPointInTrackingSpace ``

## `` GoogleARCorePointCloud:GetPointNum ``

Возвращает количество точек в этом облаке точек.

`` /Script/GoogleARCoreBase.GoogleARCorePointCloud:GetPointNum ``

## `` GoogleARCorePointCloud:IsUpdated ``

Проверяет, было ли обновлено в этом кадре это облако точек.

`` /Script/GoogleARCoreBase.GoogleARCorePointCloud:IsUpdated ``

## `` GoogleARCorePointCloud:ReleasePointCloud ``

Вернуть ресурсы PointCloud обратно в ARCore. После вызова releasePointCloud данные будут недоступны.

`` /Script/GoogleARCoreBase.GoogleARCorePointCloud:ReleasePointCloud ``

## `` GoogleARCoreSessionConfig:GetAugmentedImageDatabase ``

Получить используемую базу данных дополненных изображений.

`` /Script/GoogleARCoreBase.GoogleARCoreSessionConfig:GetAugmentedImageDatabase ``

## `` GoogleARCoreSessionConfig:SetAugmentedImageDatabase ``

Установить используемую базу данных дополненного изображения.

`` /Script/GoogleARCoreBase.GoogleARCoreSessionConfig:SetAugmentedImageDatabase ``

## `` GoogleARCoreSessionFunctionLibrary:AddRuntimeCandidateImageFromRawbytes ``

Создать объект ARCandidateImage из необработанных пиксельных данных и добавить его в ARCandidateImageList заданного объекта \c UARSessionConfig.

Для вступления изменений в силу необходимо перезапустить сеанс дополненной реальности с добавленным объектом \c UARSessionConfig.

На платформе ARCore можно оставить значения PhysicalWidth и PhysicalHeight равными 0, если физический размер изображения неизвестен или
является динамическим. Также эта функция требует времени на выполнение нестандартной обработки изображения (20–30 мс)
и должна выполняться в фоновом потоке.

@return Указатель на объект \c UARCandidateImage, если базовая платформа ARPlatform успешно добавила изображение-кандидат в среде выполнения.
               В противном случае возвращает nullptr

`` /Script/GoogleARCoreBase.GoogleARCoreSessionFunctionLibrary:AddRuntimeCandidateImageFromRawbytes ``

