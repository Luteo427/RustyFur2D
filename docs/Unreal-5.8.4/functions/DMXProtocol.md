# DMXProtocol

[Все модули](README.md)

## `` DMXProtocolBlueprintLibrary:GetLocalDMXNetworkInterfaceCardIPs ``

Возвращает IP-адреса сетевых карт, доступных системе.
@return              Возвращает IP-адреса сетевых карт

`` /Script/DMXProtocol.DMXProtocolBlueprintLibrary:GetLocalDMXNetworkInterfaceCardIPs ``

## `` DMXProtocolBlueprintLibrary:IsReceiveDMXEnabled ``

Возвращает информацию от том, включён ли глобально приём DMX из сети.
@return              Если возвращает true, DMX принимаются из сети

`` /Script/DMXProtocol.DMXProtocolBlueprintLibrary:IsReceiveDMXEnabled ``

## `` DMXProtocolBlueprintLibrary:IsSendDMXEnabled ``

Возвращает информацию от том, включена ли глобально передача DMX в сеть.
@return              Если возвращает true, DMX отправляются в сеть

`` /Script/DMXProtocol.DMXProtocolBlueprintLibrary:IsSendDMXEnabled ``

## `` DMXProtocolBlueprintLibrary:SetDMXInputPortDeviceAddress ``

Устанавливает адрес устройства выходного порта. Для сетевых протоколов это IP-адрес сетевой карты.
@param InputPort                     Входной порт, для которого следует установить адрес устройства
@param DeviceAddress         Адрес устройства, которое должно использовать входной порт

`` /Script/DMXProtocol.DMXProtocolBlueprintLibrary:SetDMXInputPortDeviceAddress ``

## `` DMXProtocolBlueprintLibrary:SetDMXOutputPortDestinationAddresses ``

Устанавливает адрес назначения выходного порта. Для сетевых протоколов это одноадресный IP-адрес. Не требуется для многоадресной передачи и трансляций.
@param PortName                              Выходной порт, для которого нужно установить одноадресный IP-адрес
@param DestinationAddress    Адрес назначения для выходного порта

`` /Script/DMXProtocol.DMXProtocolBlueprintLibrary:SetDMXOutputPortDestinationAddresses ``

## `` DMXProtocolBlueprintLibrary:SetDMXOutputPortDeviceAddress ``

Устанавливает адрес устройства выходного порта. Для сетевых протоколов это IP-адрес сетевой карты.
@param OutputPort                     Выходной порт, для которого следует установить адрес устройства
@param DeviceAddress         Адрес устройства, которое должно использовать выходной порт

`` /Script/DMXProtocol.DMXProtocolBlueprintLibrary:SetDMXOutputPortDeviceAddress ``

## `` DMXProtocolBlueprintLibrary:SetReceiveDMXEnabled ``

Устанавливает, получать DMX из сети или нет
@param bReceiveDMXEnabled    Если true, принимает входящие пакеты DMX на портах ввода, в противном случае игнорирует их (глобально).
@param bAffectEditor                Если true, влияет на редактор.

`` /Script/DMXProtocol.DMXProtocolBlueprintLibrary:SetReceiveDMXEnabled ``

## `` DMXProtocolBlueprintLibrary:SetSendDMXEnabled ``

Определяет, отправляется ли DMX в сеть
@param bSendDMXEnabled              Если true, отправляет пакеты DMX на порты вывода, в противном случае игнорирует все вызовы отправки (глобально).
@param bAffectEditor                Если true, влияет на редактор.

`` /Script/DMXProtocol.DMXProtocolBlueprintLibrary:SetSendDMXEnabled ``

