# ScriptExtension

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Script](type-Script.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ScriptExtension.xml)

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-f473b52c006a42"></a>

### `_can_instantiate() → bool`

Модификаторы `virtual required const`

Обработчик операции `Script.can_instantiate`. Контракт базового метода приведён ниже.

Возвращает `true`, если скрипт может быть создан.

<a id="entry-2f0faa4b824646"></a>

### `_editor_can_reload_from_file() → bool`

Модификаторы `virtual required`

Виртуальная точка входа для реализации интерфейса Script. При запросе операции `editor_can_reload_from_file` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-0a8d5e35d8d93f"></a>

### `_get_base_script() → Script`

Модификаторы `virtual required const`

Обработчик операции `Script.get_base_script`. Контракт базового метода приведён ниже.

Возвращает скрипт, напрямую унаследованный данным скриптом.

<a id="entry-09b6a1deb60f1f"></a>

### `_get_class_icon_path() → String`

Модификаторы `virtual const`

Виртуальная точка входа для реализации интерфейса Script. При запросе операции `get_class_icon_path` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-4606674677ba34"></a>

### `_get_constants() → Dictionary`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса Script. При запросе операции `get_constants` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-2f11d9485a0f1e"></a>

### `_get_doc_class_name() → StringName`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса Script. При запросе операции `get_doc_class_name` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-98df8f378abb76"></a>

### `_get_documentation() → Dictionary[]`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса Script. При запросе операции `get_documentation` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-3e69de22a80857"></a>

### `_get_global_name() → StringName`

Модификаторы `virtual required const`

Обработчик операции `Script.get_global_name`. Контракт базового метода приведён ниже.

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

<a id="entry-43d177b518e94b"></a>

### `_get_instance_base_type() → StringName`

Модификаторы `virtual required const`

Обработчик операции `Script.get_instance_base_type`. Контракт базового метода приведён ниже.

Возвращает базовый тип скрипта.

<a id="entry-446ed6d83fac0b"></a>

### `_get_language() → ScriptLanguage`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса Script. При запросе операции `get_language` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-4c7c0a9b5508bf"></a>

### `_get_member_line(member: StringName) → int`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса Script. При запросе операции `get_member_line` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-b7e43bfd8d34a0"></a>

### `_get_members() → StringName[]`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса Script. При запросе операции `get_members` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-6c2f26e2c7b419"></a>

### `_get_method_info(method: StringName) → Dictionary`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса Script. При запросе операции `get_method_info` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-d1fd8221607053"></a>

### `_get_property_default_value(property: StringName) → Variant`

Модификаторы `virtual required const`

Обработчик операции `Script.get_property_default_value`. Контракт базового метода приведён ниже.

Возвращает значение по умолчанию указанного свойства.

<a id="entry-d1b21366dcf61b"></a>

### `_get_rpc_config() → Variant`

Модификаторы `virtual required const`

Обработчик операции `Script.get_rpc_config`. Контракт базового метода приведён ниже.

Возвращает [Dictionary](type-Dictionary.md), сопоставляющий имена методов с их конфигурацией RPC, определенной этим скриптом.

<a id="entry-baebe8dc70a89a"></a>

### `_get_script_method_argument_count(method: StringName) → Variant`

Модификаторы `virtual const`

Возвращает ожидаемое количество аргументов для указанного `method` или `null`, если его невозможно определить (что затем вернет поведение по умолчанию).

<a id="entry-d6d2d81d94dcd8"></a>

### `_get_script_method_list() → Dictionary[]`

Модификаторы `virtual required const`

Обработчик операции `Script.get_script_method_list`. Контракт базового метода приведён ниже.

Возвращает список методов в этом [Script](type-Script.md).
**Примечание:** Словари, возвращаемые этим методом, отформатированы так же, как и возвращаемые `Object.get_method_list`.

<a id="entry-85fc2ca313ed1b"></a>

### `_get_script_property_list() → Dictionary[]`

Модификаторы `virtual required const`

Обработчик операции `Script.get_script_property_list`. Контракт базового метода приведён ниже.

Возвращает список свойств в этом [Script](type-Script.md).
**Примечание:** Словари, возвращаемые этим методом, отформатированы так же, как и возвращаемые `Object.get_property_list`.

<a id="entry-d186bf528f7747"></a>

### `_get_script_signal_list() → Dictionary[]`

Модификаторы `virtual required const`

Обработчик операции `Script.get_script_signal_list`. Контракт базового метода приведён ниже.

Возвращает список сигналов, определенных в этом [Script](type-Script.md).
**Примечание:** Словари, возвращаемые этим методом, имеют тот же формат, что и словари, возвращаемые `Object.get_signal_list`.

