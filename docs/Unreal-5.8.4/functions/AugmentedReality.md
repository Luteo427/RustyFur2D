# AugmentedReality

[Все модули](README.md)

## `` ARBlueprintLibrary:AddManualEnvironmentCaptureProbe ``

Добавляет зонд сбора данных среды в мир дополненной реальности

`` /Script/AugmentedReality.ARBlueprintLibrary:AddManualEnvironmentCaptureProbe ``

## `` ARBlueprintLibrary:AddRuntimeCandidateImage ``

Создать объект ARCandidateImage и добавить его в список ARCandidateImageList заданного объекта \c UARSessionConfig.

Учтите, что для вступления изменений в силу необходимо перезапустить сеанс дополненной реальности с добавленным объектом \c UARSessionConfig.

На платформе ARCore можно оставить значение PhysicalWidth равным 0, если физический размер изображения неизвестен или
является динамическим. Также эта функция требует времени на выполнение нестандартной обработки изображения (20–30 мс)
и должна выполняться в фоновом потоке.

@return Указатель на объект \c UARCandidateImage, если базовая платформа ARPlatform успешно добавила изображение-кандидат в среде выполнения.
               В противном случае возвращает nullptr.

`` /Script/AugmentedReality.ARBlueprintLibrary:AddRuntimeCandidateImage ``

## `` ARBlueprintLibrary:AddTrackedPointWithName ``

Вручную добавить именную отслеживаемую точку с преобразованием в мире.
@WorldTransform: преобразование в пространстве мира, где должна быть создана точка.
@PointName: название создаваемой точки, не должно быть пустым.
@bDeletePointsWithSameName: удалить существующие точки с таким названием.
@return Возвращает статус успешного завершения операции.
Обратите внимание: эта операция является асинхронной — воспользоваться добавленной точкой можно будет только через несколько кадров.

`` /Script/AugmentedReality.ARBlueprintLibrary:AddTrackedPointWithName ``

## `` ARBlueprintLibrary:CalculateAlignmentTransform ``

Рассчитывает преобразование, соответствующее двум системам координат. Запрашивает преобразование одной и той же известной точки в каждой системе координат.

`` /Script/AugmentedReality.ARBlueprintLibrary:CalculateAlignmentTransform ``

## `` ARBlueprintLibrary:CalculateClosestIntersection ``

Помощники по выравниванию

`` /Script/AugmentedReality.ARBlueprintLibrary:CalculateClosestIntersection ``

## `` ARBlueprintLibrary:DebugDrawPin ``

Рисование данного \c UARPin в целях отладки.

`` /Script/AugmentedReality.ARBlueprintLibrary:DebugDrawPin ``

## `` ARBlueprintLibrary:DebugDrawTrackedGeometry ``

Получив некоторый геометрический объект реального мира, отслеживаемый системой дополненной реальности, изображает его на экране в целях отладки (в упрощённом виде)

`` /Script/AugmentedReality.ARBlueprintLibrary:DebugDrawTrackedGeometry ``

## `` ARBlueprintLibrary:FindTrackedPointsByName ``

@return Список отслеживаемых точек с заданным названием

`` /Script/AugmentedReality.ARBlueprintLibrary:FindTrackedPointsByName ``

## `` ARBlueprintLibrary:GetARSessionStatus ``

Необходимо проверять состояние сеанса дополненной реальности на каждом кадре и принимать соответствующие меры.
например, если сеанс завершился по неожиданной причине, вы можете предложить пользователю перезапустить сеанс

@return Возвращает статус текущего сеанса дополненной реальности, например: Выполняется или Не выполняется по определённой причине.

`` /Script/AugmentedReality.ARBlueprintLibrary:GetARSessionStatus ``

## `` ARBlueprintLibrary:GetARTexture ``

@return текстуру дополненной реальности для указанного типа

`` /Script/AugmentedReality.ARBlueprintLibrary:GetARTexture ``

## `` ARBlueprintLibrary:GetARWorldScale ``

@return масштаб мира в AR, см. "SetARWorldScale"

`` /Script/AugmentedReality.ARBlueprintLibrary:GetARWorldScale ``

## `` ARBlueprintLibrary:GetAlignmentTransform ``

@return преобразование выравнивания, см. "SetAlignmentTransform"

`` /Script/AugmentedReality.ARBlueprintLibrary:GetAlignmentTransform ``

## `` ARBlueprintLibrary:GetAllGeometries ``

@return список всей геометрии реального мира, которая сейчас видна в системе дополненной реальности

`` /Script/AugmentedReality.ARBlueprintLibrary:GetAllGeometries ``

## `` ARBlueprintLibrary:GetAllGeometriesByClass ``

@return список всей геометрии реального мира указанного класса, которая сейчас видна в системе дополненной реальности

`` /Script/AugmentedReality.ARBlueprintLibrary:GetAllGeometriesByClass ``

## `` ARBlueprintLibrary:GetAllPins ``

Получает список всех объектов \c UARPin, которые в данный момент используются в сеансе дополненной реальности для соединения виртуальных объектов с отслеживаемыми местоположениями в реальном мире.

`` /Script/AugmentedReality.ARBlueprintLibrary:GetAllPins ``

## `` ARBlueprintLibrary:GetAllTracked2DPoses ``

@return все 2D позы, отслеживаемые системой дополненной реальности (AR)

`` /Script/AugmentedReality.ARBlueprintLibrary:GetAllTracked2DPoses ``

