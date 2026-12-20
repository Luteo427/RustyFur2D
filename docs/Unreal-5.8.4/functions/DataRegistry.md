# DataRegistry

[Все модули](README.md)

## `` DataRegistrySubsystem:AcquireItemBP ``

Запускает асинхронное получение элемента реестра данных, который может быть ещё не кэширован, и к которому потом получается доступ для получения элемента реестра данных из поиска.
Эта функция работает корректно, только если реестр данных настроен для поддержки асинхронных запросов.

@param ItemID                        Идентификатор элемента, который нужно искать в кэше
@param AcquireCallback       Делегат, который будет вызван после успешного или провального завершения получения
@returns                                     Возвращает true, если запрос был запущен, или false при обнаружении критической ошибки

`` /Script/DataRegistry.DataRegistrySubsystem:AcquireItemBP ``

## `` DataRegistrySubsystem:Conv_DataRegistryIdToString ``

Конвертирует идентификатор реестра данных в строку. Другое направление не предоставляется, поскольку его невозможно проверить

`` /Script/DataRegistry.DataRegistrySubsystem:Conv_DataRegistryIdToString ``

## `` DataRegistrySubsystem:Conv_DataRegistryTypeToString ``

Конвертирует тип реестра данных в строку. Другое направление не предоставляется, поскольку его невозможно проверить

`` /Script/DataRegistry.DataRegistrySubsystem:Conv_DataRegistryTypeToString ``

## `` DataRegistrySubsystem:EqualEqual_DataRegistryId ``

Возвращает "true", если значения равны (А==В)

`` /Script/DataRegistry.DataRegistrySubsystem:EqualEqual_DataRegistryId ``

## `` DataRegistrySubsystem:EqualEqual_DataRegistryType ``

Возвращает "true", если значения равны (А==В)

`` /Script/DataRegistry.DataRegistrySubsystem:EqualEqual_DataRegistryType ``

## `` DataRegistrySubsystem:EvaluateDataRegistryCurve ``

Пытается рассчитать кривую, хранящуюся в кэше DataRegistry, используя определённое входное значение

@param ItemID                Идентификатор элемента для поиска в кэше
@param Input Value    Входное значение времени/уровня/параметра, используемое для расчёта кривой в определённом положении
@param DefaultValue  Значение, которое следует использовать, если кривая не найдена или входное значение выходит за пределы допустимого диапазона
@param OutValue              Результат будет заменён рассчитанным значением или, если расчёт не удастся, значением по умолчанию

`` /Script/DataRegistry.DataRegistrySubsystem:EvaluateDataRegistryCurve ``

## `` DataRegistrySubsystem:FindCachedItemBP ``

Предпринимает попытку получить кэшированные данные структуры из DataRegistry; возвращает OutItem, если элемент доступен.
Для удобства в этой версии предусмотрено два выходных контакта, при этом к OutItem не следует обращаться через контакт "Не найдено".

@param ItemID                Идентификатор элемента для поиска в кэше
@param OutItem               Должен быть тот же тип, что и реестр; если элемент найден, он будет заполнен найденными данными
@param OutResult             Выбрать исполнительный контакт, если элемент найден и OutItem является допустимым

`` /Script/DataRegistry.DataRegistrySubsystem:FindCachedItemBP ``

## `` DataRegistrySubsystem:FindCachedItemFromLookupBP ``

Предпринимает попытку получить данные структуры из кэша DataRegistry после асинхронного получения, а также возвращает OutItem, если элемент доступен.
OutItem не должен быть доступен из контакта "Не найдено".

@param ItemID                        Идентификатор элемента для поиска в кэше
@param ResolvedLookup        Преобразованный идентификатор, возвращаемый функцией получения
@param OutItem                       Должен быть тем же типом, что и реестр; если элемент найден, он заполняется найденными данными
@param OutResult                     Выбрать исполнительный контакт, если элемент найден и OutItem является допустимым

`` /Script/DataRegistry.DataRegistrySubsystem:FindCachedItemFromLookupBP ``

## `` DataRegistrySubsystem:GetCachedItemBP ``

Предпринимает попытку получить кэшированные данные структуры из DataRegistry; изменяет OutItem, если элемент доступен.
Эта версия содержит параметр ввода и простой возврат простого булева результата.

@param ItemID                Идентификатор элемента для поиска в кэше
@param OutItem               Должен быть тот же тип, что и реестр; если элемент найден, он будет заполнен найденными данными
@returns                             Возвращает значение true, если элемент найден и OutItem изменён

`` /Script/DataRegistry.DataRegistrySubsystem:GetCachedItemBP ``

## `` DataRegistrySubsystem:GetCachedItemFromLookupBP ``

Не поддерживается для возможности использовать FindCachedItemFromLookupBP, но пока действует корректно

`` /Script/DataRegistry.DataRegistrySubsystem:GetCachedItemFromLookupBP ``

## `` DataRegistrySubsystem:GetPossibleDataRegistryIdList ``

Возвращает список известных идентификаторов для активного реестра данных, чтобы по ним можно было выполнить перебор с помощью функции поиска или получения.
В зависимости от того, как настроен реестр, количество идентификаторов может быть большим, при этом не все они могут быть доступны.

@param RegistryType  Тип реестра данных для запроса
@param OutIdList             Список известных идентификаторов для заданного типа (будет пустым, если тип не зарегистрирован)

`` /Script/DataRegistry.DataRegistrySubsystem:GetPossibleDataRegistryIdList ``

## `` DataRegistrySubsystem:IsValidDataRegistryId ``

Возвращает true, если это непустой идентификатор элемента, не проверяет, зарегистрирован ли он в данный момент

`` /Script/DataRegistry.DataRegistrySubsystem:IsValidDataRegistryId ``

## `` DataRegistrySubsystem:IsValidDataRegistryType ``

Возвращает true, если это непустой тип, не проверяет, зарегистрирован ли он в данный момент

`` /Script/DataRegistry.DataRegistrySubsystem:IsValidDataRegistryType ``

## `` DataRegistrySubsystem:NotEqual_DataRegistryId ``

Возвращает "true", если значения не равны (А != B)

`` /Script/DataRegistry.DataRegistrySubsystem:NotEqual_DataRegistryId ``

## `` DataRegistrySubsystem:NotEqual_DataRegistryType ``

Возвращает "true", если значения не равны (А != B)

`` /Script/DataRegistry.DataRegistrySubsystem:NotEqual_DataRegistryType ``

