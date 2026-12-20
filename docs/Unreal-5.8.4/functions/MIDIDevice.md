# MIDIDevice

[Все модули](README.md)

## `` MIDIDeviceManager:CreateMIDIDeviceController ``

Создаёт экземпляр контроллера MIDI-устройства, который можно использовать для взаимодействия с подключённым MIDI-устройством

@param       DeviceID                Идентификатор MIDI-устройства, с которым нужно обмениваться данными.  Чтобы получить перечисление доступных устройств, выполните команду "Найти MIDI-устройства".
@param       MIDIBufferSize  Насколько большим должен быть размер буфера (в количестве MIDI-событий) для входящих MIDI-данных.  Большие значения могут привести к увеличению задержки для входящих событий, но не устанавливайте слишком низкие значения, иначе возможен пропуск событий и материал будет звучать плохо.

@return      При успешном выполнении возвращает корректный объект контроллера MIDI-устройства.  Если что-то пошло не так, возвращается ссылка null.

`` /Script/MIDIDevice.MIDIDeviceManager:CreateMIDIDeviceController ``

## `` MIDIDeviceManager:CreateMIDIDeviceInputController ``

Создаёт экземпляр контроллера MIDI-устройства, который можно использовать для взаимодействия с подключённым MIDI-устройством

@param       DeviceID                Идентификатор MIDI-устройства, с которым нужно обмениваться данными.  Чтобы получить перечисление доступных устройств, выполните команду "Найти MIDI-устройства".
@param       MIDIBufferSize  Насколько большим должен быть размер буфера (в количестве MIDI-событий) для входящих MIDI-данных.  Большие значения могут привести к увеличению задержки для входящих событий, но не устанавливайте слишком низкие значения, иначе возможен пропуск событий и материал будет звучать плохо.

@return      При успешном выполнении возвращает корректный объект контроллера MIDI-устройства.  Если что-то пошло не так, возвращается ссылка null.

`` /Script/MIDIDevice.MIDIDeviceManager:CreateMIDIDeviceInputController ``

## `` MIDIDeviceManager:CreateMIDIDeviceOutputController ``

Создаёт экземпляр контроллера MIDI-устройства вывода, который можно использовать для взаимодействия с подключённым MIDI-устройством

@param       DeviceID                Идентификатор MIDI-устройства, с которым нужно обмениваться данными.  Чтобы получить перечисление доступных устройств, выполните команду "Найти MIDI-устройства".

@return      При успешном выполнении возвращает корректный объект контроллера MIDI-устройства.  Если что-то пошло не так, возвращается ссылка null.

`` /Script/MIDIDevice.MIDIDeviceManager:CreateMIDIDeviceOutputController ``

## `` MIDIDeviceManager:FindAllMIDIDeviceInfo ``

Перечисляет все MIDI-устройства ввода и вывода и возвращает полезную информацию, такую как идентификаторы и названия этих устройств. Эта операция несколько затрата в плане ресурсов,
поэтому выполняйте её только один раз при запуске или если считаете, что могло быть подключено новое устройство.

@param       OutMIDIInputDevices             Список доступных MIDI-устройств ввода
@param       OutMIDIOutputDevices    Список доступных MIDI-устройств вывода

`` /Script/MIDIDevice.MIDIDeviceManager:FindAllMIDIDeviceInfo ``

## `` MIDIDeviceManager:FindMIDIDevices ``

Перечисляет все подключённые MIDI-устройства и сообщает их идентификаторы и названия.  Эта операция несколько затрата в плане ресурсов,
поэтому выполняйте её только один раз при запуске или если считаете, что могло быть подключено новое устройство.

@param       OutMIDIDevices  Список доступных MIDI-устройств

`` /Script/MIDIDevice.MIDIDeviceManager:FindMIDIDevices ``

## `` MIDIDeviceManager:GetDefaultMIDIInputDeviceID ``

Получает идентификатор MIDI-устройства ввода по умолчанию. Чтобы получить перечисление доступных устройств ввода, выполните предварительно команду "Найти информацию обо всех MIDI-устройствах".

@param       DeviceID                Идентификатор MIDI-устройства ввода с этим названием.

`` /Script/MIDIDevice.MIDIDeviceManager:GetDefaultMIDIInputDeviceID ``

## `` MIDIDeviceManager:GetDefaultMIDIOutputDeviceID ``

Получает идентификатор MIDI-устройства вывода по умолчанию. Чтобы получить перечисление доступных устройств ввода, выполните предварительно команду "Найти информацию обо всех MIDI-устройствах".

@param       DeviceID                Идентификатор MIDI-устройства вывода с этим названием.

