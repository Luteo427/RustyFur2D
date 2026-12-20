# MLDeformerFrameworkEditor

[Все модули](README.md)

## `` MLDeformerGeomCacheTrainingModel:GenerateBasicInputsAndOutputBuffers ``

Выполнить выборку всех входных кадров.

`` /Script/MLDeformerFrameworkEditor.MLDeformerGeomCacheTrainingModel:GenerateBasicInputsAndOutputBuffers ``

## `` MLDeformerTrainingModel:GetMaskIndexPerSampleArray ``

Для каждого полученного образца здесь содержится индекс внутри маски, возвращённый массивом GetTrainingInputAnimMasks().

`` /Script/MLDeformerFrameworkEditor.MLDeformerTrainingModel:GetMaskIndexPerSampleArray ``

## `` MLDeformerTrainingModel:GetModel ``

Получить объект модели ML Deformer в среде выполнения.

`` /Script/MLDeformerFrameworkEditor.MLDeformerTrainingModel:GetModel ``

## `` MLDeformerTrainingModel:GetNeedsResampling ``

Проверить, нужно ли повторно создать выборку входов и выходов, или можно использовать кэшированную версию.
Вернёт true, если какие-либо входы изменились, что указывает на необходимость пересоздания кэшированных данных.
@return Возвращает значение true, когда необходимо пересоздать какие-либо кэшированные данные, в противном случае возвращает false.

`` /Script/MLDeformerFrameworkEditor.MLDeformerTrainingModel:GetNeedsResampling ``

## `` MLDeformerTrainingModel:GetNumberSampleCurves ``

Получить количество входных кривых.

`` /Script/MLDeformerFrameworkEditor.MLDeformerTrainingModel:GetNumberSampleCurves ``

## `` MLDeformerTrainingModel:GetNumberSampleDeltas ``

Получить количество изменений вершин.

`` /Script/MLDeformerFrameworkEditor.MLDeformerTrainingModel:GetNumberSampleDeltas ``

## `` MLDeformerTrainingModel:GetNumberSampleTransforms ``

Получить количество входных преобразований. Это количество костей.

`` /Script/MLDeformerFrameworkEditor.MLDeformerTrainingModel:GetNumberSampleTransforms ``

## `` MLDeformerTrainingModel:GetTrainingInputAnimMaskData ``

Получить данные по каждой вершине для заданного названия маски. Название маски должно быть таким, которое будет присутствовать в массиве, возвращаемом при помощи GetTrainingInputAnimMasks.

`` /Script/MLDeformerFrameworkEditor.MLDeformerTrainingModel:GetTrainingInputAnimMaskData ``

## `` MLDeformerTrainingModel:GetTrainingInputAnimMasks ``

Получить названия всех допустимых масок анимации для обучения. Они являются допустимыми, если они используются, анимация включена, а атрибут присутствует на скелетной сетке.

`` /Script/MLDeformerFrameworkEditor.MLDeformerTrainingModel:GetTrainingInputAnimMasks ``

## `` MLDeformerTrainingModel:NextSample ``

Отобрать следующую пробу. Обновит значения дельта, значения кривой и массивы вращения костей со значениями, отобранными в следующем кадре.
Возвращает значение false, если обнаружено несоответствие или отобрано больше проб, чем указано в NumSamples().

`` /Script/MLDeformerFrameworkEditor.MLDeformerTrainingModel:NextSample ``

## `` MLDeformerTrainingModel:NumSamples ``

Получить количество образцов в этом наборе данных. Это количество образцов кадров, на котором необходимо выполнять обучение.

`` /Script/MLDeformerFrameworkEditor.MLDeformerTrainingModel:NumSamples ``

## `` MLDeformerTrainingModel:ResetSampling ``

Начинает процедуру семплирования заново. Если нужно итерировать по указанному набору данных несколько раз.

`` /Script/MLDeformerFrameworkEditor.MLDeformerTrainingModel:ResetSampling ``

## `` MLDeformerTrainingModel:SetDeviceList ``

Задать список возможных устройств обучения.

`` /Script/MLDeformerFrameworkEditor.MLDeformerTrainingModel:SetDeviceList ``

## `` MLDeformerTrainingModel:SetNeedsResampling ``

Указать, нужно ли повторно выбирать какие-либо данные из кэша, потому что наши входные активы или другие соответствующие настройки изменились, и это может привести к недействительности кэшированных данных.

`` /Script/MLDeformerFrameworkEditor.MLDeformerTrainingModel:SetNeedsResampling ``

## `` MLDeformerTrainingModel:SetNumFloatsPerCurve ``

Установить количество значений с плавающей запятой на каждую кривую. Значение по умолчанию — единица.

`` /Script/MLDeformerFrameworkEditor.MLDeformerTrainingModel:SetNumFloatsPerCurve ``

