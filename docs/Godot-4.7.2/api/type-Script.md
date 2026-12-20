# Script

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Script.xml)

Класс, хранящийся как ресурс.

Класс, хранящийся как ресурс. Скрипт расширяет функциональность всех объектов, которые его инстанцируют.
Это базовый класс для всех скриптов, и его не следует использовать напрямую. Попытка создать новый скрипт с этим классом приведет к ошибке.
Метод `new` подкласса скрипта создает новый экземпляр. `Object.set_script` расширяет существующий объект, если класс этого объекта соответствует одному из базовых классов скрипта.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Руководства

- [Scripting documentation index](../manual/tutorials/scripting/index.html)

## Методы

<a id="entry-80180a4a3690b0"></a>

### `can_instantiate() → bool`

Модификаторы `const`

Возвращает `true`, если скрипт может быть создан.

<a id="entry-362b9f9cae4cda"></a>

### `get_base_script() → Script`

Модификаторы `const`

Возвращает скрипт, напрямую унаследованный данным скриптом.

<a id="entry-5504eecf3bde80"></a>

### `get_global_name() → StringName`

Модификаторы `const`

Возвращает имя класса, связанного со скриптом, если оно есть. В противном случае возвращает пустую строку.
Чтобы дать скрипту глобальное имя, можно использовать ключевое слово `class_name` в GDScript и атрибут `[GlobalClass]` в C#.



```gdscript
class_name MyNode
extends Node
```




```csharp
using Godot;

[GlobalClass]
public partial class MyNode : Node
{
}
```

<a id="entry-16107fe1508f64"></a>

### `get_instance_base_type() → StringName`

Модификаторы `const`

Возвращает базовый тип скрипта.

<a id="entry-045fdb56336aa7"></a>

### `get_property_default_value(property: StringName) → Variant`

Возвращает значение по умолчанию указанного свойства.

<a id="entry-00c68fca4adf38"></a>

### `get_rpc_config() → Variant`

Модификаторы `const`

Возвращает [Dictionary](type-Dictionary.md), сопоставляющий имена методов с их конфигурацией RPC, определенной этим скриптом.

<a id="entry-f1b16bf667e848"></a>

### `get_script_constant_map() → Dictionary`

Возвращает словарь, содержащий имена констант и их значения.

<a id="entry-7a25d627aa39da"></a>

### `get_script_method_list() → Dictionary[]`

Возвращает список методов в этом [Script](type-Script.md).
**Примечание:** Словари, возвращаемые этим методом, отформатированы так же, как и возвращаемые `Object.get_method_list`.

<a id="entry-10b3cbf7511f0d"></a>

### `get_script_property_list() → Dictionary[]`

Возвращает список свойств в этом [Script](type-Script.md).
**Примечание:** Словари, возвращаемые этим методом, отформатированы так же, как и возвращаемые `Object.get_property_list`.

<a id="entry-ddfb216229d25d"></a>

### `get_script_signal_list() → Dictionary[]`

Возвращает список сигналов, определенных в этом [Script](type-Script.md).
**Примечание:** Словари, возвращаемые этим методом, имеют тот же формат, что и словари, возвращаемые `Object.get_signal_list`.

<a id="entry-85e231053c307a"></a>

### `has_script_method(method_name: StringName) → bool`

Модификаторы `const`

Возвращает `true`, если скрипт или базовый класс определяет метод с указанным именем.

<a id="entry-0c0c5745827523"></a>

### `has_script_signal(signal_name: StringName) → bool`

Модификаторы `const`

Возвращает `true`, если скрипт или базовый класс определяет сигнал с указанным именем.

<a id="entry-25a099d0cddf9d"></a>

### `has_source_code() → bool`

Модификаторы `const`

Возвращает `true`, если скрипт содержит непустой исходный код.
**Примечание:** Если у скрипта нет исходного кода, это не означает, что он недействителен или непригоден для использования. Например, [GDScript](type-GDScript.md), который был экспортирован с помощью бинарной токенизации, не имеет исходного кода, но все равно ведет себя так, как ожидалось, и может быть инстанцирован. Это можно проверить с помощью `can_instantiate`.

<a id="entry-d5717dde060f2d"></a>

### `instance_has(base_object: Object) → bool`

[script_language.h, строка 204](../source/core/04eb7057867050.html#f12)

Модификаторы `const`

Возвращает `true`, если `base_object` является экземпляром этого скрипта.

**deprecated** Сравните этот скрипт с `Object.get_script`.

<a id="entry-d7b868fe1be500"></a>

### `is_abstract() → bool`

Модификаторы `const`

Возвращает `true`, если скрипт является абстрактным. Абстрактный скрипт не имеет конструктора и не может быть создан.

<a id="entry-f7c48053f7383a"></a>

### `is_tool() → bool`

Модификаторы `const`

Возвращает `true`, если скрипт является скриптом инструмента. Скрипт инструмента может быть запущен в редакторе.

<a id="entry-e81ebc54772118"></a>

### `reload(keep_state: bool = false) → int`

Перечисление результата `Error`

Перезагружает реализацию класса скрипта. Возвращает код ошибки.

## Свойства

<a id="entry-fa3bf10b941bea"></a>

### `source_code`

Тип `String` · Запись `set_source_code` · Чтение `get_source_code`

Исходный код скрипта или пустая строка, если исходный код недоступен. Если установлено, реализация класса не перезагружается автоматически.

## Дополнительные методы в дампе Windows

<a id="entry-44d21b9fa73fac"></a>

### `get_source_code() → String`

Возвращает значение свойства `source_code`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ea34f0d63b709c"></a>

### `set_source_code(source: String) → void`

Записывает значение свойства `source_code`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [core/object/script_language.cpp](../source/core/9d0fc56e9287de.html)
- [core/object/script_language.h](../source/core/04eb7057867050.html)
