# MetaHumanCalibrationGenerator

[Все модули](README.md)

## `` MetaHumanCalibrationBatchLibrary:BatchGenerateCalibration ``

Запустить генерацию калибровки для нескольких ресурсов UFootageCaptureData с автоматическими значениями по умолчанию.

Для каждого ресурса создаёт параметры по умолчанию через ConstructDefaultOptionsForCaptureData
и запускает калибровку с автоматическим выбором кадров. Вывод размещается рядом с каждым ресурсом CaptureData
ресурса. Это простейшая точка входа для пакетной обработки.

@param CaptureDataAssets Ресурсы данных записи видеозаписи для обработки.
@param BoardConfig Конфигурация шаблона калибровочного узора (общие размеры и размер квадратов).
@return Результаты для каждого ресурса в порядке ввода.

`` /Script/MetaHumanCalibrationGenerator.MetaHumanCalibrationBatchLibrary:BatchGenerateCalibration ``

## `` MetaHumanCalibrationBatchLibrary:BatchGenerateCalibrationWithOptions ``

Запустить генерацию калибровки с параметрами для каждого ресурса для полного контроля.

Каждый ресурс CaptureData сочетается с соответствующим объектом Options. Если объект Options
имеет пустой SelectedFrames, используется автоматический выбор кадров, и
массив SelectedFrames на объекте Options будет заполнен.

@param CaptureDataAssets Ресурсы данных записи видеозаписи для обработки.
@param BoardConfig Конфигурация шаблона калибровочного узора (общие размеры и размер квадратов).
@param OptionsPerAsset Настройки для каждого ресурса (должны иметь ту же длину, что и InCaptureDataAssets).
@return Результаты для каждого ресурса в порядке ввода.

`` /Script/MetaHumanCalibrationGenerator.MetaHumanCalibrationBatchLibrary:BatchGenerateCalibrationWithOptions ``

## `` MetaHumanCalibrationBatchLibrary:ConstructDefaultOptionsForCaptureData ``

Создаёт параметры UMetaHumanCalibrationGeneratorOptions по умолчанию для ресурса CaptureData.

Задаёт AssetName как CC_<CaptureDataName>, PackagePath — тот же каталог, что и у ресурса
CaptureData, AreaOfInterest — границы полного кадра для каждой камеры, SharpnessThreshold
— 5.0, а bAutoSaveAssets — true. SelectedFrames остаётся пустым, чтобы использовался автоматический 
выбор кадров.

Возвращаемые параметры можно настроить перед передачей в BatchGenerateCalibrationWithOptions.

@param CaptureData Ресурс данных захвата для настройки параметров.
@return Новый объект Options с подходящими значениями по умолчанию или nullptr, если CaptureData равен null.

`` /Script/MetaHumanCalibrationGenerator.MetaHumanCalibrationBatchLibrary:ConstructDefaultOptionsForCaptureData ``

