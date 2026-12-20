# OpenCVLensDistortion

[Все модули](README.md)

## `` OpenCVLensDistortionBlueprintLibrary:CreateUndistortUVDisplacementMap ``

Создаёт текстуру, содержащую DisplacementMap в красном и зелёном каналах для предоставления изображения с камеры без искажения.
Обработка этого вызова может занять некоторое время в зависимости от разрешения.
@param LensParameters Параметры искажения объектива, с помощью которых можно вычислить карту смещения UV-развёрток.
@param ImageSize Размер изображения с камеры без искажения в пикселях. Уменьшение разрешения будет оказывать влияние.
@param CroppingFactor Единица означает, что OpenCV попытается обрезать все пустые пиксели, возникающие в результате обработки (по сути, изменяя масштаб изображения). При значении ноль все пиксели сохраняются.
@param CameraViewInfo Информация, вычисленная с помощью OpenCV о пространстве без искажения. Может использоваться с SceneCapture для настройки поля зрения.
@return Текстура Texture2D, содержащая карту смещения пространства для преобразования из искажённого в неискажённое состояние.

`` /Script/OpenCVLensDistortion.OpenCVLensDistortionBlueprintLibrary:CreateUndistortUVDisplacementMap ``

## `` OpenCVLensDistortionBlueprintLibrary:DrawDisplacementMapToRenderTarget ``

Отрисовывает карту смещения UV-развёртки в пределах выходной динамической текстуры.
- Красный и зелёный каналы содержат искажённое состояние для смещения без искажения;
- Синий и альфа-каналы содержат неискажённое состояние для смещения с искажением.
@param WorldContextObject Текущий мир для получения настроек отрисовки (к примеру, уровень функций).
@param OutputRenderTarget Динамическая текстура для отрисовки. Не обязательно иметь такое же разрешение или соотношение сторон, как у искажённой отрисовки.
@param PreComputedUndistortDisplacementMap Искажённое состояние для смещения без искажения, заранее рассчитанное с помощью OpenCV в движке или из внешнего ресурса.

`` /Script/OpenCVLensDistortion.OpenCVLensDistortionBlueprintLibrary:DrawDisplacementMapToRenderTarget ``

## `` OpenCVLensDistortionBlueprintLibrary:EqualEqual_CompareLensDistortionModels ``

Возвращает значение "истина", если A равно B (A == B)

`` /Script/OpenCVLensDistortion.OpenCVLensDistortionBlueprintLibrary:EqualEqual_CompareLensDistortionModels ``

## `` OpenCVLensDistortionBlueprintLibrary:NotEqual_CompareLensDistortionModels ``

Возвращает true, если A не равно B (A != B)

`` /Script/OpenCVLensDistortion.OpenCVLensDistortionBlueprintLibrary:NotEqual_CompareLensDistortionModels ``

