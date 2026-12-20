# XRBase

[Все модули](README.md)

## `` HeadMountedDisplayFunctionLibrary:BreakKey ``

Разбивает ключ XR на составляющие: профиль взаимодействия, направление, источник движения, идентификатор и компонент.

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:BreakKey ``

## `` HeadMountedDisplayFunctionLibrary:CalibrateExternalTrackingToHMD ``

Вызывается для калибровки смещения преобразования между внешним источником отслеживания и внутренним
(например, от трекера захвата движений к трекеру VR-шлема).  Рекомендуется вызывать данный метод один раз в течение сеанса или когда меняется физическое положение
между внешним и внутренним трекерами (например, после столкновения или повторного крепления).  После калибровки
при вызове UpdateExternalTrackingPosition система будет стараться привести внутренний трекер в соответствие с откалиброванным смещением, предотвращая
таким образом отклонения между двумя системами

@param ExternalTrackingTransform              Преобразование в мировые координаты опорного маркера внешней системы отслеживания

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:CalibrateExternalTrackingToHMD ``

## `` HeadMountedDisplayFunctionLibrary:ClearXRTimedInputActionDelegate ``

/ Очистить делегат для получения события действия OpenXR с временем действия.

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:ClearXRTimedInputActionDelegate ``

## `` HeadMountedDisplayFunctionLibrary:ConnectRemoteXRDevice ``

Подключиться к дистанционному устройству

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:ConnectRemoteXRDevice ``

## `` HeadMountedDisplayFunctionLibrary:DisconnectRemoteXRDevice ``

Отключить удалённое устройство дополненной реальности

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:DisconnectRemoteXRDevice ``

## `` HeadMountedDisplayFunctionLibrary:EnableHMD ``

Включает/отключает использование VR-шлема и стерео-рендеринга.

@param bEnable (входной параметр) \'true\', чтобы включить VR-шлем/стерео; в противном случае \'false\'
@return (логическое значение)            True, если запрос выполнен успешно.

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:EnableHMD ``

## `` HeadMountedDisplayFunctionLibrary:EnumerateTrackedDevices ``

Запрос между XR-системами, который показывает список всех устройств XR, отслеживаемых в данный момент.

@param  SystemId             (Не обязательно) Задаёт явную систему для опроса устройств (используйте, если требуются устройства только из конкретной экосистемы XR, например: "OculusHMD" или "OpenXR")
@param  DeviceType   Указывает тип устройства, для которого выполняется запрос. По умолчанию установлено "Any" (что означает "Все").

@return Возвращает список идентификаторов устройств, соответствующих запросу. С их помощью вы можете осуществлять запросы устройства и работать с ним (например, через GetDevicePose, AddDeviceVisualizationComponent и т. д.)

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:EnumerateTrackedDevices ``

## `` HeadMountedDisplayFunctionLibrary:GetControllerTransformForTime2 ``

Получить данные о преобразовании и, при возможности, скорости в указанное время рядом с текущим кадром в пространстве мира Unreal.
Это предназначено для использования с данными о времени вводных действий на уровне подкадров из SetXRTimedInputActionDelegate или будущей поддержки временных меток в основной системе ввода.
Допустимый временной интервал зависит от платформы, но согласно OpenXR целью является получение преобразований для временных интервалов максимум из нескольких предыдущих кадров в прошлом или будущем.
Спецификация OpenXR предполагает, что 50 мс в прошлом должны возвращать точный результат.  Нет уверенности относительно будущего, но, скорее всего, основная система
также разработана с расчётом на предполагаемую величину около 50 мс.
На некоторых платформах всегда возвращаются только кэшированные положение и вращение, время при этом не учитывается.  В этом случае bTimeWasUsed примет значение "false".
AngularVelocity — это вращатель в градусах/с.
Следует учесть, что этот вращатель может иметь витки (повороты более чем на 360 градусов), и некоторые математические операции (такие как преобразование в кватернион) эти витки будут удалять.
В некоторых случаях это нормально, поскольку итоговое окончательное вращение будет таким же, но иногда это может привести к некорректным результатам.

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:GetControllerTransformForTime2 ``

## `` HeadMountedDisplayFunctionLibrary:GetCurrentInteractionProfile ``

Получить имя профиля взаимодействия openXR для указанного контроллера. Возвращает значение "true", если вызов openxr успешно выполнен.  Строка может быть пустой,
если с контроллером не связан профиль взаимодействия.

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:GetCurrentInteractionProfile ``