<a id="entry-c5b425aa4c019c"></a>

### `_get_source_code() → String`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса Script. При запросе операции `get_source_code` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-02feb104c6f105"></a>

### `_has_method(method: StringName) → bool`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса Script. При запросе операции `has_method` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-d299a75220adb9"></a>

### `_has_property_default_value(property: StringName) → bool`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса Script. При запросе операции `has_property_default_value` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-fa4c4b264eb055"></a>

### `_has_script_signal(signal: StringName) → bool`

Модификаторы `virtual required const`

Обработчик операции `Script.has_script_signal`. Контракт базового метода приведён ниже.

Возвращает `true`, если скрипт или базовый класс определяет сигнал с указанным именем.

<a id="entry-277dcc5ae13a05"></a>

### `_has_source_code() → bool`

Модификаторы `virtual required const`

Обработчик операции `Script.has_source_code`. Контракт базового метода приведён ниже.

Возвращает `true`, если скрипт содержит непустой исходный код.
**Примечание:** Если у скрипта нет исходного кода, это не означает, что он недействителен или непригоден для использования. Например, [GDScript](type-GDScript.md), который был экспортирован с помощью бинарной токенизации, не имеет исходного кода, но все равно ведет себя так, как ожидалось, и может быть инстанцирован. Это можно проверить с помощью `can_instantiate`.

<a id="entry-1ebfb97d4de3b5"></a>

### `_has_static_method(method: StringName) → bool`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса Script. При запросе операции `has_static_method` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-54731a20aa62fe"></a>

### `_inherits_script(script: Script) → bool`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса Script. При запросе операции `inherits_script` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-85227caabb22b5"></a>

### `_instance_create(for_object: Object) → void*`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса Script. При запросе операции `instance_create` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-a84a3751604f9d"></a>

### `_instance_has(object: Object) → bool`

Модификаторы `virtual const`

Обработчик операции `Script.instance_has`. Контракт базового метода приведён ниже.

Возвращает `true`, если `base_object` является экземпляром этого скрипта.

**deprecated** Сравните этот скрипт с `Object.get_script`.

**deprecated** Этот метод не вызывается движком.

<a id="entry-c4c31dcfa84058"></a>

### `_is_abstract() → bool`

Модификаторы `virtual const`

Возвращает `true`, если скрипт является абстрактным. Абстрактные скрипты не могут быть созданы напрямую, вместо этого другие скрипты должны наследовать их. Абстрактные скрипты будут либо невыбираемыми, либо скрытыми в диалоговом окне «Создать новый узел» (невыбираемыми, если есть неабстрактные классы, наследующие его, в противном случае скрытыми).

<a id="entry-724ced17980e37"></a>

### `_is_placeholder_fallback_enabled() → bool`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса Script. При запросе операции `is_placeholder_fallback_enabled` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-d10b4704cac5df"></a>

### `_is_tool() → bool`

Модификаторы `virtual required const`

Обработчик операции `Script.is_tool`. Контракт базового метода приведён ниже.

Возвращает `true`, если скрипт является скриптом инструмента. Скрипт инструмента может быть запущен в редакторе.

<a id="entry-e66e475edd537e"></a>

### `_is_valid() → bool`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса Script. При запросе операции `is_valid` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-4dd4aa9a27f531"></a>

### `_placeholder_erased(placeholder: void*) → void`

Модификаторы `virtual`

Виртуальная точка входа для реализации интерфейса Script. При запросе операции `placeholder_erased` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-918d3eea82d2fc"></a>

### `_placeholder_instance_create(for_object: Object) → void*`

Модификаторы `virtual required const`

Виртуальная точка входа для реализации интерфейса Script. При запросе операции `placeholder_instance_create` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-ab884742f6cf26"></a>

### `_reload(keep_state: bool) → int`

Модификаторы `virtual required`

Перечисление результата `Error`

Обработчик операции `Script.reload`. Контракт базового метода приведён ниже.

Перезагружает реализацию класса скрипта. Возвращает код ошибки.

<a id="entry-dc71a75f3aed32"></a>

### `_set_source_code(code: String) → void`

Модификаторы `virtual required`

Виртуальная точка входа для реализации интерфейса Script. При запросе операции `set_source_code` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

<a id="entry-c99d6f948c6b5f"></a>

### `_update_exports() → void`

Модификаторы `virtual required`

Виртуальная точка входа для реализации интерфейса Script. При запросе операции `update_exports` движок передаёт реализации перечисленные аргументы и использует результат указанного типа.

## Реализация в исходниках

- [core/object/script_language_extension.cpp](../source/core/639ad4e286013c.html)
- [core/object/script_language_extension.h](../source/core/a74ec478ddbff4.html)