## `` ARBlueprintLibrary:GetCameraIntrinsics ``

@return встроенные характеристики камеры дополненной реальности.

`` /Script/AugmentedReality.ARBlueprintLibrary:GetCameraIntrinsics ``

## `` ARBlueprintLibrary:GetCurrentLightEstimate ``

Чтобы провести оценку освещения, можно настроить сеанс AugmentedReality.
Параметры оценки освещения можно настроить с помощью \c UARSessionConfig
, выбранной во время \c StartARSession(). В отношении этой функции предполагается, что вы приведёте
возвращённую \c UARLightEstimate к производному типу, соответствующему
конфигурации сеанса.

@return \c UARLighEstimate, которую можно привести к производному классу.

`` /Script/AugmentedReality.ARBlueprintLibrary:GetCurrentLightEstimate ``

## `` ARBlueprintLibrary:GetNumberOfTrackedFacesSupported ``

@return максимальное количество одновременно отслеживаемых лиц

`` /Script/AugmentedReality.ARBlueprintLibrary:GetNumberOfTrackedFacesSupported ``

## `` ARBlueprintLibrary:GetObjectClassificationAtLocation ``

Попробуйте определить классификацию объекта в месте расположения в мировом пространстве
@InWorldLocation: место в мире, где необходима классификация
@OutClassification: результат классификации
@OutClassificationLocation: место в мире, где производится вычисление для классификации
@MaxLocationDiff: макс. расстояние между указанным местом в мире и местом расположения классификации
@return: выполнен или нет расчёт допустимого результата классификации

`` /Script/AugmentedReality.ARBlueprintLibrary:GetObjectClassificationAtLocation ``

## `` ARBlueprintLibrary:GetPointCloud ``

@return вид облака необработанных точек сцены дополненной реальности

`` /Script/AugmentedReality.ARBlueprintLibrary:GetPointCloud ``

## `` ARBlueprintLibrary:GetSessionConfig ``

@return конфигурация, с которой началась текущая сессия.

`` /Script/AugmentedReality.ARBlueprintLibrary:GetSessionConfig ``

## `` ARBlueprintLibrary:GetSupportedVideoFormats ``

@return      Возвращает список поддерживаемых видеоформатов для этого устройства

`` /Script/AugmentedReality.ARBlueprintLibrary:GetSupportedVideoFormats ``

## `` ARBlueprintLibrary:GetTrackingQuality ``

@return Насколько эффективно работает система отслеживания в данный момент

`` /Script/AugmentedReality.ARBlueprintLibrary:GetTrackingQuality ``

## `` ARBlueprintLibrary:GetTrackingQualityReason ``

@return Причина текущего ограниченного состояния отслеживания

`` /Script/AugmentedReality.ARBlueprintLibrary:GetTrackingQualityReason ``

## `` ARBlueprintLibrary:GetWorldMappingStatus ``

@return текущий статус отображения мира для мира AR

`` /Script/AugmentedReality.ARBlueprintLibrary:GetWorldMappingStatus ``

## `` ARBlueprintLibrary:IsARPinLocalStoreReady ``

Готово ли локальное хранилище ARPin

@return                                      True, если локальное хранилище готово к использованию.

`` /Script/AugmentedReality.ARBlueprintLibrary:IsARPinLocalStoreReady ``

## `` ARBlueprintLibrary:IsARPinLocalStoreSupported ``

Локальное хранилище ARPin поддерживается?

@return                                      Возвращает true, если сохранение локального контакта поддерживается устройством/платформой.

`` /Script/AugmentedReality.ARBlueprintLibrary:IsARPinLocalStoreSupported ``

## `` ARBlueprintLibrary:IsARSupported ``

Проверяет поддержку функции дополненной реальности текущим устройством

`` /Script/AugmentedReality.ARBlueprintLibrary:IsARSupported ``

## `` ARBlueprintLibrary:IsSceneReconstructionSupported ``

@return если конкретный способ реконструкции мира поддерживается конкретным типом сессии на текущей платформе

`` /Script/AugmentedReality.ARBlueprintLibrary:IsSceneReconstructionSupported ``

## `` ARBlueprintLibrary:IsSessionTrackingFeatureSupported ``

@return Поддерживается или нет определённая функция сеанса с указанным типом сеанса на текущей платформе

`` /Script/AugmentedReality.ARBlueprintLibrary:IsSessionTrackingFeatureSupported ``

## `` ARBlueprintLibrary:IsSessionTypeSupported ``

Проверить поддержку этого типа сеанса текущей платформой дополненной реальности.
Например, способность вашего устройства отслеживать положение или только ориентацию.

`` /Script/AugmentedReality.ARBlueprintLibrary:IsSessionTypeSupported ``

## `` ARBlueprintLibrary:LineTraceTrackedObjects ``

Выполнить линейную трассировку относительно любого геометрического объекта реального мира, отслеживаемого системой дополненной реальности.

@param ScreenCoord            Координата точки на экране, из которой отбрасывается луч в пространство отслеживания.

@return Список \c FARTraceResult, отсортированный по расстоянию от камеры.

`` /Script/AugmentedReality.ARBlueprintLibrary:LineTraceTrackedObjects ``

## `` ARBlueprintLibrary:LineTraceTrackedObjects3D ``

Выполнить линейную трассировку относительно любого геометрического объекта реального мира, отслеживаемого системой дополненной реальности.

