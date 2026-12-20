# TimedDataMonitor

[Все модули](README.md)

## `` TimedDataMonitorSubsystem:ApplyTimeCorrection ``

Предположить, что все образцы данных были сняты одновременно и согласовать их с текущим временем платформы

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:ApplyTimeCorrection ``

## `` TimedDataMonitorSubsystem:CalibrateLatent ``

Изменить смещение поставщика временных кодов для приведения в соответствие всех вводных данных и каналов.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:CalibrateLatent ``

## `` TimedDataMonitorSubsystem:DoesChannelExist ``

Вернуть true, если идентификатор является допустимым каналом.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:DoesChannelExist ``

## `` TimedDataMonitorSubsystem:DoesInputExist ``

Возвращает true, если идентификатор является допустимым входом.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:DoesInputExist ``

## `` TimedDataMonitorSubsystem:GetAllChannels ``

Получить список всех каналов.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetAllChannels ``

## `` TimedDataMonitorSubsystem:GetAllEnabledChannels ``

Получить список всех включённых каналов.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetAllEnabledChannels ``

## `` TimedDataMonitorSubsystem:GetAllInputs ``

Получить список всех входов.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetAllInputs ``

## `` TimedDataMonitorSubsystem:GetChannelBufferOverflowStat ``

Возвращает количество переполнений буфера, обнаруженных этим входом с момента последнего сброса.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetChannelBufferOverflowStat ``

## `` TimedDataMonitorSubsystem:GetChannelBufferUnderflowStat ``

Возвращает количество недополнений буфера, обнаруженных этим входом с момента последнего сброса.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetChannelBufferUnderflowStat ``

## `` TimedDataMonitorSubsystem:GetChannelConnectionState ``

Получить состояние канала.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetChannelConnectionState ``

## `` TimedDataMonitorSubsystem:GetChannelDataBufferSize ``

Если канал действительно поддерживает этот параметр, нужно получить текущее максимальное количество выборок этого канала.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetChannelDataBufferSize ``

## `` TimedDataMonitorSubsystem:GetChannelDisplayName ``

Возвращает отображаемое название входа.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetChannelDisplayName ``

## `` TimedDataMonitorSubsystem:GetChannelEvaluationDistanceToNewestSampleMean ``

Возвращает среднее расстояние (в секундах) между временем оценки и новейшей выборкой

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetChannelEvaluationDistanceToNewestSampleMean ``

## `` TimedDataMonitorSubsystem:GetChannelEvaluationDistanceToNewestSampleStandardDeviation ``

Возвращает стандартное отклонение расстояния в секундах между временем расчёта и новейшей выборкой

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetChannelEvaluationDistanceToNewestSampleStandardDeviation ``

## `` TimedDataMonitorSubsystem:GetChannelEvaluationDistanceToOldestSampleMean ``

Возвращает среднее расстояние (в секундах) между временем оценки и старейшей выборкой

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetChannelEvaluationDistanceToOldestSampleMean ``

## `` TimedDataMonitorSubsystem:GetChannelEvaluationDistanceToOldestSampleStandardDeviation ``

Возвращает стандартное отклонение расстояния в секундах между временем расчёта и самой старой выборкой

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetChannelEvaluationDistanceToOldestSampleStandardDeviation ``

## `` TimedDataMonitorSubsystem:GetChannelEvaluationState ``

Получить состояние оценки канала.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetChannelEvaluationState ``

## `` TimedDataMonitorSubsystem:GetChannelFrameDataTimes ``

Получить время выборки каждого кадра в канале

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetChannelFrameDataTimes ``

## `` TimedDataMonitorSubsystem:GetChannelFrameDroppedStat ``

Возвращает количество пропущенных кадров к моменту этого ввода после последнего сброса.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetChannelFrameDroppedStat ``

## `` TimedDataMonitorSubsystem:GetChannelInput ``

Вернуть ввод этого канала.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetChannelInput ``

## `` TimedDataMonitorSubsystem:GetChannelLastEvaluationDataStat ``

Извлекает информацию о последней оценке
Возвращает значение true, если идентификатор был найден

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetChannelLastEvaluationDataStat ``

## `` TimedDataMonitorSubsystem:GetChannelNewestDataTime ``

Получить последнее время выборки канала.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetChannelNewestDataTime ``

## `` TimedDataMonitorSubsystem:GetChannelNumberOfSamples ``

Получить количество доступных выборок данных.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetChannelNumberOfSamples ``

## `` TimedDataMonitorSubsystem:GetChannelOldestDataTime ``

Получить самое первое время выборки канала.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetChannelOldestDataTime ``

## `` TimedDataMonitorSubsystem:GetEvaluationState ``

Получить худшее состояние расчёта всех входов.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetEvaluationState ``

## `` TimedDataMonitorSubsystem:GetInputChannels ``

Возвратить список всех каналов, входящих в состав ввода.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetInputChannels ``

