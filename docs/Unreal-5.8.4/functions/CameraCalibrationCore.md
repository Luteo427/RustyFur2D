# CameraCalibrationCore

[Все модули](README.md)

## `` CalibrationPointComponent:GetNamespacedPointNames ``

Собирает названия вспомогательных точек в пространстве имён и сам компонент.

@param OutNamespacedNames Массив имён, вносимых данной функцией. Опустошать не будет.

`` /Script/CameraCalibrationCore.CalibrationPointComponent:GetNamespacedPointNames ``

## `` CalibrationPointComponent:GetWorldLocation ``

Возвращает расположение вспомогательной точки (компонента) с указанным названием в мире

@param InPointName Название основной или вспомогательной точки. При отсутствии в пространстве имён название компонента будет иметь приоритет перед названием вспомогательной точки.
@param OutLocation Расположение указанной вспомогательной точки в мире.

@return True, если успешно.

`` /Script/CameraCalibrationCore.CalibrationPointComponent:GetWorldLocation ``

## `` CalibrationPointComponent:NamespacedSubpointName ``

Выводит имя заданной вспомогательной точки в пространстве имён. Не проверяет существование вспомогательной точки.

@param InSubpointName Имя вспомогательной точки в пространстве имён
@param OutNamespacedName Имя выводимой вспомогательной точки в пространстве имён

@return Возвращает "true", если операция прошла успешно

`` /Script/CameraCalibrationCore.CalibrationPointComponent:NamespacedSubpointName ``

## `` CalibrationPointComponent:RebuildVertices ``

Перестраивает визуализацию точки.

`` /Script/CameraCalibrationCore.CalibrationPointComponent:RebuildVertices ``

## `` CameraCalibrationCharucoBoard:GetCharucoBoardTexture ``

Получить сгенерированную текстуру доски Charuco

`` /Script/CameraCalibrationCore.CameraCalibrationCharucoBoard:GetCharucoBoardTexture ``

## `` CameraCalibrationCharucoBoard:GetCornerPosition ``

Получить положение определённого угла в трёхмерном пространстве по его идентификатору

`` /Script/CameraCalibrationCore.CameraCalibrationCharucoBoard:GetCornerPosition ``

## `` CameraCalibrationCharucoBoard:GetNumCorners ``

Получить общее количество углов доски Charuco

`` /Script/CameraCalibrationCore.CameraCalibrationCharucoBoard:GetNumCorners ``

## `` CameraCalibrationCharucoBoard:Rebuild ``

Перестраивает сетку доски и генерирует текстуру шаблона Charuco

`` /Script/CameraCalibrationCore.CameraCalibrationCharucoBoard:Rebuild ``

## `` CameraCalibrationCheckerboard:Rebuild ``

Перестраивает компоненты экземпляра, образующих эту шахматную доску

`` /Script/CameraCalibrationCore.CameraCalibrationCheckerboard:Rebuild ``

## `` CameraCalibrationSubsystem:GetCameraCalibrationStep ``

Возвращает шаг калибровки камеры по названию

`` /Script/CameraCalibrationCore.CameraCalibrationSubsystem:GetCameraCalibrationStep ``

## `` CameraCalibrationSubsystem:GetCameraCalibrationSteps ``

Возвращает массив названий возможных шагов калибровки камеры

`` /Script/CameraCalibrationCore.CameraCalibrationSubsystem:GetCameraCalibrationSteps ``

## `` CameraCalibrationSubsystem:GetCameraImageCenterAlgo ``

Возвращает алгоритм центрирования изображения по названию

`` /Script/CameraCalibrationCore.CameraCalibrationSubsystem:GetCameraImageCenterAlgo ``

## `` CameraCalibrationSubsystem:GetCameraImageCenterAlgos ``

Возвращает массив названий возможных алгоритмов центра изображения

`` /Script/CameraCalibrationCore.CameraCalibrationSubsystem:GetCameraImageCenterAlgos ``

## `` CameraCalibrationSubsystem:GetCameraNodalOffsetAlgo ``

Возвращает алгоритм узлового смещения по названию

`` /Script/CameraCalibrationCore.CameraCalibrationSubsystem:GetCameraNodalOffsetAlgo ``

## `` CameraCalibrationSubsystem:GetCameraNodalOffsetAlgos ``

Возвращает массив названий возможных алгоритмов узлового смещения

`` /Script/CameraCalibrationCore.CameraCalibrationSubsystem:GetCameraNodalOffsetAlgos ``

## `` CameraCalibrationSubsystem:GetDefaultLensFile ``

Получить используемый по умолчанию файл объектива.

`` /Script/CameraCalibrationCore.CameraCalibrationSubsystem:GetDefaultLensFile ``

## `` CameraCalibrationSubsystem:GetLensFile ``

Посредник на средстве выбора для получения необходимого файла объектива.