## `` HeadMountedDisplayFunctionLibrary:GetDevicePose ``

Запрос между XR-системами, который возвращает положение и ориентацию конкретного устройства в пространстве отслеживания.

@param  XRDeviceId                           Указывает запрашиваемое устройство.
@param  bIsTracked                           [выход] Указывает статус отслеживания указанного устройства (т. е. необходимость использовать остальные выходные данные)
@param  Orientation                          [выход] Представляет текущий угол вращения устройства — ПРИМЕЧАНИЕ: значение обновляется с задержкой и может не соответствовать реальному времени потока отрисовки
@param  bHasPositionalTracking       [выход] Указывает наличие у указанного устройства функции отслеживания положения (т. е. необходимость использовать выходные данные о положении).
@param  Position                                     [выход] Представляет текущее положение устройства — ПРИМЕЧАНИЕ: значение обновляется с задержкой и может не соответствовать реальному времени потока отрисовки

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:GetDevicePose ``

## `` HeadMountedDisplayFunctionLibrary:GetDeviceWorldPose ``

Запрос между XR-системами, который возвращает положение и ориентацию конкретного устройства в пространстве мира.

@param  XRDeviceId                           Указывает запрашиваемое устройство.
@param  bIsTracked                           [выход] Указывает, отслеживается ли указанное устройство (т. е. следует ли использовать остальные выходные данные)
@param  Orientation                          [выход] Представляет текущий угол вращения устройства — ПРИМЕЧАНИЕ: значение обновляется с задержкой и может не соответствовать реальному времени потока отрисовки
@param  bHasPositionalTracking       [выход] Указывает, имеет ли указанное устройство функцию отслеживания положения (т. е. следует ли использовать выходные данные о положении).
@param  Position                                     [выход] Представляет текущее положение устройства — ПРИМЕЧАНИЕ: значение обновляется с задержкой и может не соответствовать реальному времени потока отрисовки

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:GetDeviceWorldPose ``

## `` HeadMountedDisplayFunctionLibrary:GetHMDData ``

Запрос между XR-системами, который возвращает важную информацию о дисплее VR-шлема (положение, ориентация, название устройства)

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:GetHMDData ``

## `` HeadMountedDisplayFunctionLibrary:GetHMDDeviceName ``

Возвращает название устройства, чтобы сценарии могли соответствующим образом скорректировать своё поведение

@return      FName для конкретного типа активного в данный момент VR-шлема.  "Нет" — устройство отсутствует, "Неизвестно" — отсутствует описание устройства.

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:GetHMDDeviceName ``

## `` HeadMountedDisplayFunctionLibrary:GetHMDWornState ``

Возвращает состояние устройства "Надето".

@return       Unknown, Worn, NotWorn.  Если платформа не может обнаружить это состояние, всегда будет возвращаться "Неизвестно".

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:GetHMDWornState ``

## `` HeadMountedDisplayFunctionLibrary:GetHandTrackingState ``

Кросс-системный запрос XR-системы, который возвращает важную информацию о контроллере движения (положение, ориентация, положение руки и пальца)

@param  WorldContext                         Любой объект в мире (пешка игрока подойдёт).  Используется при игре в редакторе, чтобы убедиться, что мы получаем эти данные из компонента motioncontroller, который в данный момент активен, а не из компонента, который находится в мире вида редактора и никогда не отслеживается.
@param  XRSpaceType                          Может переключаться между координатами мира Unreal и отслеживать пространственные координаты.  Пространство отслеживания может быть полезно для миров, масштаб которых отличается от 1:1.
@param  Hand                                         Указывает, данные для какой кисти мы хотим получить.
@param  HandTrackingData                     [out] Структура, заполненная информацией о состоянии отслеживания руки.

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:GetHandTrackingState ``

## `` HeadMountedDisplayFunctionLibrary:GetMotionControllerState ``

Кросс-системный запрос XR-системы, возвращающий важную информацию о контроллере движения (положение, ориентация)

@param  WorldContext                         Любой объект в мире (пешка игрока подойдёт).  Используется при игре в редакторе, чтобы убедиться, что мы получаем эти данные из компонента motioncontroller, который в данный момент активен, а не из компонента, который находится в мире вида редактора и никогда не отслеживается.
@param  XRSpaceType                          Может переключаться между координатами мира Unreal и отслеживать пространственные координаты.  Пространство отслеживания может быть полезно для миров, масштаб которых отличается от 1:1.
@param  Hand                                         Указывает, данные для какой кисти мы хотим получить.
@param  MotionControllerData         [out] Структура, заполненная информацией о состоянии контроллера движения.

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:GetMotionControllerState ``

