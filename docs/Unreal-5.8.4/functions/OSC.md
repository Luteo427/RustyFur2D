# OSC

[Все модули](README.md)

## `` OSCClient:GetSendIPAddress ``

Получает порт и IP-адрес клиента OSC.

`` /Script/OSC.OSCClient:GetSendIPAddress ``

## `` OSCClient:SendOSCBundle ``

Отправить пакет OSC по сети.

`` /Script/OSC.OSCClient:SendOSCBundle ``

## `` OSCClient:SendOSCMessage ``

Отправить сообщение OSC на определённый адрес.

`` /Script/OSC.OSCClient:SendOSCMessage ``

## `` OSCClient:SetSendIPAddress ``

Задаёт IP-адрес и порт клиента OSC. Возвращает значение, указывающее,
удалось успешно задать адрес и порт или нет.

`` /Script/OSC.OSCClient:SetSendIPAddress ``

## `` OSCManager:AddAddress ``

Добавляет значение адреса (упакованного как строка) в конец OSCMessage

`` /Script/OSC.OSCManager:AddAddress ``

## `` OSCManager:AddBlob ``

Добавляет значение blob в конец OSCMessage

`` /Script/OSC.OSCManager:AddBlob ``

## `` OSCManager:AddBool ``

Добавляет логическое значение в конец OSCMessage

`` /Script/OSC.OSCManager:AddBool ``

## `` OSCManager:AddBundleToBundle ``

Добавляет пакет комплекта в комплект.

`` /Script/OSC.OSCManager:AddBundleToBundle ``

## `` OSCManager:AddFloat ``

Добавляет значение с плавающей запятой в конец OSCMessage

`` /Script/OSC.OSCManager:AddFloat ``

## `` OSCManager:AddInt32 ``

Добавляет значение Int32 в конец OSCMessage

`` /Script/OSC.OSCManager:AddInt32 ``

## `` OSCManager:AddInt64 ``

Добавляет значение Int64 в конец OSCMessage

`` /Script/OSC.OSCManager:AddInt64 ``

## `` OSCManager:AddMessageToBundle ``

Добавляет предоставленный пакет сообщения в комплект.

`` /Script/OSC.OSCManager:AddMessageToBundle ``

## `` OSCManager:AddString ``

Добавляет строковое значение в конец OSCMessage

`` /Script/OSC.OSCManager:AddString ``

## `` OSCManager:ClearBundle ``

Удаляет из предоставленного комплекта все внутренние сообщения / пакеты.

`` /Script/OSC.OSCManager:ClearBundle ``

## `` OSCManager:ClearMessage ``

Удаляет из предоставленного сообщения все аргументы.

`` /Script/OSC.OSCManager:ClearMessage ``

## `` OSCManager:ClearOSCAddressContainers ``

Удаляет из контейнеров предоставленный адрес OSC Address

`` /Script/OSC.OSCManager:ClearOSCAddressContainers ``

## `` OSCManager:ConvertStringToOSCAddress ``

Преобразует строку в адрес OSC Address

`` /Script/OSC.OSCManager:ConvertStringToOSCAddress ``

## `` OSCManager:CreateOSCClient ``

Создаёт клиент OSC.  Если значение для SendIPAddress оставить пустым (или равным "0"),
попробует использовать IP-адрес локального компьютера.

`` /Script/OSC.OSCManager:CreateOSCClient ``

## `` OSCManager:CreateOSCServer ``

Создаёт сервер OSC.  Если значение для ReceiveIPAddress оставить пустым (или равным \'0\'),
попробует использовать IP-адрес LocalHost. Если установлено значение StartListening,
сразу же начинается прослушивание при создании.

`` /Script/OSC.OSCManager:CreateOSCServer ``

## `` OSCManager:FindObjectAtOSCAddress ``

Находит объект с указанным адресом OSC в форме пути, где контейнеры соответствуют папкам пути, а метод адреса — названию объекта.
Поддерживаются только родительские объекты.

`` /Script/OSC.OSCManager:FindObjectAtOSCAddress ``

## `` OSCManager:GetAddress ``

Устанавливает значение для адреса в предоставленном индексе в OSCMessage, если находится в границах и тип OSC соответствует типу \'Строка\' (возвращает НЕ адрес сообщения,
а строку, упакованную в сообщение и преобразуемую в адрес OSC). Возвращает информацию о том, если строка найдена по индексу и содержит допустимый путь к адресу OSC.

