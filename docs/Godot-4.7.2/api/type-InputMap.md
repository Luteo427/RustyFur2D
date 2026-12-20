# InputMap

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/InputMap.xml)

Синглтон, управляющий всеми [InputEventAction](type-InputEventAction.md)-ами.

Управляет всеми [InputEventAction](type-InputEventAction.md), которые можно создать/изменить из меню настроек проекта **Проект > Настройки проекта > Карта входных данных** или в коде с помощью `add_action` и `action_add_event`. См. `Node._input`.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Using InputEvent: InputMap](../manual/tutorials/inputs/inputevent.html#inputmap)

## Методы

<a id="entry-5679d7a7d8339b"></a>

### `action_add_event(action: StringName, event: InputEvent) → void`

[input_map.cpp, строка 202](../source/core/ac8ed082da0b03.html#f11)

Добавляет [InputEvent](type-InputEvent.md) к действию. Это [InputEvent](type-InputEvent.md) вызовет действие.

<a id="entry-4ff554543087c7"></a>

### `action_erase_event(action: StringName, event: InputEvent) → void`

[input_map.cpp, строка 234](../source/core/ac8ed082da0b03.html#f13)

Удаляет [InputEvent](type-InputEvent.md) из действия.

<a id="entry-c2aa6e06c00772"></a>

### `action_erase_events(action: StringName) → void`

[input_map.cpp, строка 248](../source/core/ac8ed082da0b03.html#f14)

Удаляет все события из действия.

<a id="entry-cbf861a84ab69d"></a>

### `action_get_deadzone(action: StringName) → float`

[input_map.cpp, строка 190](../source/core/ac8ed082da0b03.html#f9)

Возвращает значение мертвой зоны для действия.

<a id="entry-219d2ddfc3c7ab"></a>

### `action_get_events(action: StringName) → InputEvent[]`

[input_map.cpp, строка 270](../source/core/ac8ed082da0b03.html#f16)

Возвращает массив [InputEvent](type-InputEvent.md), связанных с заданным действием.
**Примечание:** При использовании в редакторе (например, скрипте инструмента или [EditorPlugin](type-EditorPlugin.md)) этот метод вернет события для действия редактора. Если вы хотите получить доступ к привязкам ввода вашего проекта из редактора, прочитайте настройки `input/*` из [ProjectSettings](type-ProjectSettings.md).

<a id="entry-bfbac903a80242"></a>

### `action_has_event(action: StringName, event: InputEvent) → bool`

[input_map.cpp, строка 228](../source/core/ac8ed082da0b03.html#f12)

Возвращает `true`, если с действием связан заданный [InputEvent](type-InputEvent.md).

<a id="entry-4268d7b78007cc"></a>

### `action_set_deadzone(action: StringName, deadzone: float) → void`

[input_map.cpp, строка 196](../source/core/ac8ed082da0b03.html#f10)

Устанавливает значение мертвой зоны для действия.

<a id="entry-85db367b30525e"></a>

### `add_action(action: StringName, deadzone: float = 0.2) → void`

[input_map.cpp, строка 118](../source/core/ac8ed082da0b03.html#f3)

Добавляет пустое действие в [InputMap](type-InputMap.md) с настраиваемым `deadzone`.
Затем к этому действию можно добавить [InputEvent](type-InputEvent.md) с помощью `action_add_event`.

<a id="entry-24e4ea37099e04"></a>

### `erase_action(action: StringName) → void`

[input_map.cpp, строка 127](../source/core/ac8ed082da0b03.html#f4)

Удаляет действие из [InputMap](type-InputMap.md).

<a id="entry-2b54d5395f4fab"></a>

### `event_is_action(event: InputEvent, action: StringName, exact_match: bool = false) → bool`

[input_map.cpp, строка 279](../source/core/ac8ed082da0b03.html#f17)

Модификаторы `const`

Возвращает `true`, если заданное событие является частью существующего действия. Этот метод игнорирует модификаторы клавиатуры, если заданный [InputEvent](type-InputEvent.md) не нажат (для правильного определения отпускания). См. `action_has_event`, если вам не нужно такое поведение.
Если `exact_match` равен `false`, он игнорирует дополнительные модификаторы ввода для событий [InputEventKey](type-InputEventKey.md) и [InputEventMouseButton](type-InputEventMouseButton.md), а также направление для событий [InputEventJoypadMotion](type-InputEventJoypadMotion.md).

<a id="entry-ce4dff049d4fc7"></a>

### `get_action_description(action: StringName) → String`

[input_map.cpp, строка 171](../source/core/ac8ed082da0b03.html#f8)

Модификаторы `const`

Возвращает понятное человеку описание указанного действия.

<a id="entry-b25356c97bdb1f"></a>

### `get_actions() → StringName[]`

[input_map.cpp, строка 133](../source/core/ac8ed082da0b03.html#f5)

Возвращает массив всех действий в [InputMap](type-InputMap.md).

<a id="entry-55931264c66397"></a>

### `has_action(action: StringName) → bool`

[input_map.cpp, строка 167](../source/core/ac8ed082da0b03.html#f7)

Модификаторы `const`

Возвращает `true`, если [InputMap](type-InputMap.md) имеет зарегистрированное действие с указанным именем.

<a id="entry-62302bf3998f40"></a>

### `load_from_project_settings() → void`

[input_map.cpp, строка 325](../source/core/ac8ed082da0b03.html#f21)

Очищает все [InputEventAction](type-InputEventAction.md) в [InputMap](type-InputMap.md) и загружает их заново из [ProjectSettings](type-ProjectSettings.md).

## Сигналы

<a id="entry-7f39685f61a06a"></a>

### `project_settings_loaded()`

Генерируется при загрузке [InputMap](type-InputMap.md) в [ProjectSettings](type-ProjectSettings.md).

## Реализация в исходниках

- [core/input/input_map.compat.inc](../source/core/981cecb35ed0e6.html)
- [core/input/input_map.cpp](../source/core/ac8ed082da0b03.html)
- [core/input/input_map.h](../source/core/a05ad520503e90.html)
