# UPNPDevice

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/upnp/doc_classes/UPNPDevice.xml)

Устройство Universal Plug and Play (UPnP).

Устройство Universal Plug and Play (UPnP). См. [UPNP](type-UPNP.md) для обнаружения UPnP и служебных функций. Предоставляет низкоуровневый доступ к командам управления UPNP. Позволяет управлять сопоставлениями портов (переадресацией портов) и запрашивать сетевую информацию устройства (например, локальный и внешний IP-адрес и статус). Обратите внимание, что методы этого класса являются синхронными и блокируют вызывающий поток.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-be8b5b2318c5fd"></a>

### `add_port_mapping(port: int, port_internal: int = 0, desc: String = "", proto: String = "UDP", duration: int = 0) → int`

Модификаторы `const`

Добавляет сопоставление портов для переадресации указанного внешнего порта на этом [UPNPDevice](type-UPNPDevice.md) для указанного протокола на локальную машину. См. `UPNP.add_port_mapping`.

<a id="entry-78dfcba09da1f9"></a>

### `delete_port_mapping(port: int, proto: String = "UDP") → int`

Модификаторы `const`

Удаляет сопоставление портов, идентифицированное заданной комбинацией порта и протокола на этом устройстве. См. `UPNP.delete_port_mapping`.

<a id="entry-2dd01b32990e9c"></a>

### `is_valid_gateway() → bool`

Модификаторы `const`

Возвращает `true`, если это допустимый IGD (InternetGatewayDevice), который потенциально поддерживает переадресацию портов.

<a id="entry-c7691c3020c941"></a>

### `query_external_address() → String`

Модификаторы `const`

Возвращает внешний IP-адрес этого [UPNPDevice](type-UPNPDevice.md) или пустую строку.

## Свойства

<a id="entry-e61e5b30005d10"></a>

### `description_url`

Тип `String` · Запись `set_description_url` · Чтение `get_description_url` · По умолчанию `""`

URL-адрес описания устройства.

<a id="entry-8afbe99889568e"></a>

### `igd_control_url`

Тип `String` · Запись `set_igd_control_url` · Чтение `get_igd_control_url` · По умолчанию `""`

IDG контрольный URL.

<a id="entry-336e41f0bcb4bf"></a>

### `igd_our_addr`

Тип `String` · Запись `set_igd_our_addr` · Чтение `get_igd_our_addr` · По умолчанию `""`

Адрес локальной машины в сети, подключающей ее к этому [UPNPDevice](type-UPNPDevice.md).

<a id="entry-6889db48078804"></a>

### `igd_service_type`

Тип `String` · Запись `set_igd_service_type` · Чтение `get_igd_service_type` · По умолчанию `""`

Тип службы IGD.

<a id="entry-340f3c7c19d025"></a>

### `igd_status`

Тип `int` · Запись `set_igd_status` · Чтение `get_igd_status` · Перечисление `UPNPDevice.IGDStatus` · По умолчанию `9`

Статус IGD.

<a id="entry-c942cc0ed477e2"></a>

### `service_type`

Тип `String` · Запись `set_service_type` · Чтение `get_service_type` · По умолчанию `""`

Тип услуг.

## Константы и перечисления

<a id="entry-ff083c70c7be99"></a>

### `IGD_STATUS_OK`

Значение `0` · Перечисление `IGDStatus`

OK.

<a id="entry-44ed6794b7f72c"></a>

### `IGD_STATUS_HTTP_ERROR`

Значение `1` · Перечисление `IGDStatus`

Ошибка HTTP.

<a id="entry-cceb642e2b8dfd"></a>

### `IGD_STATUS_HTTP_EMPTY`

Значение `2` · Перечисление `IGDStatus`

Пустой HTTP-ответ.

<a id="entry-b816cb6f1ebb9d"></a>

### `IGD_STATUS_NO_URLS`

Значение `3` · Перечисление `IGDStatus`

Возвращенный ответ не содержал URL-адресов.

**deprecated** Это значение больше не используется.

<a id="entry-d1ed3de00601a4"></a>

### `IGD_STATUS_NO_IGD`

Значение `4` · Перечисление `IGDStatus`

Недействительный IGD.

<a id="entry-1209ed0645f865"></a>

### `IGD_STATUS_DISCONNECTED`

Значение `5` · Перечисление `IGDStatus`

Отключен.

<a id="entry-bc8f22e40a9a9e"></a>

### `IGD_STATUS_UNKNOWN_DEVICE`

Значение `6` · Перечисление `IGDStatus`

Неизвестное устройство.

<a id="entry-d0d671a92944ef"></a>

### `IGD_STATUS_INVALID_CONTROL`

Значение `7` · Перечисление `IGDStatus`

Неверный контроль.

<a id="entry-71376bf18da849"></a>

### `IGD_STATUS_MALLOC_ERROR`

Значение `8` · Перечисление `IGDStatus`

Ошибка распределения памяти.

**deprecated** Это значение больше не используется.

<a id="entry-280b0571c3d01e"></a>

### `IGD_STATUS_UNKNOWN_ERROR`

Значение `9` · Перечисление `IGDStatus`

Неизвестная ошибка.

## Дополнительные методы в дампе Windows

<a id="entry-00b05cd8724c19"></a>

### `set_description_url(url: String) → void`

Записывает значение свойства `description_url`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e6a32b8f0aae5b"></a>

### `get_description_url() → String`

Возвращает значение свойства `description_url`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2bd79e26b2e363"></a>

### `set_service_type(type: String) → void`

Записывает значение свойства `service_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-417e2bf75b8f13"></a>

### `get_service_type() → String`

Возвращает значение свойства `service_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d6ed1edfed402a"></a>

### `set_igd_control_url(url: String) → void`

Записывает значение свойства `igd_control_url`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-008dad3a74f2da"></a>

### `get_igd_control_url() → String`

Возвращает значение свойства `igd_control_url`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-07e94f1675bc6f"></a>

### `set_igd_service_type(type: String) → void`

Записывает значение свойства `igd_service_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-21ea35a25e8903"></a>

### `get_igd_service_type() → String`

Возвращает значение свойства `igd_service_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5636024328e3d1"></a>

### `set_igd_our_addr(addr: String) → void`

Записывает значение свойства `igd_our_addr`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9385092a871d1d"></a>

### `get_igd_our_addr() → String`

Возвращает значение свойства `igd_our_addr`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fb40bfb412562a"></a>

### `set_igd_status(status: enum::UPNPDevice.IGDStatus) → void`

Записывает значение свойства `igd_status`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7a40386272862f"></a>

### `get_igd_status() → enum::UPNPDevice.IGDStatus`

Возвращает значение свойства `igd_status`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/upnp/upnp_device.cpp](../source/modules/3175a5b275a494.html)
- [modules/upnp/upnp_device.h](../source/modules/1aeea61a264e41.html)