## `` HeadMountedDisplayFunctionLibrary:GetNumOfTrackingSensors ``

Если VR-шлем имеет несколько датчиков отслеживания положения, возвращается общее количество подключённых в данный момент датчиков.

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:GetNumOfTrackingSensors ``

## `` HeadMountedDisplayFunctionLibrary:GetOrientationAndPosition ``

Получает текущие ориентацию и положение VR-шлема.  Если отслеживание положения не доступно, DevicePosition будет иметь нулевой вектор.

@param DeviceRotation        (выход) Текущее значение поворота устройства
@param DevicePosition        (вывод) Текущее положение устройства в его собственном пространстве отслеживания

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:GetOrientationAndPosition ``

## `` HeadMountedDisplayFunctionLibrary:GetPixelDensity ``

Возвращает текущую плотность пикселей в XR. Устанавливает размер конечной
динамической текстуры как коэффициент от рекомендуемого размера текстуры.

Непосредственно перед отображением динамической текстуры в VR-шлеме, она искажается композитором устройства
в среде выполнения, чтобы компенсировать искажения, которое пользователь обычно видит
при взгляде через объективы устройства. Рекомендуемый размер текстуры — это такой
размер, который исключает недостаточное семплирование в наиболее искажённых зонах просмотра
после выполнения этого шага.

Эта функция устарела и возвращает значение вторичного масштаба разрешения VR-шлема, разделённое на 100.

@return (float)      Возвращает плотность пикселей, используемую в режиме XR.

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:GetPixelDensity ``

## `` HeadMountedDisplayFunctionLibrary:GetPlayAreaBounds ``

Получает границы зоны, в которой пользователь может свободно перемещаться вокруг указанного исходного положения, оставаясь в пределах работы системы отслеживания

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:GetPlayAreaBounds ``

## `` HeadMountedDisplayFunctionLibrary:GetPlayAreaRect ``

Получить преобразование и размеры прямоугольника пригодной для игры зоны.  Возвращает false, если в данный момент ничего не указано/доступно.

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:GetPlayAreaRect ``

## `` HeadMountedDisplayFunctionLibrary:GetTrackingOrigin ``

Возвращает тип начала координат текущего отслеживания (уровень глаз или уровень пола).

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:GetTrackingOrigin ``

## `` HeadMountedDisplayFunctionLibrary:GetTrackingOriginTransform ``

По возможности получить преобразование начала координат для указанного отслеживания.

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:GetTrackingOriginTransform ``

## `` HeadMountedDisplayFunctionLibrary:GetTrackingSensorParameters ``

Если VR-шлем оснащён датчиком положения, будет возвращено его местоположение в мире игры, а также параметры границ зоны отслеживания.
Это позволяет отражать внутри игры допустимый диапазон отслеживания положения.  Все значения будут равны нулю, если датчик недоступен, либо VR-шлем не поддерживает его.

@param Index                         (вход) Индекс датчика отслеживания для запроса
@param Origin                        (выход) Исходное положение датчика в пространстве мира.
@param Rotation                      (выход) Величина поворота датчика в пространстве мира
@param LeftFOV                       (выход) Поле зрения слева от центра (в градусах) в допустимой зоне отслеживания датчика
@param RightFOV                      (выход) Поле зрения справа от центра (в градусах) в допустимой зоне отслеживания датчика
@param TopFOV                        (выход) Поле зрения вверх от центра (в градусах) в допустимой зоне отслеживания датчика
@param BottomFOV                     (выход) Поле зрения вниз от центра (в градусах) в допустимой зоне отслеживания датчика
@param Distance                      (выход) Номинальное расстояние до датчика в пространстве мира
@param NearPlane                     (выход) Расстояние отслеживаемой области до ближнего плана в пространстве мира
@param FarPlane                      (выход) Расстояние отслеживаемой области до дальнего плана в пространстве мира
@param IsActive                      (выход) true, если запрос для указанного датчика выполнен успешно.

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:GetTrackingSensorParameters ``

## `` HeadMountedDisplayFunctionLibrary:GetTrackingToWorldTransform ``