`` /Script/OSC.OSCManager:GetAddress ``

## `` OSCManager:GetAllAddresses ``

Возвращает все строки, являющиеся допустимыми путями адреса, в порядке, полученном от OSCMessage (НЕ ВКЛЮЧАЕТ адрес сообщения, только
строки сообщения, являющиеся допустимыми путями).

`` /Script/OSC.OSCManager:GetAllAddresses ``

## `` OSCManager:GetAllBools ``

Возвращает все логические значения в порядке, полученном от OSCMessage

`` /Script/OSC.OSCManager:GetAllBools ``

## `` OSCManager:GetAllFloats ``

Возвращает все значения с плавающей запятой в порядке, полученном от OSCMessage

`` /Script/OSC.OSCManager:GetAllFloats ``

## `` OSCManager:GetAllInt32s ``

Возвращает все целочисленные значения в порядке, полученном от OSCMessage

`` /Script/OSC.OSCManager:GetAllInt32s ``

## `` OSCManager:GetAllInt64s ``

Возвращает все значения Int64 в порядке, полученном от OSCMessage

`` /Script/OSC.OSCManager:GetAllInt64s ``

## `` OSCManager:GetAllStrings ``

Возвращает все строковые значения в порядке, полученном от OSCMessage

`` /Script/OSC.OSCManager:GetAllStrings ``

## `` OSCManager:GetBlob ``

Устанавливает значение blob в предоставленном индексе из OSCMessage, если находится в границах и тип совпадает

`` /Script/OSC.OSCManager:GetBlob ``

## `` OSCManager:GetBool ``

Устанавливает логическое значение в предоставленном индексе из OSCMessage, если находится в границах и тип совпадает

`` /Script/OSC.OSCManager:GetBool ``

## `` OSCManager:GetBundlesFromBundle ``

Заполняет массив дочерними пакетами, найденными в пакете.

`` /Script/OSC.OSCManager:GetBundlesFromBundle ``

## `` OSCManager:GetFloat ``

Установить значение с плавающей запятой в предоставленном индексе в OSCMessage, если находится в границах и тип совпадает

`` /Script/OSC.OSCManager:GetFloat ``

## `` OSCManager:GetInt32 ``

Установить целочисленное значение в предоставленном индексе в OSCMessage, если находится в границах и тип совпадает

`` /Script/OSC.OSCManager:GetInt32 ``

## `` OSCManager:GetInt64 ``

Установить значение Int64 в предоставленном индексе в OSCMessage, если находится в границах и тип совпадает

`` /Script/OSC.OSCManager:GetInt64 ``

## `` OSCManager:GetMessageFromBundle ``

Возвращает сообщение, найденное в комплекте по упорядоченному индексу.

`` /Script/OSC.OSCManager:GetMessageFromBundle ``

## `` OSCManager:GetMessagesFromBundle ``

Заполняет массив сообщениями, найденными в пакете.

`` /Script/OSC.OSCManager:GetMessagesFromBundle ``

## `` OSCManager:GetOSCAddressContainer ``

Возвращает контейнер адресов OSC по указанному \'индексу“. Возвращает пустую строку, если индекс выходит за границы.

`` /Script/OSC.OSCManager:GetOSCAddressContainer ``

## `` OSCManager:GetOSCAddressContainerPath ``

Возвращает полный путь к адресу OSC в формате \'/Container1/Container2/Method\'

`` /Script/OSC.OSCManager:GetOSCAddressContainerPath ``

## `` OSCManager:GetOSCAddressContainers ``

Строит ссылочный массив адресов контейнеров по порядку

`` /Script/OSC.OSCManager:GetOSCAddressContainers ``

## `` OSCManager:GetOSCAddressFullPath ``