@param Start                                 Начальная точка трассировки в пространстве мира.
@param Start                                 Конечная точка трассировки в пространстве мира.

@return Список \c FARTraceResult, отсортированный по расстоянию от камеры.

`` /Script/AugmentedReality.ARBlueprintLibrary:LineTraceTrackedObjects3D ``

## `` ARBlueprintLibrary:LoadARPinsFromLocalStore ``

Загрузить все ARPins из локально сохранённых копий
Примечание. Многократная загрузка одного сохранённого контакта может привести к дублированию контактов ИЛИ их перезаписи.  Рекомендуется выполнять загрузку только однократно.

@return                                      Карта SaveName:ARPin.

`` /Script/AugmentedReality.ARBlueprintLibrary:LoadARPinsFromLocalStore ``

## `` ARBlueprintLibrary:PauseARSession ``

Приостановить выполнение сеанса дополненной реальности без очистки существующего состояния.

`` /Script/AugmentedReality.ARBlueprintLibrary:PauseARSession ``

## `` ARBlueprintLibrary:PinComponent ``

Прикрепить компонент Unreal к точке в пространстве отслеживания (т. е. в реальном мире).

@param ComponentToPin         Компонент, который должен быть прикреплён.
@param PinToWorldTransform    Преобразование (в пространстве мира Unreal), соответствующее
                              физическому расположению точки, в которой должен быть закреплён компонент.
@param TrackedGeometry        Необязательный геометрический объект реального мира, который распознаётся
                              системой дополненной реальности; любое изменение положения этого геометрического объекта
                              применяется к закреплённому компоненту.
@param DebugName              Необязательное имя, отображаемое при отрисовке
                              этого контакта в целях отладки.

@return Объект, представляющий контакт, соединяющий компонент \c ComponentToPin с точкой в реальном мире
        и опционально с \c TrackedGeometry.

`` /Script/AugmentedReality.ARBlueprintLibrary:PinComponent ``

## `` ARBlueprintLibrary:PinComponentToARPin ``

Привязать компонент к ARPin, чтобы при преобразовании компонента учитывалось влияние контакта.  Все ранее привязанные компоненты будут отсоединены.

@param ComponentToPin        Компонент, на который будет влиять контакт.
@param Pin                           Контакт, который будет влиять на компонент.

@return                                      True, если операция была успешной.

`` /Script/AugmentedReality.ARBlueprintLibrary:PinComponentToARPin ``

## `` ARBlueprintLibrary:PinComponentToTraceResult ``

Удобная версия \c PinComponent(), которую можно использовать совместно
с результатом вызова \c LineTraceTrackedObjects.

`` /Script/AugmentedReality.ARBlueprintLibrary:PinComponentToTraceResult ``

## `` ARBlueprintLibrary:RemoveARPinFromLocalStore ``

Удалить ARPin из локального хранилища
@param InName                        Имя сохранённого контакта для удаления.

`` /Script/AugmentedReality.ARBlueprintLibrary:RemoveARPinFromLocalStore ``

## `` ARBlueprintLibrary:RemoveAllARPinsFromLocalStore ``

Удалить все ARPins из локального хранилища

`` /Script/AugmentedReality.ARBlueprintLibrary:RemoveAllARPinsFromLocalStore ``

## `` ARBlueprintLibrary:RemovePin ``

Удалить контакт, чтобы он больше не обновлял ассоциированный с ним компонент.

`` /Script/AugmentedReality.ARBlueprintLibrary:RemovePin ``

## `` ARBlueprintLibrary:ResizeXRCamera ``

Изменить размер экрана камеры записи смешанной реальности.

`` /Script/AugmentedReality.ARBlueprintLibrary:ResizeXRCamera ``

## `` ARBlueprintLibrary:SaveARPinToLocalStore ``

Сохранить ARPin в локальное хранилище
@param InName                        Название, под которым сохраняется контакт.
@param InPin                         ARPin, который будет сохранён в локальное хранилище.

@return                                      True при успешном сохранении.

`` /Script/AugmentedReality.ARBlueprintLibrary:SaveARPinToLocalStore ``

## `` ARBlueprintLibrary:SetARWorldOriginLocationAndRotation ``

Для точки P в локальном пространстве AR, за место расположения и поворот которой в пространстве мира отвечает "OriginLocation" и "OriginRotation",
откорректируйте преобразование при совмещении так, чтобы та же точка P трансформировалась в исходную точку в пространстве мира.
@bIsTransformInWorldSpace: указывать или нет "OriginLocation" и "OriginRotation" в пространстве мира UE4 или локальном пространстве системы дополненной реальности.
@bMaintainUpDirection: если задано, будет изменяться только поворот при преобразовании с совмещением, наклон и крен будут обнулены.

`` /Script/AugmentedReality.ARBlueprintLibrary:SetARWorldOriginLocationAndRotation ``

## `` ARBlueprintLibrary:SetARWorldScale ``

Вспомогательная функция, изменяющая масштаб преобразования выравнивания так, чтобы виртуальный контент пространства мира выглядел \'масштабированным\'.
В итоге эффект масштабирования достигается за счёт изменения переноса камеры:
чем дальше камера отодвигается от начала координат, тем меньше кажутся объекты, и наоборот.

`` /Script/AugmentedReality.ARBlueprintLibrary:SetARWorldScale ``

## `` ARBlueprintLibrary:SetAlignmentTransform ``

