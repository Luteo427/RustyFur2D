# TrackingAlignment

[Все модули](README.md)

## `` TrackingAlignmentCalibrationProfile:CaptureSample ``

Захватить и добавить новый образец для TrackerAActors и TrackerBActors и записать его в выходной параметр NewSample.

`` /Script/TrackingAlignment.TrackingAlignmentCalibrationProfile:CaptureSample ``

## `` TrackingAlignmentCalibrationProfile:ClearSamples ``

Убрать все текущие образцы.

`` /Script/TrackingAlignment.TrackingAlignmentCalibrationProfile:ClearSamples ``

## `` TrackingAlignmentCalibrationProfile:RemoveSample ``

Удалить образец с заданным индексом.

`` /Script/TrackingAlignment.TrackingAlignmentCalibrationProfile:RemoveSample ``

## `` TrackingAlignmentFunctionLibrary:FindAndUpdateOriginActor ``

Для отслеживаемого актора найти и обновить его актор точки отсчёта, установив его непосредственным родительским актором.

`` /Script/TrackingAlignment.TrackingAlignmentFunctionLibrary:FindAndUpdateOriginActor ``

## `` TrackingAlignmentFunctionLibrary:GetAlignedTrackerBOrigin ``

Для заданного UTrackingAlignmentCalibrationProfile возвращает рассчитанное начало координат выравнивания для преобразования из пространства TrackerB в пространство TrackerA.
Использует OpenCV для решения задачи пространственного выравнивания путём калибровки с сопоставлением глаз с руками указанным методом калибровки.

`` /Script/TrackingAlignment.TrackingAlignmentFunctionLibrary:GetAlignedTrackerBOrigin ``

## `` TrackingAlignmentFunctionLibrary:GetMinimumRequiredTrackerAligmentSampleCount ``

Получает минимальное количество требуемых образцов выравнивания трекера для возможности расчёта значения Cam2Base.

`` /Script/TrackingAlignment.TrackingAlignmentFunctionLibrary:GetMinimumRequiredTrackerAligmentSampleCount ``