Возвращает полный путь к адресу OSC в формате \'/Container1/Container2\'

`` /Script/OSC.OSCManager:GetOSCAddressFullPath ``

## `` OSCManager:GetOSCAddressMethod ``

Возвращает название метода для предоставленного адреса OSC

`` /Script/OSC.OSCManager:GetOSCAddressMethod ``

## `` OSCManager:GetOSCMessageAddress ``

Возвращает копию адреса OSC сообщения

`` /Script/OSC.OSCManager:GetOSCMessageAddress ``

## `` OSCManager:GetString ``

Установить строковое значение в предоставленном индексе в OSCMessage, если находится в границах и тип совпадает

`` /Script/OSC.OSCManager:GetString ``

## `` OSCManager:OSCAddressFromObjectPath ``

Преобразует путь к объекту в адрес OSC, папки в контейнеры адресов, а название объекта в метод адреса.
Поддерживаются только родительские объекты (см. UObjectBaseUtility::GetPathName и UObjectBaseUtility::GetFullName).

`` /Script/OSC.OSCManager:OSCAddressFromObjectPath ``

## `` OSCManager:OSCAddressFromObjectPathString ``

Преобразует строку пути к объекту в адрес OSC, папки в контейнеры адресов, а название объекта в метод адреса.
Поддерживаются только родительские объекты (см. UObjectBaseUtility::GetPathName и UObjectBaseUtility::GetFullName).

`` /Script/OSC.OSCManager:OSCAddressFromObjectPathString ``

## `` OSCManager:OSCAddressIsValidPath ``

Подтверждает допустимость адреса OSC

`` /Script/OSC.OSCManager:OSCAddressIsValidPath ``

## `` OSCManager:OSCAddressIsValidPattern ``

Подтверждает соответствие адреса OSC допустимому шаблону для сравнения

`` /Script/OSC.OSCManager:OSCAddressIsValidPattern ``

## `` OSCManager:OSCAddressPathMatchesPattern ``

Возвращает соответствие шаблона адреса предоставленному пути адреса.
Возвращает false, если переданный адрес не является допустимым путём.

`` /Script/OSC.OSCManager:OSCAddressPathMatchesPattern ``

## `` OSCManager:OSCAddressPopContainer ``

Извлекает контейнер из упорядоченного массива контейнеров. Если нет контейнеров, возвращает пустую строку

`` /Script/OSC.OSCManager:OSCAddressPopContainer ``

## `` OSCManager:OSCAddressPopContainers ``

Извлекает контейнер из упорядоченного массива контейнеров. Если NumContainers больше или равно количеству контейнеров в адресе, возвращает все контейнеры.

`` /Script/OSC.OSCManager:OSCAddressPopContainers ``

## `` OSCManager:OSCAddressPushContainer ``

Помещает контейнер в упорядоченный массив контейнеров адресов

`` /Script/OSC.OSCManager:OSCAddressPushContainer ``

## `` OSCManager:OSCAddressPushContainers ``

Помещает контейнер в упорядоченный массив контейнеров адресов

`` /Script/OSC.OSCManager:OSCAddressPushContainers ``

## `` OSCManager:OSCAddressRemoveContainers ``

Удалить контейнеры из упорядоченного массива контейнеров по индексу до количества контейнеров.

`` /Script/OSC.OSCManager:OSCAddressRemoveContainers ``

## `` OSCManager:ObjectPathFromOSCAddress ``

Преобразует адрес OSC Address в путь объекта.

`` /Script/OSC.OSCManager:ObjectPathFromOSCAddress ``

## `` OSCManager:SetOSCAddressMethod ``

Устанавливает название метода для предоставленного адреса OSC

`` /Script/OSC.OSCManager:SetOSCAddressMethod ``

## `` OSCManager:SetOSCMessageAddress ``

Устанавливает адрес OSC Address для предоставленного сообщения

`` /Script/OSC.OSCManager:SetOSCMessageAddress ``

## `` OSCServer:AddAllowlistedClient ``

Добавляет клиента в список разрешения клиентов, для которых выполняется прослушивание.