Возвращает преобразование для конвертации точек из пространства отслеживания в пространство мира.
НЕ включает установленный масштаб WorldToMeters, так как он добавляется поддерживающей XR-системой к их позам в пространстве отслеживания.

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:GetTrackingToWorldTransform ``

## `` HeadMountedDisplayFunctionLibrary:GetVRFocusState ``

Возвращает текущее состояние фокусировки VR-системы.

@param bUseFocus             (выход) если установлено true, это приложение использует фокусировку VR-системы.
@param bHasFocus             (выход) если установлено true, это приложение в данный момент использует фокусировку VR-системы.

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:GetVRFocusState ``

## `` HeadMountedDisplayFunctionLibrary:GetVersionString ``

Возвращает название строки конкретной версии системы отслеживания.

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:GetVersionString ``

## `` HeadMountedDisplayFunctionLibrary:GetWorldToMetersScale ``

Возвращает шкалу перевода единиц мира в метры, которая соответствует масштабу мира с точки зрения игрока

@return       Сколько единиц Unreal соответствует одному метру в реальном мире

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:GetWorldToMetersScale ``

## `` HeadMountedDisplayFunctionLibrary:GetXRSecondaryScreenPercentage ``

Возвращает текущий вторичный масштаб разрешения XR. Устанавливает размер конечной
динамической текстуры в процентах от рекомендуемого размера текстуры.

Непосредственно перед отображением динамической текстуры в VR-шлеме, она искажается композитором устройства
в среде выполнения, чтобы компенсировать искажения, которое пользователь обычно видит
при взгляде через объективы устройства. Рекомендуемый размер текстуры — это такой
размер, который исключает недостаточное семплирование в наиболее искажённых зонах просмотра
после выполнения этого шага.

@return (float)      Возвращает масштаб разрешения, используемый в режиме XR.

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:GetXRSecondaryScreenPercentage ``

## `` HeadMountedDisplayFunctionLibrary:GetXRSystemFlags ``

Возвращает флаги устройства, с тем чтобы сценарии могли соответствующим образом скорректировать своё поведение.

@return      Возвращает IsAR, IsTablet, IsHeadMounted.  Возвращает значение false

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:GetXRSystemFlags ``

## `` HeadMountedDisplayFunctionLibrary:HasValidTrackingPosition ``

Выполняется или нет в данный момент отслеживание (если VR-шлем поддерживает отслеживание положения)

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:HasValidTrackingPosition ``

## `` HeadMountedDisplayFunctionLibrary:IsDeviceTracking ``

Запрос между XR-системами, который возвращает ответ, отслеживается ли указанное устройство.

@param  XRDeviceId   Указывает запрашиваемое устройство.

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:IsDeviceTracking ``

## `` HeadMountedDisplayFunctionLibrary:IsHeadMountedDisplayConnected ``

Возвращает значение, определяющее, подключено или нет оборудование VR-шлема и готово ли оно к работе.  Возможно, он уже фактически используется.

@return (логическое значение)  статус: подключено или нет оборудование VR-шлема и готово ли оно к работе.  Возможно, он уже фактически используется.

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:IsHeadMountedDisplayConnected ``

## `` HeadMountedDisplayFunctionLibrary:IsHeadMountedDisplayEnabled ``

Возвращает значение, указывающее, используется или нет в настоящее время VR-шлем.

@return (логическое значение)  статус VR-шлема

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:IsHeadMountedDisplayEnabled ``

## `` HeadMountedDisplayFunctionLibrary:IsSpectatorScreenModeControllable ``

Вернуть значение "true", если можно воспользоваться режимом управления экраном зрителя.

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:IsSpectatorScreenModeControllable ``

## `` HeadMountedDisplayFunctionLibrary:ResetOrientationAndPosition ``

Сбрасывает ориентацию, устанавливая поворот и наклон на 0, предполагая, что текущий поворот соответствует направлению вперёд
и текущее положение является "нулевой точкой" (для отслеживания положения).

@param Yaw                           (вх.) требуемый поворот, устанавливаемый после сброса ориентации.
@param Options                       (вх.) указывает, должны ли быть сброшены положение, ориентация или оба параметра.

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:ResetOrientationAndPosition ``

## `` HeadMountedDisplayFunctionLibrary:SetClippingPlanes ``

Устанавливает ближнюю и дальнюю плоскости пересечения (NCP и FCP) для отрисовки в стереорежиме. Идентично команде консоли «stereo ncp= fcp», но NCP и FCP, задаваемые этим
вызовом, не будут сохранены в .ini файле.