`` /Script/MIDIDevice.MIDIDeviceManager:GetDefaultMIDIOutputDeviceID ``

## `` MIDIDeviceManager:GetMIDIInputDeviceIDByName ``

Получает идентификатор MIDI-устройства ввода по названию. Чтобы получить перечисление доступных устройств ввода, выполните предварительно команду "Найти информацию обо всех MIDI-устройствах".

@param       DeviceName              Название MIDI-устройства, с которым нужно установить связь.
@param       DeviceID                Идентификатор MIDI-устройства с этим названием.

`` /Script/MIDIDevice.MIDIDeviceManager:GetMIDIInputDeviceIDByName ``

## `` MIDIDeviceManager:GetMIDIOutputDeviceIDByName ``

Получает идентификатор MIDI-устройства вывода по названию. Чтобы получить перечисление доступных устройств вывода, выполните предварительно команду "Найти информацию обо всех MIDI-устройствах".

@param       DeviceName              Название MIDI-устройства, с которым нужно установить связь.
@param       DeviceID                Идентификатор MIDI-устройства вывода, связанного с этим названием.

`` /Script/MIDIDevice.MIDIDeviceManager:GetMIDIOutputDeviceIDByName ``

## `` MIDIDeviceManager:ShutDownAllMIDIDevices ``

Отключает любые существующие устройства MIDI, с тем чтобы не осталось неочищенных потоков, и помечает любой контроллер ввода или вывода для очистки

`` /Script/MIDIDevice.MIDIDeviceManager:ShutDownAllMIDIDevices ``

## `` MIDIDeviceOutputController:SendMIDIChannelAftertouch ``

Отправляет тип события давления на все клавиши канала после нажатия в MIDI

@param        Channel                         Отправляемый канал MIDI
@param        Amount                          Уровень давления на клавишу после нажатия в MIDI

`` /Script/MIDIDevice.MIDIDeviceOutputController:SendMIDIChannelAftertouch ``

## `` MIDIDeviceOutputController:SendMIDIControlChange ``

Отправляет тип события Изменение управления MIDI

@param        Channel                 Отправляемый канал MIDI
@param        Type                    Изменение типа управления MIDI
@param        Value                   Значение MIDI для изменения управления

`` /Script/MIDIDevice.MIDIDeviceOutputController:SendMIDIControlChange ``

## `` MIDIDeviceOutputController:SendMIDIEvent ``

Отправляет необработанные данные события MIDI для определённого типа события

@param        EventType               Тип события, указанный в структуре EMIDIEventType
@param        Channel                 Отправляемый канал MIDI
@param        Data1                   Первая часть данных MIDI
@param        Data2                   Вторая часть данных MIDI

`` /Script/MIDIDevice.MIDIDeviceOutputController:SendMIDIEvent ``

## `` MIDIDeviceOutputController:SendMIDINoteAftertouch ``

Отправляет тип события давления на клавишу после нажатия в MIDI

@param        Channel                 Отправляемый канал MIDI
@param        Note                    Значение ноты MIDI
@param        Amount                  Уровень давления на клавишу после нажатия в MIDI

`` /Script/MIDIDevice.MIDIDeviceOutputController:SendMIDINoteAftertouch ``

## `` MIDIDeviceOutputController:SendMIDINoteOff ``

Отправляет тип события отмены ноты MIDI

@param        Channel                 Отправляемый канал MIDI
@param        Note                    Значение ноты MIDI
@param        Velocity                Значение скорости MIDI

`` /Script/MIDIDevice.MIDIDeviceOutputController:SendMIDINoteOff ``

## `` MIDIDeviceOutputController:SendMIDINoteOn ``

Отправляет тип события включения ноты MIDI

@param        Channel                 Отправляемый канал MIDI
@param        Note                    Значение ноты MIDI
@param        Velocity                Значение скорости MIDI

`` /Script/MIDIDevice.MIDIDeviceOutputController:SendMIDINoteOn ``

## `` MIDIDeviceOutputController:SendMIDIPitchBend ``

Отправляет тип события изменения высоты тона MIDI

@param        Channel                 Отправляемый канал MIDI
@param        Pitch                   Значение MIDI для изменения высоты тона (от 0 до 16383)

`` /Script/MIDIDevice.MIDIDeviceOutputController:SendMIDIPitchBend ``

## `` MIDIDeviceOutputController:SendMIDIProgramChange ``

Отправляет тип события изменения программы MIDI

@param        Channel                         Отправляемый канал MIDI
@param        ProgramNumberType       Значение номера программы MIDI

`` /Script/MIDIDevice.MIDIDeviceOutputController:SendMIDIProgramChange ``