`` /Script/OSC.OSCServer:AddAllowlistedClient ``

## `` OSCServer:BindEventToOnOSCAddressPatternMatchesPath ``

Добавляет событие, которое отправляется при совпадении OSCAddressPattern.

`` /Script/OSC.OSCServer:BindEventToOnOSCAddressPatternMatchesPath ``

## `` OSCServer:ClearAllowlistedClients ``

Очищает список разрешения клиентов, для которых выполняется прослушивание.

`` /Script/OSC.OSCServer:ClearAllowlistedClients ``

## `` OSCServer:GetAllowlistedClients ``

Возвращает набор допустимых клиентов-конечных точек в виде строк, содержащих порт (необязательно).

`` /Script/OSC.OSCServer:GetAllowlistedClients ``

## `` OSCServer:GetBoundOSCAddressPatterns ``

Возвращает множество OSCAddressPatterns, которые в настоящее время прослушивают совпадения для отправки.

`` /Script/OSC.OSCServer:GetBoundOSCAddressPatterns ``

## `` OSCServer:GetIpAddress ``

Возвращает IP-адрес сервера при подключении в качестве строки.

`` /Script/OSC.OSCServer:GetIpAddress ``

## `` OSCServer:GetMulticastLoopback ``

Определяет необходимость выполнять обратный цикл, если указанный ReceiveIPAddress является многоадресным.

`` /Script/OSC.OSCServer:GetMulticastLoopback ``

## `` OSCServer:GetPort ``

Возвращает порт сервера (если подключен).

`` /Script/OSC.OSCServer:GetPort ``

## `` OSCServer:IsActive ``

Подтверждает режим активного прослушивания входящих сообщений на сервере.

`` /Script/OSC.OSCServer:IsActive ``

## `` OSCServer:Listen ``

Задаёт IP-адрес и порт для прослушивания данных OSC.

`` /Script/OSC.OSCServer:Listen ``

## `` OSCServer:RemoveAllowlistedClient ``

Удаляет клиента из списка разрешения клиентов, для которых выполняется прослушивание.

`` /Script/OSC.OSCServer:RemoveAllowlistedClient ``

## `` OSCServer:SetAddress ``

Установить адрес и порт сервера. Происходит сбой, если сервер в данный момент активен.

`` /Script/OSC.OSCServer:SetAddress ``

## `` OSCServer:SetAllowlistClientsEnabled ``

Если true, сервер будет обрабатывать сообщения,
полученные только от клиентов из списка разрешения.

`` /Script/OSC.OSCServer:SetAllowlistClientsEnabled ``

## `` OSCServer:SetMulticastLoopback ``

Задать необходимость выполнять обратный цикл, если указанный ReceiveIPAddress является многоадресным.

`` /Script/OSC.OSCServer:SetMulticastLoopback ``

## `` OSCServer:SetTickInEditor ``

Задать возможность отметить флажком экземпляр сервера в режиме редактора (только в режиме редактора и если он доступен схеме
для использования в сценариях утилит редактора/действиях сценария).

`` /Script/OSC.OSCServer:SetTickInEditor ``

## `` OSCServer:Stop ``

Останавливает и освобождает сетевой соединитель.

`` /Script/OSC.OSCServer:Stop ``

## `` OSCServer:UnbindAllEventsFromOnOSCAddressPatternMatchesPath ``

Удаляет OSCAddressPattern из отправляемых событий.

`` /Script/OSC.OSCServer:UnbindAllEventsFromOnOSCAddressPatternMatchesPath ``

## `` OSCServer:UnbindAllEventsFromOnOSCAddressPatternMatching ``

Удаляет все события из шаблонов OSCAddressPattern, предназначенных для отправки.

`` /Script/OSC.OSCServer:UnbindAllEventsFromOnOSCAddressPatternMatching ``

## `` OSCServer:UnbindEventFromOnOSCAddressPatternMatchesPath ``

Отвязывает указанное событие от шаблона OSCAddress.

`` /Script/OSC.OSCServer:UnbindEventFromOnOSCAddressPatternMatchesPath ``