@param Near                          (вход) Ближняя плоскость пересечения, в сантиметрах
@param Far                           (вход) Дальняя плоскость пересечения, в сантиметрах

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:SetClippingPlanes ``

## `` HeadMountedDisplayFunctionLibrary:SetHMDColorScaleAndBias ``

Умножить созданный в композиторе кадр на цвет или добавить смещение.
LayerColor = LayerColor * ColorScale + ColorBias

@param ColorScale            (in) Цвет, на который умножается слой композитора
@param ColorBias                     (in) Цвет смещения, который применяется к слою композитора

@return  (логическое значение)           True в случае успеха и false при ошибке или отсутствии поддержки.

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:SetHMDColorScaleAndBias ``

## `` HeadMountedDisplayFunctionLibrary:SetSpectatorScreenMode ``

Задаёт режим экрана социальной сети.
@param Mode                           (в) Режим экрана социальной сети.

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:SetSpectatorScreenMode ``

## `` HeadMountedDisplayFunctionLibrary:SetSpectatorScreenModeTexturePlusEyeLayout ``

Настройте макет для режима ESpectatorScreenMode::TexturePlusEye.
@param        EyeRectMin: минимальное значение прямоугольной области экрана для отображения изображения глаза.  Нормализовано от 0 до 1.
@param        EyeRectMax: максимальное значение прямоугольной области экрана для отображения изображения глаза.  Нормализовано от 0 до 1.
@param        TextureRectMin: минимальное значение прямоугольной области экрана для отображения текстуры.  Нормализовано от 0 до 1.
@param        TextureRectMax: максимальное значение прямоугольной области экрана для отображения текстуры.  Нормализовано от 0 до 1.
@param        bDrawEyeFirst: если true, сначала отображается изображение глаза, если false — сначала текстура.
@param        bClearBlack: если true, динамическая текстура окрашивается в черный перед отображением любого из прямоугольников.

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:SetSpectatorScreenModeTexturePlusEyeLayout ``

## `` HeadMountedDisplayFunctionLibrary:SetSpectatorScreenTexture ``

Изменить текстуру, отображаемую на экране социальной сети
@param        InTexture: новая Texture2D

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:SetSpectatorScreenTexture ``

## `` HeadMountedDisplayFunctionLibrary:SetTrackingOrigin ``

Устанавливает тип начала координат текущего отслеживания (уровень глаз или уровень пола).

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:SetTrackingOrigin ``

## `` HeadMountedDisplayFunctionLibrary:SetWorldToMetersScale ``

Устанавливает шкалу перевода единиц мира в метры, которая меняет масштаб мира с точки зрения игрока

@param NewScale       Указывает, сколько единиц Unreal соответствует одному метру в реальном мире

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:SetWorldToMetersScale ``

## `` HeadMountedDisplayFunctionLibrary:SetXRTimedInputActionDelegate ``

Подключить делегат для получения события действия OpenXR с временем действия.
Для логического ввода параметр \'value\' делегата принимает значение 1,0 при нажатии и 0,0 при отпускании.  Для аналогового ввода диапазон значений зависит от действия и конкретной платформы.
Для возможного повышения точности преобразования по времени и данных о скорости используйте в сочетании с GetControllerTransformForTime2.
"Left Grip" — это пример допустимого значения ActionName.
Примечание. В будущем это, вероятно, будет заменено на встроенную поддержку времени событий в основной системе ввода.

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:SetXRTimedInputActionDelegate ``

## `` HeadMountedDisplayFunctionLibrary:UpdateExternalTrackingHMDPosition ``

Вызывается после калибровки для попытки синхронизации внутреннего трекера (например, отслеживания VR-шлема) с внешним трекером
(например, трекером захвата движений).  Это установит базовое смещение и поворот внутреннего трекера в соответствии с внешним для синхронизации двух систем.
Можно вызывать при каждом тике или когда требуется перенастройка.  Примечание: при расхождении систем это может вызвать
неровные движения или резкий скачок при редких вызовах после значительного отклонения

@param ExternalTrackingTransform              Преобразование в мировые координаты опорного маркера внешней системы отслеживания

`` /Script/XRBase.HeadMountedDisplayFunctionLibrary:UpdateExternalTrackingHMDPosition ``

## `` MotionTrackedDeviceFunctionLibrary:DisableMotionTrackingForComponent ``

