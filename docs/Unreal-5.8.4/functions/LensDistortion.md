# LensDistortion

[Все модули](README.md)

## `` LensDistortionBlueprintLibrary:DrawUVDisplacementToRenderTarget ``

Отрисовывает карту смещения UV-развёртки в пределах выходной динамической текстуры.
- Красный и зелёный каналы содержат смещение с искажением;
- Синий и альфа-каналы содержат смещение без искажения.
@param DistortedHorizontalFOV Искажённая отрисовка желаемой горизонтальной области видимости.
@param DistortedAspectRatio Искажённая отрисовка желаемого соотношения сторон.
@param UndistortOverscanFactor Фактор нерабочей области при неискажённой отрисовке.
@param OutputRenderTarget Динамическая текстура для отрисовки. Не обязательно иметь такое же разрешение или соотношение сторон, как у искажённой отрисовки.
@param OutputMultiply Фактор умножения, применяемый при смещении.
@param OutputAdd Значение, добавляемое к умноженному значению смещения до его сохранения в выходной динамической текстуре.

`` /Script/LensDistortion.LensDistortionBlueprintLibrary:DrawUVDisplacementToRenderTarget ``

## `` LensDistortionBlueprintLibrary:EqualEqual_CompareLensDistortionModels ``

Возвращает значение "истина", если A равно B (A == B)

`` /Script/LensDistortion.LensDistortionBlueprintLibrary:EqualEqual_CompareLensDistortionModels ``

## `` LensDistortionBlueprintLibrary:GetUndistortOverscanFactor ``

Возвращает необходимый коэффициент нерабочей области для отрисовки без искажений, предотвращающий появление неотрисованных искажённых пикселей.

`` /Script/LensDistortion.LensDistortionBlueprintLibrary:GetUndistortOverscanFactor ``

## `` LensDistortionBlueprintLibrary:NotEqual_CompareLensDistortionModels ``

Возвращает true, если A не равно B (A != B)

`` /Script/LensDistortion.LensDistortionBlueprintLibrary:NotEqual_CompareLensDistortionModels ``