`` /Script/CameraCalibrationCore.CameraCalibrationSubsystem:GetLensFile ``

## `` CameraCalibrationSubsystem:GetOverlayMaterial ``

Возвращает материал наложения, связанный с входным названием наложенного слоя

`` /Script/CameraCalibrationCore.CameraCalibrationSubsystem:GetOverlayMaterial ``

## `` CameraCalibrationSubsystem:GetOverlayMaterialNames ``

Возвращает список всех слоёв, известных подсистеме
В список входят слои по умолчанию, перечисленные в настройках калибровки камеры,
а также любые наложения, зарегистрированные для данной подсистемы

`` /Script/CameraCalibrationCore.CameraCalibrationSubsystem:GetOverlayMaterialNames ``

## `` CameraCalibrationSubsystem:GetRegisteredLensModel ``

Вернуть подкласс ULensModel, зарегистрированный с названием модели ввода

`` /Script/CameraCalibrationCore.CameraCalibrationSubsystem:GetRegisteredLensModel ``

## `` CameraCalibrationSubsystem:SetDefaultLensFile ``

Получить используемый по умолчанию файл объектива.

`` /Script/CameraCalibrationCore.CameraCalibrationSubsystem:SetDefaultLensFile ``

## `` LensDistortionModelHandlerBase:GetDistortionDisplacementMap ``

Получить карту смещения развёртки, используемую для искажения неискажённого изображения

`` /Script/CameraCalibrationCore.LensDistortionModelHandlerBase:GetDistortionDisplacementMap ``

## `` LensDistortionModelHandlerBase:GetUndistortionDisplacementMap ``

Получить карту смещения развёртки, используемую для устранения искажения искажённого изображения

`` /Script/CameraCalibrationCore.LensDistortionModelHandlerBase:GetUndistortionDisplacementMap ``

## `` LensDistortionModelHandlerBase:IsModelSupported ``

Возвращает значение "true", если входная модель поддерживается этим обработчиком моделей, в противном случае возвращает "false".

`` /Script/CameraCalibrationCore.LensDistortionModelHandlerBase:IsModelSupported ``

## `` LensDistortionModelHandlerBase:SetDistortionState ``

Обновление состояния искажения объектива, перерасчёт фактора нерабочей области и установка всех параметров материала

`` /Script/CameraCalibrationCore.LensDistortionModelHandlerBase:SetDistortionState ``

## `` LensFile:AddDistortionPoint ``

Добавляет точку искажения на нашу карту. Если точка уже существует в этом местоположении, она обновляется

`` /Script/CameraCalibrationCore.LensFile:AddDistortionPoint ``

## `` LensFile:AddFocalLengthPoint ``

Добавляет точку фокусного расстояния на карту. Если точка уже существует в этом местоположении, она обновляется

`` /Script/CameraCalibrationCore.LensFile:AddFocalLengthPoint ``

## `` LensFile:AddImageCenterPoint ``

Добавляет точку ImageCenter на карту. Если точка уже существует в этом местоположении, она обновляется

`` /Script/CameraCalibrationCore.LensFile:AddImageCenterPoint ``

## `` LensFile:AddNodalOffsetPoint ``

Добавляет точку NodalOffset на нашу карту. Если точка уже существует в этом местоположении, она обновляется

`` /Script/CameraCalibrationCore.LensFile:AddNodalOffsetPoint ``

## `` LensFile:AddSTMapPoint ``

Добавляет точку STMap на нашу карту. Если точка уже существует в этом местоположении, она обновляется

`` /Script/CameraCalibrationCore.LensFile:AddSTMapPoint ``

## `` LensFile:ChangeFocusPoint ``

Изменяет значение точки фокусировки

`` /Script/CameraCalibrationCore.LensFile:ChangeFocusPoint ``

## `` LensFile:ChangeZoomPoint ``

Изменяет значение точки приближения/отдаления

`` /Script/CameraCalibrationCore.LensFile:ChangeZoomPoint ``

## `` LensFile:ClearAll ``

Удаляет все точки для всех таблиц

`` /Script/CameraCalibrationCore.LensFile:ClearAll ``

## `` LensFile:ClearData ``

Удаляет таблицу, связанную с категорией данных

`` /Script/CameraCalibrationCore.LensFile:ClearData ``

## `` LensFile:EvaluateDistortionData ``

Строит карту искажений по точке расчёта

`` /Script/CameraCalibrationCore.LensFile:EvaluateDistortionData ``

## `` LensFile:EvaluateDistortionParameters ``

Возвращает интерполированные параметры искажения

`` /Script/CameraCalibrationCore.LensFile:EvaluateDistortionParameters ``

## `` LensFile:EvaluateFocalLength ``

Возвращает интерполированное фокусное расстояние

`` /Script/CameraCalibrationCore.LensFile:EvaluateFocalLength ``

## `` LensFile:EvaluateImageCenterParameters ``

