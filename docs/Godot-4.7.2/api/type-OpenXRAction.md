# OpenXRAction

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRAction.xml)

Действие OpenXR.

Этот ресурс определяет действие OpenXR. Действия могут использоваться как для входов (кнопки, джойстики, триггеры и т. д.), так и для выходов (тактильные сигналы).
OpenXR выполняет автоматическое преобразование между типом действия и типом ввода, когда это возможно. Аналоговый триггер, привязанный к логическому действию, таким образом вернет `false`, если триггер нажат, и `true`, если он нажат полностью.
Действия не привязаны напрямую к определенным устройствам, вместо этого OpenXR распознает ограниченное количество путей верхнего уровня, которые идентифицируют устройства по использованию. Мы можем ограничить, к каким устройствам может быть привязано действие, этими путями верхнего уровня. Например, действие, которое должно использоваться только для ручных контроллеров, может иметь связанные с ними пути верхнего уровня "/user/hand/left" и "/user/hand/right". Дополнительную информацию о путях верхнего уровня см. в разделе [зарезервированный путь в спецификации OpenXR](https://www.khronos.org/registry/OpenXR/specs/1.0/html/xrspec.html#semantic-path-reserved).
Обратите внимание, что для регистрации действия используется имя ресурса.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-8075d88cf4c609"></a>

### `action_type`

Тип `int` · Запись `set_action_type` · Чтение `get_action_type` · Перечисление `OpenXRAction.ActionType` · По умолчанию `1`

Тип действия.

<a id="entry-8fde7736647e92"></a>

### `localized_name`

Тип `String` · Запись `set_localized_name` · Чтение `get_localized_name` · По умолчанию `""`

Локализованное описание этого действия.

<a id="entry-92776e68f7add2"></a>

### `toplevel_paths`

Тип `PackedStringArray` · Запись `set_toplevel_paths` · Чтение `get_toplevel_paths` · По умолчанию `PackedStringArray()`

Набор путей верхнего уровня, к которым может быть привязано это действие.

## Константы и перечисления

<a id="entry-0ede8bf4705952"></a>

### `OPENXR_ACTION_BOOL`

Значение `0` · Перечисление `ActionType`

Это действие возвращает логическое значение.

<a id="entry-37ccbdb33ebd0c"></a>

### `OPENXR_ACTION_FLOAT`

Значение `1` · Перечисление `ActionType`

Это действие предоставляет плавающее значение между `0.0` и `1.0` для любого аналогового входа, такого как триггеры.

<a id="entry-1d00092e7a580b"></a>

### `OPENXR_ACTION_VECTOR2`

Значение `2` · Перечисление `ActionType`

Это действие предоставляет значение [Vector2](type-Vector2.md) и может быть привязано к встроенным трекпадам и джойстикам.

<a id="entry-09c1cd44ead27a"></a>

### `OPENXR_ACTION_POSE`

Значение `3` · Перечисление `ActionType`

Действие OpenXR представляет пространственную позу, включающую положение и ориентацию.

## Дополнительные методы в дампе Windows

<a id="entry-1094a2822e5247"></a>

### `set_localized_name(localized_name: String) → void`

[openxr_action.cpp, строка 79](../source/modules/6204fe1fd60def.html#f3)

Записывает значение свойства `localized_name`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f2abce9fdad567"></a>

### `get_localized_name() → String`

[openxr_action.cpp, строка 84](../source/modules/6204fe1fd60def.html#f4)

Возвращает значение свойства `localized_name`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c606c0fcf3b5a1"></a>

### `set_action_type(action_type: enum::OpenXRAction.ActionType) → void`

[openxr_action.cpp, строка 88](../source/modules/6204fe1fd60def.html#f5)

Записывает значение свойства `action_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-905f6ff4aa4bb5"></a>

### `get_action_type() → enum::OpenXRAction.ActionType`

[openxr_action.cpp, строка 93](../source/modules/6204fe1fd60def.html#f6)

Возвращает значение свойства `action_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b17689180f8f4d"></a>

### `set_toplevel_paths(toplevel_paths: PackedStringArray) → void`

[openxr_action.cpp, строка 97](../source/modules/6204fe1fd60def.html#f7)

Записывает значение свойства `toplevel_paths`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5ea2cdb12796e1"></a>

### `get_toplevel_paths() → PackedStringArray`

[openxr_action.cpp, строка 102](../source/modules/6204fe1fd60def.html#f8)

Возвращает значение свойства `toplevel_paths`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/openxr/action_map/openxr_action.cpp](../source/modules/6204fe1fd60def.html)
- [modules/openxr/action_map/openxr_action.h](../source/modules/3a9d02426f7679.html)