Отключить отслеживание указанного контроллера, по индексу игрока и типу отслеживаемого устройства.

@param MotionControllerComponent              (вход) Компонент контроллера движения, связанное устройство которого является целевым.

`` /Script/XRBase.MotionTrackedDeviceFunctionLibrary:DisableMotionTrackingForComponent ``

## `` MotionTrackedDeviceFunctionLibrary:DisableMotionTrackingOfAllControllers ``

Отключить отслеживание для всех контроллеров.

`` /Script/XRBase.MotionTrackedDeviceFunctionLibrary:DisableMotionTrackingOfAllControllers ``

## `` MotionTrackedDeviceFunctionLibrary:DisableMotionTrackingOfControllersForPlayer ``

Отключить отслеживания для всех контроллеров, связанных с указанным плеером.

@param PlayerIndex                                    (in) Индекс плеера.

`` /Script/XRBase.MotionTrackedDeviceFunctionLibrary:DisableMotionTrackingOfControllersForPlayer ``

## `` MotionTrackedDeviceFunctionLibrary:DisableMotionTrackingOfDevice ``

Отключить отслеживание указанного контроллера, по индексу игрока и типу отслеживаемого устройства.

@param PlayerIndex                                    (ввод) Индекс проигрывателя.
@param Hand                                                  (ввод) Тип отслеживаемого устройства.

`` /Script/XRBase.MotionTrackedDeviceFunctionLibrary:DisableMotionTrackingOfDevice ``

## `` MotionTrackedDeviceFunctionLibrary:DisableMotionTrackingOfSource ``

Отключить отслеживание указанного контроллера, по индексу игрока и типу отслеживаемого устройства.

@param PlayerIndex                                    (ввод) Индекс проигрывателя.
@param Hand                                                  (ввод) Идентификатор отслеживаемого устройства.

`` /Script/XRBase.MotionTrackedDeviceFunctionLibrary:DisableMotionTrackingOfSource ``

## `` MotionTrackedDeviceFunctionLibrary:EnableMotionTrackingForComponent ``

Включить отслеживание указанного контроллера, по индексу игрока и типу отслеживаемого устройства.

@param MotionControllerComponent              (вход) Компонент контроллера движения, связанное устройство которого является целевым.

@return Возвращает (логическое значение) true, если указанное устройство теперь настроено на отслеживание.  Может не сработать из-за ограничений отслеживания или при некорректном вводе.

`` /Script/XRBase.MotionTrackedDeviceFunctionLibrary:EnableMotionTrackingForComponent ``

## `` MotionTrackedDeviceFunctionLibrary:EnableMotionTrackingOfDevice ``

Включить отслеживание указанного контроллера, по индексу игрока и типу отслеживаемого устройства.

@param PlayerIndex                                    (ввод) Индекс проигрывателя.
@param Hand                                                  (ввод) Тип устройства.

@return Возвращает (логическое значение) true, если указанное устройство теперь настроено на отслеживание.  Может не сработать из-за ограничений отслеживания или при некорректном вводе.

`` /Script/XRBase.MotionTrackedDeviceFunctionLibrary:EnableMotionTrackingOfDevice ``

## `` MotionTrackedDeviceFunctionLibrary:EnableMotionTrackingOfSource ``

Включить отслеживание указанного контроллера, по индексу игрока и типу отслеживаемого устройства.

@param PlayerIndex                                    (ввод) Индекс проигрывателя.
@param Hand                                                  (ввод) Идентификатор устройства.

@return Возвращает (логическое значение) true, если указанное устройство теперь настроено на отслеживание.  Может не сработать из-за ограничений отслеживания или при некорректном вводе.

`` /Script/XRBase.MotionTrackedDeviceFunctionLibrary:EnableMotionTrackingOfSource ``

## `` MotionTrackedDeviceFunctionLibrary:EnumerateMotionSources ``

Возвращает список всех доступных источников движения (названия FNames, связанные
с данными дискретного отслеживания, которые можно использовать для управления MotionControllerComponents).

`` /Script/XRBase.MotionTrackedDeviceFunctionLibrary:EnumerateMotionSources ``

## `` MotionTrackedDeviceFunctionLibrary:GetActiveTrackingSystemName ``

Возвращает системное имя, используемое для определения используемой в данный момент системы отслеживания.
При отсутствии активной системы расширенной реальности возвращается системное имя \'None\'.

