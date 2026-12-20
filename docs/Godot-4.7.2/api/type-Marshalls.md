# Marshalls

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Marshalls.xml)

Помощники по преобразованию (маршалингу) и кодированию данных.

Предоставляет служебные функции преобразования и кодирования данных.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-e8f33b06bf6ad3"></a>

### `base64_to_raw(base64_str: String) → PackedByteArray`

[core_bind.cpp, строка 1356](../source/core/4d5744a7510ae3.html#f161)

Возвращает декодированный [PackedByteArray](type-PackedByteArray.md), соответствующий закодированной в Base64 строке `base64_str`.

<a id="entry-2c80140d6f0212"></a>

### `base64_to_utf8(base64_str: String) → String`

[core_bind.cpp, строка 1383](../source/core/4d5744a7510ae3.html#f163)

Возвращает декодированную строку, соответствующую строке в кодировке Base64 `base64_str`.

<a id="entry-b6c1f997bab817"></a>

### `base64_to_variant(base64_str: String, allow_objects: bool = false) → Variant`

[core_bind.cpp, строка 1332](../source/core/4d5744a7510ae3.html#f159)

Возвращает декодированный [Variant](type-Variant.md), соответствующий закодированной в Base64 строке `base64_str`. Если `allow_objects` равен `true`, декодирование объектов разрешено.
Внутренне это использует тот же механизм декодирования, что и метод `@GlobalScope.bytes_to_var`.
**Предупреждение:** Десериализованные объекты могут содержать код, который выполняется. Не используйте эту опцию, если сериализованный объект поступает из ненадежных источников, чтобы избежать потенциальных угроз безопасности, таких как удаленное выполнение кода.

<a id="entry-08bc4ab1a8e3c6"></a>

### `raw_to_base64(array: PackedByteArray) → String`

[core_bind.cpp, строка 1350](../source/core/4d5744a7510ae3.html#f160)

Возвращает строку заданного [PackedByteArray](type-PackedByteArray.md) в кодировке Base64.

<a id="entry-99ea7f7e4f232a"></a>

### `utf8_to_base64(utf8_str: String) → String`

[core_bind.cpp, строка 1373](../source/core/4d5744a7510ae3.html#f162)

Возвращает строку UTF-8 `utf8_str` в кодировке Base64.

<a id="entry-e28c7139758298"></a>

### `variant_to_base64(variant: Variant, full_objects: bool = false) → String`

[core_bind.cpp, строка 1314](../source/core/4d5744a7510ae3.html#f158)

Возвращает строку [Variant](type-Variant.md) `variant` в кодировке Base64. Если `full_objects` равно `true`, кодирование объектов разрешено (и потенциально может включать код).
Внутри это использует тот же механизм кодирования, что и метод `@GlobalScope.var_to_bytes`.