Задать преобразование, которое будет применяться к пространству отслеживания. При этом любая камера
в распоряжении системы дополненной реальности перемещается так,
что она оказывается направленной в другую точку пространства мира Unreal. Это часто используется для поддержки сценариев дополненной реальности, основанных на статичных
геометрии и (или) освещении.

Примечание: любые закреплённые подвижные компоненты будут оставаться на месте, а всё,
что не закреплено или не является подвижным (статичные или неподвижные объекты), будет перемещаться.

\see PinComponent
\see PinComponentToTraceResult

`` /Script/AugmentedReality.ARBlueprintLibrary:SetAlignmentTransform ``

## `` ARBlueprintLibrary:SetEnabledXRCamera ``

Включить или отключить камеру Mixed Reality Capture.

`` /Script/AugmentedReality.ARBlueprintLibrary:SetEnabledXRCamera ``

## `` ARBlueprintLibrary:StartARSession ``

Начать новый сеанс дополненной реальности. Затем следует использовать функцию \c GetARSessionStatus() для определения статуса сеанса.

@param SessionConfig    Описывает используемый метод отслеживания, тип геометрического объекта для обнаружения в мире и т. д.

`` /Script/AugmentedReality.ARBlueprintLibrary:StartARSession ``

## `` ARBlueprintLibrary:StopARSession ``

Остановить выполнение сеанса дополненной реальности и вычистить состояние.

`` /Script/AugmentedReality.ARBlueprintLibrary:StopARSession ``

## `` ARBlueprintLibrary:ToggleARCapture ``

Запускает или останавливает службу, потребляющую много энергии на устройстве.

`` /Script/AugmentedReality.ARBlueprintLibrary:ToggleARCapture ``

## `` ARBlueprintLibrary:UnpinComponent ``

Удаление прикрепления данного \c ComponentToUnpin к реальному миру.

`` /Script/AugmentedReality.ARBlueprintLibrary:UnpinComponent ``

## `` ARCandidateImage:GetCandidateTexture ``

@see CandidateTexture

`` /Script/AugmentedReality.ARCandidateImage:GetCandidateTexture ``

## `` ARCandidateImage:GetFriendlyName ``

@see FriendlyName

`` /Script/AugmentedReality.ARCandidateImage:GetFriendlyName ``

## `` ARCandidateImage:GetOrientation ``

@see Ориентация

`` /Script/AugmentedReality.ARCandidateImage:GetOrientation ``

## `` ARCandidateImage:GetPhysicalHeight ``

@see Высота

`` /Script/AugmentedReality.ARCandidateImage:GetPhysicalHeight ``

## `` ARCandidateImage:GetPhysicalWidth ``

@see Width

`` /Script/AugmentedReality.ARCandidateImage:GetPhysicalWidth ``

## `` ARCandidateObject:GetBoundingBox ``

@see BoundingBox

`` /Script/AugmentedReality.ARCandidateObject:GetBoundingBox ``

## `` ARCandidateObject:GetCandidateObjectData ``

@see CandidateObjectData

`` /Script/AugmentedReality.ARCandidateObject:GetCandidateObjectData ``

## `` ARCandidateObject:GetFriendlyName ``

@see FriendlyName

`` /Script/AugmentedReality.ARCandidateObject:GetFriendlyName ``

## `` ARComponent:ReceiveRemove ``

Событие, когда удаляется исходное представление, вызывается на сервер и клиенты.

`` /Script/AugmentedReality.ARComponent:ReceiveRemove ``

## `` ARDependencyHandler:CheckARServiceAvailability ``

Скрытая проверка службы дополненной реальности на текущей платформе.

`` /Script/AugmentedReality.ARDependencyHandler:CheckARServiceAvailability ``

## `` ARDependencyHandler:GetARDependencyHandler ``

@return обработчик зависимостей для текущей платформы.
Может возвращать значение null, если текущей платформой не поддерживается дополненная реальность или система дополненной реальности не требует обработки зависимостей.

`` /Script/AugmentedReality.ARDependencyHandler:GetARDependencyHandler ``

## `` ARDependencyHandler:InstallARService ``

Скрытая установка службы дополненной реальности на текущую платформу.

`` /Script/AugmentedReality.ARDependencyHandler:InstallARService ``

## `` ARDependencyHandler:RequestARSessionPermission ``

Скрытое действие для запроса разрешения на запуск настройки указанного сеанса.

`` /Script/AugmentedReality.ARDependencyHandler:RequestARSessionPermission ``

## `` ARDependencyHandler:StartARSessionLatent ``

Скрытое действие для запуска сеанса дополненной реальности.
Обеспечивает внутреннее решение проблем с зависимостями и разрешениями. Возврат из функции происходит только после успешного запуска сеанса дополненной реальности.

`` /Script/AugmentedReality.ARDependencyHandler:StartARSessionLatent ``

## `` AREnvironmentCaptureProbe:GetEnvironmentCaptureTexture ``

@see EnvironmentCaptureTexture

`` /Script/AugmentedReality.AREnvironmentCaptureProbe:GetEnvironmentCaptureTexture ``

## `` AREnvironmentCaptureProbe:GetExtent ``

@see Протяжённость

`` /Script/AugmentedReality.AREnvironmentCaptureProbe:GetExtent ``

## `` AREnvironmentProbeComponent:ReceiveAdd ``

На сервере и клиентах вызывается событие первого добавления исходного представления.

`` /Script/AugmentedReality.AREnvironmentProbeComponent:ReceiveAdd ``

