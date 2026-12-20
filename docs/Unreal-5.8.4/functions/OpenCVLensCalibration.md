# OpenCVLensCalibration

[Все модули](README.md)

## `` OpenCVLensCalibrator:CalculateLensParameters ``

@param LensDistortionParameters Данные рассчитанного искажения изображения, переданного в калибратор.
@param MarginOfError Возвращённая ошибка повторного проецирования калибровки
@param CameraViewInfo Возвращённая информация о поле обзора камеры, полученная из параметров калибровки
@return True, если есть достаточно данных для расчёта искажения

`` /Script/OpenCVLensCalibration.OpenCVLensCalibrator:CalculateLensParameters ``

## `` OpenCVLensCalibrator:CreateCalibrator ``

@param BoardWidth Ширина шахматной доски для калибровки камеры, рассчитываемая как количество внутренних рёбер.
@param BoardHeight Высота шахматной доски для калибровки камеры, рассчитываемая как количество внутренних рёбер.
@param SquareSize Ширина каждого квадрата в (потенциально произвольных) единицах мира.
@param bUseFisheyeModel Указывает, должен ли инструмент калибровки использовать модель камеры с объективом "рыбий глаз" из OpenCV

`` /Script/OpenCVLensCalibration.OpenCVLensCalibrator:CreateCalibrator ``

## `` OpenCVLensCalibrator:FeedImage ``

Передаёт изображение для калибровки. Где-то на изображении должна быть шахматная доска.
Передаваемые изображения должны быть с одной и той же камеры.
@return Возвращает значение true, если калибратор обнаружил на изображении шахматную доску.

`` /Script/OpenCVLensCalibration.OpenCVLensCalibrator:FeedImage ``

## `` OpenCVLensCalibrator:FeedRenderTarget ``

Передаёт динамическую текстуру для калибровки. Где-то на изображении должна быть шахматная доска.
Передаваемые изображения должны быть с одной и той же камеры.
@return Возвращает значение true, если калибратор обнаружил на изображении шахматную доску.

`` /Script/OpenCVLensCalibration.OpenCVLensCalibrator:FeedRenderTarget ``