`` /Script/XRBase.MotionTrackedDeviceFunctionLibrary:GetActiveTrackingSystemName ``

## `` MotionTrackedDeviceFunctionLibrary:GetMaximumMotionTrackedControllerCount ``

Получить максимальное число контроллеров, которое можно отслеживать.

@return Возвращает (int) число отслеживаемых контроллеров, либо -1, если число не ограничено (функция IsMotionTrackedDeviceCountManagementNecessary() должна возвращать false).

`` /Script/XRBase.MotionTrackedDeviceFunctionLibrary:GetMaximumMotionTrackedControllerCount ``

## `` MotionTrackedDeviceFunctionLibrary:GetMotionTrackingEnabledControllerCount ``

Получить количество контроллеров, для которых включено отслеживание.

@return количество отслеживаемых контроллеров (целое число) или –1, если этот запрос не поддерживается (IsMotionTrackedDeviceCountManagementNecessary() должен возвратить значение false).

`` /Script/XRBase.MotionTrackedDeviceFunctionLibrary:GetMotionTrackingEnabledControllerCount ``

## `` MotionTrackedDeviceFunctionLibrary:IsMotionSourceTracking ``

Запрашивает состояние отслеживания указанного источника и возвращает значение true, если отслеживание выполняется.

@return Статус отслеживания указанного контроллера.

`` /Script/XRBase.MotionTrackedDeviceFunctionLibrary:IsMotionSourceTracking ``

## `` MotionTrackedDeviceFunctionLibrary:IsMotionTrackedDeviceCountManagementNecessary ``

Возвращает значение true, если игре необходимо контролировать одновременно запрашиваемое количество устройств отслеживания движения.
На некоторых устройствах это не требуется, потому что они поддерживают одновременное отслеживание всех поддерживаемых устройств.

@return (Логическое значение) true, если игре может понадобиться контролировать состав активно отслеживаемых устройств.

`` /Script/XRBase.MotionTrackedDeviceFunctionLibrary:IsMotionTrackedDeviceCountManagementNecessary ``

## `` MotionTrackedDeviceFunctionLibrary:IsMotionTrackingEnabledForComponent ``

Возвращает значение true, если для указанного устройства включено отслеживание.

@param MotionControllerComponent              (вход) Компонент контроллера движения, связанное устройство которого является целевым.

@return (Логическое значение) true, если для указанного устройства настроено отслеживание.

`` /Script/XRBase.MotionTrackedDeviceFunctionLibrary:IsMotionTrackingEnabledForComponent ``

## `` MotionTrackedDeviceFunctionLibrary:IsMotionTrackingEnabledForDevice ``

Возвращает значение true, если для заданного устройства включено отслеживание.

@param PlayerIndex                                    (ввод) Индекс проигрывателя.
@param Hand                                                  (ввод) Тип отслеживаемого устройства.

@return Возвращает (логическое значение) true, если для указанного устройства настроено отслеживание.

`` /Script/XRBase.MotionTrackedDeviceFunctionLibrary:IsMotionTrackingEnabledForDevice ``

## `` MotionTrackedDeviceFunctionLibrary:IsMotionTrackingEnabledForSource ``

Возвращает значение true, если для заданного устройства включено отслеживание.

@param PlayerIndex                                    (ввод) Индекс проигрывателя.
@param Hand                                                  (ввод) Идентификатор отслеживаемого устройства.

@return Возвращает (логическое значение) true, если для указанного устройства настроено отслеживание.

`` /Script/XRBase.MotionTrackedDeviceFunctionLibrary:IsMotionTrackingEnabledForSource ``

## `` MotionTrackedDeviceFunctionLibrary:SetIsControllerMotionTrackingEnabledByDefault ``

Установить, активируются ли контроллеры с отслеживанием движения при создании по умолчанию или нет (в этом случае должны быть явно активированы).

@param Require                                        (вход) "true" означает, что контроллеры включены по умолчанию.  Включение сверх ограничения по количеству контроллеров приведёт к ошибке.

`` /Script/XRBase.MotionTrackedDeviceFunctionLibrary:SetIsControllerMotionTrackingEnabledByDefault ``

## `` XRAssetFunctionLibrary:AddDeviceVisualizationComponentBlocking ``

Создаёт компонент отрисовки для указанного устройства расширенной реальности.