## `` AREnvironmentProbeComponent:ReceiveUpdate ``

На сервере и клиентах вызывается событие обновления исходного представления.

`` /Script/AugmentedReality.AREnvironmentProbeComponent:ReceiveUpdate ``

## `` ARFaceComponent:ReceiveAdd ``

На сервере и клиентах вызывается событие первого добавления исходного представления.

`` /Script/AugmentedReality.ARFaceComponent:ReceiveAdd ``

## `` ARFaceComponent:ReceiveUpdate ``

На сервере и клиентах вызывается событие обновления исходного представления.

`` /Script/AugmentedReality.ARFaceComponent:ReceiveUpdate ``

## `` ARGeoAnchorComponent:ReceiveAdd ``

На сервере и клиентах вызывается событие первого добавления исходного представления.

`` /Script/AugmentedReality.ARGeoAnchorComponent:ReceiveAdd ``

## `` ARGeoAnchorComponent:ReceiveUpdate ``

На сервере и клиентах вызывается событие обновления исходного представления.

`` /Script/AugmentedReality.ARGeoAnchorComponent:ReceiveUpdate ``

## `` ARGeoTrackingSupport:AddGeoAnchorAtLocation ``

@return добавить якорь геометрии в указанном месте.

`` /Script/AugmentedReality.ARGeoTrackingSupport:AddGeoAnchorAtLocation ``

## `` ARGeoTrackingSupport:AddGeoAnchorAtLocationWithAltitude ``

@return Добавить якорь геометрического объекта в указанном месте с заданной высотой (в метрах).

`` /Script/AugmentedReality.ARGeoTrackingSupport:AddGeoAnchorAtLocationWithAltitude ``

## `` ARGeoTrackingSupport:GetGeoTrackingAccuracy ``

@return состояние точности отслеживания геолокации текущего сеанса.

`` /Script/AugmentedReality.ARGeoTrackingSupport:GetGeoTrackingAccuracy ``

## `` ARGeoTrackingSupport:GetGeoTrackingState ``

@return состояние отслеживания геолокации текущего сеанса.

`` /Script/AugmentedReality.ARGeoTrackingSupport:GetGeoTrackingState ``

## `` ARGeoTrackingSupport:GetGeoTrackingStateReason ``

@return причину состояния отслеживания геолокации текущего сеанса.

`` /Script/AugmentedReality.ARGeoTrackingSupport:GetGeoTrackingStateReason ``

## `` ARGeoTrackingSupport:GetGeoTrackingSupport ``

@return объект интерфейса для поддержки геолокации, возвращает null на платформах, не поддерживающих эту функцию.

`` /Script/AugmentedReality.ARGeoTrackingSupport:GetGeoTrackingSupport ``

## `` ARGetCandidateObjectAsyncTaskBlueprintProxy:ARGetCandidateObject ``

Сохраняет облако точек с размещением его центра в указанном месте. При этом все функции, находящиеся в указанной области, захватываются как обнаруживаемый объект.

@param Location Место расположения центра области, в которой захватываются функции
@param Extent Размер области, в которой захватываются точки, соответствующие функциям

`` /Script/AugmentedReality.ARGetCandidateObjectAsyncTaskBlueprintProxy:ARGetCandidateObject ``

## `` ARImageComponent:ReceiveAdd ``

На сервере и клиентах вызывается событие первого добавления исходного представления.

`` /Script/AugmentedReality.ARImageComponent:ReceiveAdd ``

## `` ARImageComponent:ReceiveUpdate ``

На сервере и клиентах вызывается событие обновления исходного представления.

`` /Script/AugmentedReality.ARImageComponent:ReceiveUpdate ``

## `` ARMeshComponent:ReceiveAdd ``

На сервере и клиентах вызывается событие первого добавления исходного представления.

`` /Script/AugmentedReality.ARMeshComponent:ReceiveAdd ``

## `` ARMeshComponent:ReceiveUpdate ``

На сервере и клиентах вызывается событие обновления исходного представления.

`` /Script/AugmentedReality.ARMeshComponent:ReceiveUpdate ``

## `` ARMeshGeometry:GetObjectClassificationAtLocation ``

Попробуйте определить классификацию объекта в месте расположения в мировом пространстве
@InWorldLocation: место в мире, где необходима классификация
@OutClassification: результат классификации
@OutClassificationLocation: место в мире, где производится вычисление для классификации
@MaxLocationDiff: макс. расстояние между указанным местом в мире и местом расположения классификации
@return: выполнен или нет расчёт допустимого результата классификации

`` /Script/AugmentedReality.ARMeshGeometry:GetObjectClassificationAtLocation ``

## `` ARObjectComponent:ReceiveAdd ``

На сервере и клиентах вызывается событие первого добавления исходного представления.

`` /Script/AugmentedReality.ARObjectComponent:ReceiveAdd ``

## `` ARObjectComponent:ReceiveUpdate ``

На сервере и клиентах вызывается событие обновления исходного представления.

`` /Script/AugmentedReality.ARObjectComponent:ReceiveUpdate ``

## `` ARPin:GetLocalToTrackingTransform ``

Проецирует из локального пространства контакта в пространство отслеживания.
Проецирование начала координат из локального пространства контакта в пространство отслеживания
позволяет узнать положение контакта в пространстве отслеживания.

`` /Script/AugmentedReality.ARPin:GetLocalToTrackingTransform ``

