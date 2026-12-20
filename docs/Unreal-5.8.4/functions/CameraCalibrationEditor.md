# CameraCalibrationEditor

[Все модули](README.md)

## `` AutoCalibrationTest:RunTests ``

Запускает набор калибровочных тестов, определенный во входном файле.

`` /Script/CameraCalibrationEditor.AutoCalibrationTest:RunTests ``

## `` LensDistortionSolver:GetDisplayName ``

Получить название этого класса решения для отображения в интерфейсе редактора

`` /Script/CameraCalibrationEditor.LensDistortionSolver:GetDisplayName ``

## `` LensDistortionSolver:IsEnabled ``

Получить название этого класса решения для отображения в интерфейсе редактора

`` /Script/CameraCalibrationEditor.LensDistortionSolver:IsEnabled ``

## `` LensDistortionSolver:IsRunning ``

Возвращает значение true, если решение в данный момент работает, и false — если оно отменено. Решение должно сопровождаться вызовом в особо важных циклах, чтобы реагировать на запросы на отмену.

`` /Script/CameraCalibrationEditor.LensDistortionSolver:IsRunning ``

## `` LensDistortionSolver:Solve ``

Калибровать внутренние параметры камеры и искажение по входному множеству значений соответствия 3D–2D точек и предполагаемым исходным внутренним параметрам камеры.

`` /Script/CameraCalibrationEditor.LensDistortionSolver:Solve ``