ПРИМЕЧАНИЕ: серверная сторона связанной системы расширенной реальности должна предоставлять модель, чтобы это
      сработало — если таковая не будет доступна для определённого устройства, произойдёт
      ошибка, и вернётся недопустимый (пустой) объект.

@param  Target                               Целевой владелец для прикрепления компонента.
@param  XRDeviceId                   Указывает устройство, для которого вы хотите получить модель.
@param  bManualAttachment    Если задано, оставит компонент без прикрепления (отражает ту же самую настройку на типовом узле AddComponent). Если не задано, компонент будет крепиться к корню актора.
@param  RelativeTransform    Указывает начальное преобразование компонента (относительно родительского элемента его прикрепления).

@return Новый компонент, представляющий указанное устройство (недопустимое/пустое значение, если модель для устройства не существует).

`` /Script/XRBase.XRAssetFunctionLibrary:AddDeviceVisualizationComponentBlocking ``

## `` XRAssetFunctionLibrary:AddNamedDeviceVisualizationComponentBlocking ``

Создаёт компонент отрисовки для указанного устройства расширенной реальности.

ПРИМЕЧАНИЕ: серверная сторона связанной системы расширенной реальности должна предоставлять модель, чтобы это
      сработало — если она не будет доступна для определённого устройства, произойдёт
      ошибка, и вернётся недопустимый (пустой) объект.

@param  Target                               Целевой владелец для прикрепления компонента.
@param  SystemName                   (необязательно) Обозначает определённую систему расширенной реальности (т. е. "Oculus", "OpenXR" и т. д.). Если оставить значение "Нет", будет использоваться первая обнаруженная система, которая может отрисовать устройство.
@param  DeviceName                   Исходное название определённого устройства — следует ожидать те же названия, которые использует поле "MotionSource" в MotionControllerComponent ("слева", "справа" и т. д.).
@param  bManualAttachment    Если задано, оставит компонент без прикрепления (отражает ту же самую настройку на типовом узле AddComponent). Если не задано, компонент будет крепиться к корню актора.
@param  RelativeTransform    Указывает начальное преобразование компонента (относительно родительского элемента его прикрепления).

@return Новый компонент, представляющий указанное устройство (недопустимое или пустое значение, если модель для устройства не существует).

`` /Script/XRBase.XRAssetFunctionLibrary:AddNamedDeviceVisualizationComponentBlocking ``

## `` XRLoadingScreenFunctionLibrary:AddLoadingScreenSplash ``

Добавляет заставку на экран загрузки.

@param Texture                       (in) Ресурс текстуры, который будет использоваться для заставки.
@param Translation       (in) Начальный перенос центра заставки.
@param Rotation                      (in) Начальный поворот экрана-заставки с началом координат в центре заставки.
@param Size                  (in) Размер квадрата с экраном-заставкой.
@param DeltaRotation         (in) Пошаговый поворот, который добавляется каждый второй кадр к преобразованию квадрата. Квадрат вращается вокруг своего центра.
@param bClearBeforeAdd       (in) Если true,  заставки очищаются перед добавлением новой.

`` /Script/XRBase.XRLoadingScreenFunctionLibrary:AddLoadingScreenSplash ``

## `` XRLoadingScreenFunctionLibrary:HideLoadingScreen ``

Скрыть экран-заставку и вернуться к обычному экрану.

`` /Script/XRBase.XRLoadingScreenFunctionLibrary:HideLoadingScreen ``

## `` XRLoadingScreenFunctionLibrary:SetLoadingScreen ``

Задаёт текстуру экрана загрузки для дисплеев виртуальной реальности.

@param Texture                       (in) Ресурс текстуры для экрана загрузки.
@param Scale                         (in) Масштаб четырёхугольника текстуры экрана загрузки.
@param Offset                        (in) Смещение четырёхугольника текстуры экрана загрузки по отношению к исходному пространству отслеживания, в метрах.
@param bShowLoadingMovie     (in) Если true, поддерживаются ресурсы анимированных текстур, в том числе мультимедийные текстуры.
@param bShowOnSet            (in) Если true, экран загрузки отображается сразу же после установки параметра.

`` /Script/XRBase.XRLoadingScreenFunctionLibrary:SetLoadingScreen ``

## `` XRLoadingScreenFunctionLibrary:ShowLoadingScreen ``

Показать экран загрузки и переопределить отображение виртуальной реальности

`` /Script/XRBase.XRLoadingScreenFunctionLibrary:ShowLoadingScreen ``