## `` ARPin:GetLocalToWorldTransform ``

Вспомогательная функция. Аналогична LocalToTrackingTransform, но
добавляет преобразование TrackingToWorld.

`` /Script/AugmentedReality.ARPin:GetLocalToWorldTransform ``

## `` ARPin:GetPinnedComponent ``

@return PinnedComponent, которого этот UARPin прикрепляет к TrackedGeometry

`` /Script/AugmentedReality.ARPin:GetPinnedComponent ``

## `` ARPin:GetTrackedGeometry ``

TrackedGeometry (при наличии), в котором привязан этот контакт.

`` /Script/AugmentedReality.ARPin:GetTrackedGeometry ``

## `` ARPin:GetTrackingState ``

Вернуть текущее состояние отслеживания этого контакта.

`` /Script/AugmentedReality.ARPin:GetTrackingState ``

## `` ARPlaneComponent:ReceiveAdd ``

На сервере и клиентах вызывается событие первого добавления исходного представления.

`` /Script/AugmentedReality.ARPlaneComponent:ReceiveAdd ``

## `` ARPlaneComponent:ReceiveUpdate ``

На сервере и клиентах вызывается событие обновления исходного представления.

`` /Script/AugmentedReality.ARPlaneComponent:ReceiveUpdate ``

## `` ARPointComponent:ReceiveAdd ``

На сервере и клиентах вызывается событие первого добавления исходного представления.

`` /Script/AugmentedReality.ARPointComponent:ReceiveAdd ``

## `` ARPointComponent:ReceiveUpdate ``

На сервере и клиентах вызывается событие обновления исходного представления.

`` /Script/AugmentedReality.ARPointComponent:ReceiveUpdate ``

## `` ARPoseComponent:ReceiveAdd ``

На сервере и клиентах вызывается событие первого добавления исходного представления.

`` /Script/AugmentedReality.ARPoseComponent:ReceiveAdd ``

## `` ARPoseComponent:ReceiveUpdate ``

На сервере и клиентах вызывается событие обновления исходного представления.

`` /Script/AugmentedReality.ARPoseComponent:ReceiveUpdate ``

## `` ARQRCodeComponent:ReceiveAdd ``

На сервере и клиентах вызывается событие первого добавления исходного представления.

`` /Script/AugmentedReality.ARQRCodeComponent:ReceiveAdd ``

## `` ARQRCodeComponent:ReceiveUpdate ``

На сервере и клиентах вызывается событие обновления исходного представления.

`` /Script/AugmentedReality.ARQRCodeComponent:ReceiveUpdate ``

## `` ARSaveWorldAsyncTaskBlueprintProxy:ARSaveWorld ``

Сохраняет мир дополненной реальности в байтовый массив для сетевой репликации или сохранения на диск

@param bCompressData Сжимать данные

`` /Script/AugmentedReality.ARSaveWorldAsyncTaskBlueprintProxy:ARSaveWorld ``

## `` ARSessionConfig:AddCandidateImage ``

Добавить новое изображение CandidateImage в ARSessionConfig.

`` /Script/AugmentedReality.ARSessionConfig:AddCandidateImage ``

## `` ARSessionConfig:AddCandidateObject ``

@see CandidateObjects

`` /Script/AugmentedReality.ARSessionConfig:AddCandidateObject ``

## `` ARSessionConfig:ClearCandidateImages ``

Удалить изображения кандидата из ARSessionConfig

`` /Script/AugmentedReality.ARSessionConfig:ClearCandidateImages ``

## `` ARSessionConfig:GetCandidateImageList ``

@see CandidateImages

`` /Script/AugmentedReality.ARSessionConfig:GetCandidateImageList ``

## `` ARSessionConfig:GetCandidateObjectList ``

@see CandidateObjects

`` /Script/AugmentedReality.ARSessionConfig:GetCandidateObjectList ``

## `` ARSessionConfig:GetDesiredVideoFormat ``

@see см. DesiredVideoFormat

`` /Script/AugmentedReality.ARSessionConfig:GetDesiredVideoFormat ``

## `` ARSessionConfig:GetEnabledSessionTrackingFeature ``

@see EnabledSessionTrackingFeatures

`` /Script/AugmentedReality.ARSessionConfig:GetEnabledSessionTrackingFeature ``

## `` ARSessionConfig:GetEnvironmentCaptureProbeType ``

@see См. EnvironmentCaptureProbeType

`` /Script/AugmentedReality.ARSessionConfig:GetEnvironmentCaptureProbeType ``

## `` ARSessionConfig:GetFaceTrackingDirection ``

@see FaceTrackingDirection

`` /Script/AugmentedReality.ARSessionConfig:GetFaceTrackingDirection ``

## `` ARSessionConfig:GetFaceTrackingUpdate ``

@see FaceTrackingUpdate

`` /Script/AugmentedReality.ARSessionConfig:GetFaceTrackingUpdate ``

## `` ARSessionConfig:GetFrameSyncMode ``

@see FrameSyncMode

`` /Script/AugmentedReality.ARSessionConfig:GetFrameSyncMode ``

## `` ARSessionConfig:GetLightEstimationMode ``

@see LightEstimationMode

`` /Script/AugmentedReality.ARSessionConfig:GetLightEstimationMode ``

## `` ARSessionConfig:GetMaxNumSimultaneousImagesTracked ``

@see MaxNumSimultaneousImagesTracked

