# MixedRealityCaptureFramework

[Все модули](README.md)

## `` MixedRealityCaptureComponent:OnVideoFeedOpened ``

требуется использование UFunction для привязки

`` /Script/MixedRealityCaptureFramework.MixedRealityCaptureComponent:OnVideoFeedOpened ``

## `` MixedRealityCaptureComponent:SetEnableProjectionDepthTracking ``

По умолчанию включено; плоскость проекции отслеживается с помощью VR-шлема для симуляции
глубины для игрока. Отключить для предотвращения перемещения плоскости проекции.

`` /Script/MixedRealityCaptureFramework.MixedRealityCaptureComponent:SetEnableProjectionDepthTracking ``

## `` MixedRealityCaptureComponent:SetGarbageMatteActor ``

Установить внешний актор маскирования мусора, который будет применяться
вместо актора, используемого компонентом смешанной реальности в обычной конфигурации и основанного на сохранении игры.  Используется при настройке маскирования мусора
для предпросмотра маски мусора в реальном времени.

`` /Script/MixedRealityCaptureFramework.MixedRealityCaptureComponent:SetGarbageMatteActor ``

## `` MrcFocalDriver:GetHorizontalFieldOfView ``

Получить горизонтальное поле зрения этого провайдера.

`` /Script/MixedRealityCaptureFramework.MrcFocalDriver:GetHorizontalFieldOfView ``

## `` MrcUtilLibrary:GetMixedRealityCaptureTexture ``

Вернуть текстуру захвата или nullptr, если таковой не существует.

`` /Script/MixedRealityCaptureFramework.MrcUtilLibrary:GetMixedRealityCaptureTexture ``

## `` MrcUtilLibrary:IsMixedRealityCaptureBroadcasting ``

Вернуть значение true, если система отправляет текстуру захвата на экран наблюдателя.

`` /Script/MixedRealityCaptureFramework.MrcUtilLibrary:IsMixedRealityCaptureBroadcasting ``

## `` MrcUtilLibrary:SetMixedRealityCaptureBroadcasting ``

Включает/выключает отправку системой захвата текстуры захвата зрителю.

`` /Script/MixedRealityCaptureFramework.MrcUtilLibrary:SetMixedRealityCaptureBroadcasting ``