Возвращает интерполированные параметры центра изображения на основе входного значения фокусировки и масштабирования

`` /Script/CameraCalibrationCore.LensFile:EvaluateImageCenterParameters ``

## `` LensFile:EvaluateNodalPointOffset ``

Возвращает интерполированное смещение узловой точки на основе входного значения фокусировки и масштабирования

`` /Script/CameraCalibrationCore.LensFile:EvaluateNodalPointOffset ``

## `` LensFile:EvaluateNormalizedFocus ``

Возвращает интерполированное значение фокуса с учётом нормализованного значения ввода и распределения

`` /Script/CameraCalibrationCore.LensFile:EvaluateNormalizedFocus ``

## `` LensFile:EvaluateNormalizedIris ``

Возвращает интерполированное значение ирисовой диафрагмы с учётом нормализованного значения ввода и распределения

`` /Script/CameraCalibrationCore.LensFile:EvaluateNormalizedIris ``

## `` LensFile:GetDistortionPoint ``

Получает точку искажения при указанном фокусе и приближении, возвращая false, если точка не существует

`` /Script/CameraCalibrationCore.LensFile:GetDistortionPoint ``

## `` LensFile:GetDistortionPoints ``

Получает все структуры точек искажения с фокусом, масштабированием и информацией

`` /Script/CameraCalibrationCore.LensFile:GetDistortionPoints ``

## `` LensFile:GetFocalLengthPoint ``

Получает точку фокусного расстояния при указанном фокусе и приближении, возвращая false, если точка не существует

`` /Script/CameraCalibrationCore.LensFile:GetFocalLengthPoint ``

## `` LensFile:GetFocalLengthPoints ``

Получает все структуры точек фокусного расстояния с фокусом, масштабированием и информацией

`` /Script/CameraCalibrationCore.LensFile:GetFocalLengthPoints ``

## `` LensFile:GetImageCenterPoint ``

Получает точку центра изображения при указанном фокусе и приближении, возвращая false, если точка не существует

`` /Script/CameraCalibrationCore.LensFile:GetImageCenterPoint ``

## `` LensFile:GetImageCenterPoints ``

Получает все структуры точек центра изображения с фокусом, масштабированием и информацией

`` /Script/CameraCalibrationCore.LensFile:GetImageCenterPoints ``

## `` LensFile:GetNodalOffsetPoint ``

Получает точку узлового смещения при указанном фокусе и приближении, возвращая false, если точка не существует

`` /Script/CameraCalibrationCore.LensFile:GetNodalOffsetPoint ``

## `` LensFile:GetNodalOffsetPoints ``

Получает все структуры точек узлового смещения с фокусом, масштабированием и информацией

`` /Script/CameraCalibrationCore.LensFile:GetNodalOffsetPoints ``

## `` LensFile:GetSTMapPoint ``

Получает точку карты ST при указанном фокусе и приближении. Возвращает false, если точка не существует

`` /Script/CameraCalibrationCore.LensFile:GetSTMapPoint ``

## `` LensFile:GetSTMapPoints ``

Получает все структуры точек карты ST с фокусом, масштабированием и информацией

`` /Script/CameraCalibrationCore.LensFile:GetSTMapPoints ``

## `` LensFile:GetTotalPointNum ``

Возвращает общее число точек для указанной категории

`` /Script/CameraCalibrationCore.LensFile:GetTotalPointNum ``

## `` LensFile:HasFocusEncoderMapping ``

Настроена или нет привязка модулятора фокуса

`` /Script/CameraCalibrationCore.LensFile:HasFocusEncoderMapping ``

## `` LensFile:HasFocusPoint ``

Проверяет, есть или нет точка фокусировки для указанного фокуса в категории данных

`` /Script/CameraCalibrationCore.LensFile:HasFocusPoint ``

## `` LensFile:HasIrisEncoderMapping ``

Настроена или нет привязка модулятора ирисовой диафрагмы

`` /Script/CameraCalibrationCore.LensFile:HasIrisEncoderMapping ``

## `` LensFile:HasSamples ``

Возвращает значение, указывающее, содержит или нет категория образцы данных

`` /Script/CameraCalibrationCore.LensFile:HasSamples ``

## `` LensFile:HasZoomPoint ``

Удаляет точку масштабирования

`` /Script/CameraCalibrationCore.LensFile:HasZoomPoint ``

## `` LensFile:MergeFocusPoint ``

Объединяет содержимое одной точки фокусировки с другой точкой фокусировки.

`` /Script/CameraCalibrationCore.LensFile:MergeFocusPoint ``

## `` LensFile:RemoveFocusPoint ``

Удаляет точку фокусировки

`` /Script/CameraCalibrationCore.LensFile:RemoveFocusPoint ``

## `` LensFile:RemoveZoomPoint ``

Удаляет точку масштабирования

`` /Script/CameraCalibrationCore.LensFile:RemoveZoomPoint ``

