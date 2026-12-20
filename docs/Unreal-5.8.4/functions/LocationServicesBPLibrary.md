# LocationServicesBPLibrary

[Все модули](README.md)

## `` LocationServices:AreLocationServicesEnabled ``

Проверяет включение на мобильном устройстве сервисов определения местоположения для этого приложения.
@return - Возвращает "true", если на мобильном устройстве включен соответствующий сервис для этого приложения

Результат — `` bool ``.

Категория — Services|Mobile|Location.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/LocationServicesBPLibrary.LocationServices:AreLocationServicesEnabled ``

## `` LocationServices:GetLastKnownLocation ``

Возвращает информацию о последнем местоположении, предоставленную службой местоположения. Если местоположение не обновлялось, возвращает
структуру, заполненную значениями по умолчанию.
@return — последнее известное местоположение из обновлений

Результат — `` FLocationServicesData ``.

Категория — Services|Mobile|Location.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/LocationServicesBPLibrary.LocationServices:GetLastKnownLocation ``

## `` LocationServices:GetLocationServicesImpl ``

Возвращает объект реализации служб местоположения. Предназначен для настройки делегата FLocationServicesData_OnLocationChanged
в схемах.
@return - объект реализации Android или iOS

Результат — `` ULocationServicesImpl* ``.

Категория — Services|Mobile|Location.

Флаги — Final, Native, Static, Public, BlueprintCallable.

`` /Script/LocationServicesBPLibrary.LocationServices:GetLocationServicesImpl ``

## `` LocationServices:InitLocationServices ``

Вызывается для настройки сервиса определения местоположения перед использованием.

@param Accuracy – как указано в перечислении выше.
@param UpdateFrequency – в миллисекундах. (только для Android)
@param MinDistance – Мин. расстояние до обновления местоположения (в метрах). 0 означает "обновить как можно быстрее"
@return - Возвращает true, если инициализация выполнена успешно

Результат — `` bool ``.

Категория — Services|Mobile|Location.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Accuracy `` | `` ELocationAccuracy `` | — | — |
| `` UpdateFrequency `` | `` float `` | — | — |
| `` MinDistanceFilter `` | `` float `` | — | — |

`` /Script/LocationServicesBPLibrary.LocationServices:InitLocationServices ``

## `` LocationServices:IsLocationAccuracyAvailable ``

Проверяет поддержку текущим устройством заданной точности.
@param Accuracy — проверяемая точность
@return — true, если мобильное устройство поддерживает заданную точность, если false, будет использовать другую точность

Результат — `` bool ``.

Категория — Services|Mobile|Location.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Accuracy `` | `` ELocationAccuracy `` | — | — |

`` /Script/LocationServicesBPLibrary.LocationServices:IsLocationAccuracyAvailable ``

## `` LocationServices:StartLocationServices ``

Запускает запрос обновлений местоположения от соответствующего сервиса определения местоположения
@return - Возвращает "true", если запуск прошёл успешно

Результат — `` bool ``.

Категория — Services|Mobile|Location.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/LocationServicesBPLibrary.LocationServices:StartLocationServices ``

## `` LocationServices:StopLocationServices ``

Останавливает обновления местоположения от службы определения местоположения, которая была запущена с помощью StartLocationService.
@return — true, если остановка произведена успешно

Результат — `` bool ``.

Категория — Services|Mobile|Location.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/LocationServicesBPLibrary.LocationServices:StopLocationServices ``

## `` LocationServicesData_OnLocationChanged__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LocationData `` | `` FLocationServicesData `` | — | — |

`` /Script/LocationServicesBPLibrary.LocationServicesData_OnLocationChanged__DelegateSignature ``