`` /Script/AugmentedReality.ARSessionConfig:GetMaxNumSimultaneousImagesTracked ``

## `` ARSessionConfig:GetPlaneDetectionMode ``

@see PlaneDetectionMode

`` /Script/AugmentedReality.ARSessionConfig:GetPlaneDetectionMode ``

## `` ARSessionConfig:GetSceneReconstructionMethod ``

@see SceneReconstructionMethod

`` /Script/AugmentedReality.ARSessionConfig:GetSceneReconstructionMethod ``

## `` ARSessionConfig:GetSessionType ``

@see SessionType

`` /Script/AugmentedReality.ARSessionConfig:GetSessionType ``

## `` ARSessionConfig:GetWorldAlignment ``

@see EARWorldAlignment

`` /Script/AugmentedReality.ARSessionConfig:GetWorldAlignment ``

## `` ARSessionConfig:GetWorldMapData ``

@see WorldMapData

`` /Script/AugmentedReality.ARSessionConfig:GetWorldMapData ``

## `` ARSessionConfig:RemoveCandidateImage ``

Удалить изображение кандидата из ARSessionConfig, по указателю; обратите внимание, что совпадать должен объект изображения, а не содержимое изображения.

`` /Script/AugmentedReality.ARSessionConfig:RemoveCandidateImage ``

## `` ARSessionConfig:RemoveCandidateImageAtIndex ``

Удалить изображение кандидата из ARSessionConfig, по индексу.

`` /Script/AugmentedReality.ARSessionConfig:RemoveCandidateImageAtIndex ``

## `` ARSessionConfig:SetCandidateObjectList ``

@see CandidateObjects

`` /Script/AugmentedReality.ARSessionConfig:SetCandidateObjectList ``

## `` ARSessionConfig:SetDesiredVideoFormat ``

@see см. DesiredVideoFormat

`` /Script/AugmentedReality.ARSessionConfig:SetDesiredVideoFormat ``

## `` ARSessionConfig:SetEnableAutoFocus ``

@see bEnableAutoFocus

`` /Script/AugmentedReality.ARSessionConfig:SetEnableAutoFocus ``

## `` ARSessionConfig:SetFaceTrackingDirection ``

@see FaceTrackingDirection

`` /Script/AugmentedReality.ARSessionConfig:SetFaceTrackingDirection ``

## `` ARSessionConfig:SetFaceTrackingUpdate ``

@see FaceTrackingUpdate

`` /Script/AugmentedReality.ARSessionConfig:SetFaceTrackingUpdate ``

## `` ARSessionConfig:SetResetCameraTracking ``

@see bResetCameraTracking

`` /Script/AugmentedReality.ARSessionConfig:SetResetCameraTracking ``

## `` ARSessionConfig:SetResetTrackedObjects ``

@see bResetTrackedObjects

`` /Script/AugmentedReality.ARSessionConfig:SetResetTrackedObjects ``

## `` ARSessionConfig:SetSceneReconstructionMethod ``

@see SceneReconstructionMethod

`` /Script/AugmentedReality.ARSessionConfig:SetSceneReconstructionMethod ``

## `` ARSessionConfig:SetSessionTrackingFeatureToEnable ``

@see EnabledSessionTrackingFeatures

`` /Script/AugmentedReality.ARSessionConfig:SetSessionTrackingFeatureToEnable ``

## `` ARSessionConfig:SetWorldMapData ``

@see WorldMapData

`` /Script/AugmentedReality.ARSessionConfig:SetWorldMapData ``

## `` ARSessionConfig:ShouldEnableAutoFocus ``

@see bEnableAutoFocus

`` /Script/AugmentedReality.ARSessionConfig:ShouldEnableAutoFocus ``

## `` ARSessionConfig:ShouldEnableCameraTracking ``

@see bEnableAutomaticCameraTracking

`` /Script/AugmentedReality.ARSessionConfig:ShouldEnableCameraTracking ``

## `` ARSessionConfig:ShouldRenderCameraOverlay ``

@see См. bEnableAutomaticCameraOverlay

`` /Script/AugmentedReality.ARSessionConfig:ShouldRenderCameraOverlay ``

## `` ARSessionConfig:ShouldResetCameraTracking ``

@see bResetCameraTracking

`` /Script/AugmentedReality.ARSessionConfig:ShouldResetCameraTracking ``

## `` ARSessionConfig:ShouldResetTrackedObjects ``

@see bResetTrackedObjects

`` /Script/AugmentedReality.ARSessionConfig:ShouldResetTrackedObjects ``

## `` ARSharedWorldGameMode:GetARSharedWorldGameState ``

@return состояние игры для данного режима игры

`` /Script/AugmentedReality.ARSharedWorldGameMode:GetARSharedWorldGameState ``

## `` ARSharedWorldGameMode:SetARSharedWorldData ``

Задаёт данные изображения для совместно используемой сессии игры

@param ARWorldData шар для использования в качестве данных мира дополненной реальности

`` /Script/AugmentedReality.ARSharedWorldGameMode:SetARSharedWorldData ``

## `` ARSharedWorldGameMode:SetARWorldSharingIsReady ``

Сообщает режиму игры о готовности данных AR и необходимости их реплицирования во все подключённые клиенты

`` /Script/AugmentedReality.ARSharedWorldGameMode:SetARWorldSharingIsReady ``

## `` ARSharedWorldGameMode:SetPreviewImageData ``

Задаёт данные изображения для общего сеанса игры в мире