## `` TimedDataMonitorSubsystem:GetInputConnectionState ``

Получить наихудший статус всех каналов этого ввода.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetInputConnectionState ``

## `` TimedDataMonitorSubsystem:GetInputDataBufferSize ``

Получить размер буфера, используемого входными данными.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetInputDataBufferSize ``

## `` TimedDataMonitorSubsystem:GetInputDisplayName ``

Возвращает отображаемое название входа.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetInputDisplayName ``

## `` TimedDataMonitorSubsystem:GetInputEnabled ``

Включён ли ввод в мониторе.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetInputEnabled ``

## `` TimedDataMonitorSubsystem:GetInputEvaluationDistanceToNewestSampleMean ``

Возвращает максимальное среднее расстояние (в секундах) между временем оценки и последней выборкой

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetInputEvaluationDistanceToNewestSampleMean ``

## `` TimedDataMonitorSubsystem:GetInputEvaluationDistanceToNewestSampleStandardDeviation ``

Возвращает стандартное отклонение расстояния в секундах между временем расчёта и новейшей выборкой

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetInputEvaluationDistanceToNewestSampleStandardDeviation ``

## `` TimedDataMonitorSubsystem:GetInputEvaluationDistanceToOldestSampleMean ``

Возвращает минимальное среднее расстояние (в секундах) между временем оценки и последней выборкой

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetInputEvaluationDistanceToOldestSampleMean ``

## `` TimedDataMonitorSubsystem:GetInputEvaluationDistanceToOldestSampleStandardDeviation ``

Возвращает стандартное отклонение расстояния в секундах между временем расчёта и самой старой выборкой

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetInputEvaluationDistanceToOldestSampleStandardDeviation ``

## `` TimedDataMonitorSubsystem:GetInputEvaluationOffsetInFrames ``

Получить смещение в кадрах (см. GetEvaluationType), используемое при оценке.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetInputEvaluationOffsetInFrames ``

## `` TimedDataMonitorSubsystem:GetInputEvaluationOffsetInSeconds ``

Получить смещение в секундах или кадрах (см. GetEvaluationType), используемое при оценке.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetInputEvaluationOffsetInSeconds ``

## `` TimedDataMonitorSubsystem:GetInputEvaluationState ``

Получить наихудший статус оценки всех каналов этого ввода.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetInputEvaluationState ``

## `` TimedDataMonitorSubsystem:GetInputEvaluationType ``

Получить тип способа расчёта входа.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetInputEvaluationType ``

## `` TimedDataMonitorSubsystem:GetInputFrameRate ``

Получить частоту кадров, при которой производятся образцы.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetInputFrameRate ``

## `` TimedDataMonitorSubsystem:GetInputNewestDataTime ``

Получить последнее время образца для всех каналов в этом вводе.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetInputNewestDataTime ``

## `` TimedDataMonitorSubsystem:GetInputOldestDataTime ``

Получить самое первое время образца для всех каналов в этом вводе.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:GetInputOldestDataTime ``

## `` TimedDataMonitorSubsystem:IsChannelEnabled ``

Включён ли канал в мониторе.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:IsChannelEnabled ``

## `` TimedDataMonitorSubsystem:IsDataBufferSizeControlledByInput ``

Поддерживает ли канал размер буфера, отличный от входного.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:IsDataBufferSizeControlledByInput ``

## `` TimedDataMonitorSubsystem:ResetAllBufferStats ``

Сбрасывает показатели всех входов.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:ResetAllBufferStats ``

## `` TimedDataMonitorSubsystem:SetChannelDataBufferSize ``

Установите максимальное количество образцов канала, если это поддерживается каналом.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:SetChannelDataBufferSize ``

## `` TimedDataMonitorSubsystem:SetChannelEnabled ``

Включает или отключает ввод с монитора.
Ввод всё ещё будет рассчитываться, однако статистика не будет отслеживаться/использоваться для калибровки.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:SetChannelEnabled ``

## `` TimedDataMonitorSubsystem:SetInputDataBufferSize ``

Установить размер буфера, используемого входными данными.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:SetInputDataBufferSize ``

## `` TimedDataMonitorSubsystem:SetInputEnabled ``

Задать все каналы для ввода, включённого на мониторе.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:SetInputEnabled ``

## `` TimedDataMonitorSubsystem:SetInputEvaluationOffsetInFrames ``

Установить смещение в кадрах (см. GetEvaluationType), используемое при оценке.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:SetInputEvaluationOffsetInFrames ``

## `` TimedDataMonitorSubsystem:SetInputEvaluationOffsetInSeconds ``

Установить смещение в секундах или кадрах (см. GetEvaluationType), используемое при оценке.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:SetInputEvaluationOffsetInSeconds ``

## `` TimedDataMonitorSubsystem:SetInputEvaluationType ``

Установить тип расчёта ввода.

`` /Script/TimedDataMonitor.TimedDataMonitorSubsystem:SetInputEvaluationType ``

