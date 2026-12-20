# GoogleARCoreServices

[Все модули](README.md)

## `` CloudARPin:GetARPinCloudState ``

Получает текущее состояние облака этого CloudARPin.
Состояние облака может обновляться только один раз за кадр.

`` /Script/GoogleARCoreServices.CloudARPin:GetARPinCloudState ``

## `` CloudARPin:GetCloudID ``

Получает CloudID этого элемента CloudARPin.
@return      Возвращает непустую строку FString, если элемент CloudARPin готов, в противном случае возвращает
         пустой элемент FString.

`` /Script/GoogleARCoreServices.CloudARPin:GetCloudID ``

## `` GoogleARCoreServicesFunctionLibrary:ConfigGoogleARCoreServices ``

Настроить текущий сеанс дополненной реальности Unreal с необходимой конфигурацией GoogleARCoreServices.
Если есть запущенный сеанс дополненной реальности, конфигурация запустится мгновенно. В противном случае
она запустится при запуске следующего сеанса дополненной реальности.

@param ServiceConfig  Необходимая конфигурация GoogleARCoreServices.
@return               Возвращает значение true, если GoogleARCoreServices настроены успешно.
                      Принимает значение false, если конфигурация не сработала.

`` /Script/GoogleARCoreServices.GoogleARCoreServicesFunctionLibrary:ConfigGoogleARCoreServices ``

## `` GoogleARCoreServicesFunctionLibrary:CreateAndHostCloudARPin ``

Создание и размещение CloudARPin, а также мгновенный возврат его значения.
Обратите внимание, что эта функция лишь запускает процесс размещения. Вызвать GetARPinCloudState, чтобы проверить
, завершено ли размещение или при выполнении возникла ошибка.

`` /Script/GoogleARCoreServices.GoogleARCoreServicesFunctionLibrary:CreateAndHostCloudARPin ``

## `` GoogleARCoreServicesFunctionLibrary:CreateAndHostCloudARPinLatentAction ``

Это запустит скрытое действие по размещению ARPin и созданию из него UCloudARPin.
Полный поток этого скрытого действия будет запущен, если размещение завершено
или произошла ошибка.

UCloudARPin всегда будет создаваться при вызове этой функции, даже если
CloudId не удалось разместить. Вы можете проверить CloudState при возврате UCloudARPin
, чтобы узнать, почему размещение не было выполнено.

@param ARPinToHost       Размещаемый ARPin.
@param LifetimeInDays        Срок существования привязки облака в днях.
@param OutHostingResult  Результат размещения ARPin.
@param OutCloudARPin     Новый экземпляр UCloudARPin, созданный с помощью входных данных ARPinToHost.

`` /Script/GoogleARCoreServices.GoogleARCoreServicesFunctionLibrary:CreateAndHostCloudARPinLatentAction ``

## `` GoogleARCoreServicesFunctionLibrary:CreateAndResolveCloudARPin ``

Создание и определение CloudARPin, а также мгновенный возврат его значения.
Эта функция лишь запускает процесс получения. Вызвать GetARPinCloudState, чтобы проверить
, завершено ли получение или при выполнении возникла ошибка.

`` /Script/GoogleARCoreServices.GoogleARCoreServicesFunctionLibrary:CreateAndResolveCloudARPin ``

## `` GoogleARCoreServicesFunctionLibrary:CreateAndResolveCloudARPinLatentAction ``

Запустит скрытое действие по созданию UCloudARPin с помощью заданного CloudId. Полный поток
этого скрытого действия будет запущен, если создание UCloudARPin выполнено успешно или если
произошла ошибка.

UCloudARPin всегда будет создаваться при вызове этой функции, даже если
CloudId не удалось определить. Вы можете проверить CloudState при возврате UCloudARPin
, чтобы узнать, почему определение не было выполнено.

@param CloudId               CloudId, который будет использоваться для определения ARPin
@param OutAcquiringResult    ARPin, получающий результат.
@param OutARPin              ARPin, создаваемый при вызове этой функции.

`` /Script/GoogleARCoreServices.GoogleARCoreServicesFunctionLibrary:CreateAndResolveCloudARPinLatentAction ``

## `` GoogleARCoreServicesFunctionLibrary:GetAllCloudARPin ``

Получить список всех CloudARPin в текущем сеансе ARSession.

`` /Script/GoogleARCoreServices.GoogleARCoreServicesFunctionLibrary:GetAllCloudARPin ``

## `` GoogleARCoreServicesFunctionLibrary:RemoveCloudARPin ``

Удалить указанный контакт CloudARPin из текущего сеанса ARSession.

`` /Script/GoogleARCoreServices.GoogleARCoreServicesFunctionLibrary:RemoveCloudARPin ``