@param ImageData шар для использования в качестве данных изображения

`` /Script/AugmentedReality.ARSharedWorldGameMode:SetPreviewImageData ``

## `` ARSharedWorldPlayerController:ClientInitSharedWorld ``

Служит для настройки исходных значений и размера массивов (в клиенте)

@param PreviewImageSize общий размер (в байтах) отправляемых данных изображения
@param ARWorldDataSize общий размер (в байтах) отправляемых данных мира дополненной реальности

`` /Script/AugmentedReality.ARSharedWorldPlayerController:ClientInitSharedWorld ``

## `` ARSharedWorldPlayerController:ClientUpdateARWorldData ``

Копирует буфер в данные мира дополненной реальности (клиент)

@param Смещение в буфере, с которого начинается копирование
@param Буфер блока данных для копирования
@param BufferSize Размер данных для копирования

`` /Script/AugmentedReality.ARSharedWorldPlayerController:ClientUpdateARWorldData ``

## `` ARSharedWorldPlayerController:ClientUpdatePreviewImageData ``

Копирует буфер в данные образа (клиент)

@param Смещение в буфере, с которого начинается копирование
@param Буфер блока данных для копирования
@param BufferSize Размер данных для копирования

`` /Script/AugmentedReality.ARSharedWorldPlayerController:ClientUpdatePreviewImageData ``

## `` ARSharedWorldPlayerController:ServerMarkReadyForReceiving ``

Сообщает серверу о готовности к получению любых совместно используемых данных мира

`` /Script/AugmentedReality.ARSharedWorldPlayerController:ServerMarkReadyForReceiving ``

## `` ARSkyLight:SetEnvironmentCaptureProbe ``

Задаёт зонд записи реального окружения, которым управляется данный свет неба

`` /Script/AugmentedReality.ARSkyLight:SetEnvironmentCaptureProbe ``

## `` ARTraceResultLibrary:GetDistanceFromCamera ``

@return  расстояние от камеры до трассированного места в единицах Unreal.

`` /Script/AugmentedReality.ARTraceResultLibrary:GetDistanceFromCamera ``

## `` ARTraceResultLibrary:GetLocalToTrackingTransform ``

@return Преобразование результата трассировки в пространстве отслеживания (после его изменения с помощью \c AlignmentTransform).

\see SetAlignmentTransform()

`` /Script/AugmentedReality.ARTraceResultLibrary:GetLocalToTrackingTransform ``

## `` ARTraceResultLibrary:GetLocalToWorldTransform ``

@return Осуществить преобразование результата отслеживания в пространстве мира Unreal.

`` /Script/AugmentedReality.ARTraceResultLibrary:GetLocalToWorldTransform ``

## `` ARTraceResultLibrary:GetLocalTransform ``

@return Получить результат преобразования трассировки в локальном пространстве системы дополненной реальности.

`` /Script/AugmentedReality.ARTraceResultLibrary:GetLocalTransform ``

## `` ARTraceResultLibrary:GetTraceChannel ``

@return  Получить тип отслеживаемого объекта (если таковой имеется), который повлиял на этот результат трассировки.

`` /Script/AugmentedReality.ARTraceResultLibrary:GetTraceChannel ``

## `` ARTraceResultLibrary:GetTrackedGeometry ``

@return Получить объект реального мира (наблюдаемый системой дополненной реальности), который был пересечён при линейной трассировке.

`` /Script/AugmentedReality.ARTraceResultLibrary:GetTrackedGeometry ``

## `` ARTrackedImage:GetDetectedImage ``

@see DetectedImage

`` /Script/AugmentedReality.ARTrackedImage:GetDetectedImage ``

## `` ARTrackedImage:GetEstimateSize ``

Получить примерный размер обнаруженного изображения, где X — примерная ширина, а Y — примерная высота.

Обратите внимание: ARCore может вернуть допустимый примерный размер обнаруженного изображения, когда UARTrackedImage
находится в состоянии отслеживания. Такой размер должен отражать фактический размер целевого изображения, который может отличаться от входного физического
размера изображения-кандидата.

ARKit вернёт физический размер изображения ARCandidate.

`` /Script/AugmentedReality.ARTrackedImage:GetEstimateSize ``

## `` ARTrackedObject:GetDetectedObject ``

@see DetectedObject

`` /Script/AugmentedReality.ARTrackedObject:GetDetectedObject ``

## `` CheckGeoTrackingAvailabilityAsyncTaskBlueprintProxy:CheckGeoTrackingAvailability ``

Проверить доступность геолокации в текущем расположении пользователя.

`` /Script/AugmentedReality.CheckGeoTrackingAvailabilityAsyncTaskBlueprintProxy:CheckGeoTrackingAvailability ``

## `` CheckGeoTrackingAvailabilityAsyncTaskBlueprintProxy:CheckGeoTrackingAvailabilityAtLocation ``

Проверить доступность геолокации в определённом местоположении.

`` /Script/AugmentedReality.CheckGeoTrackingAvailabilityAsyncTaskBlueprintProxy:CheckGeoTrackingAvailabilityAtLocation ``

## `` GetGeoLocationAsyncTaskBlueprintProxy:GetGeoLocationAtWorldPosition ``

Конвертировать координаты из пространства мира UE4 в геолокацию.

`` /Script/AugmentedReality.GetGeoLocationAsyncTaskBlueprintProxy:GetGeoLocationAtWorldPosition ``

