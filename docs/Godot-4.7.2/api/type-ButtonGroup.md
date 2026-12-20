# ButtonGroup

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ButtonGroup.xml)

Группа кнопок, не позволяющая нажимать более одной кнопки одновременно.

Группа кнопок, производных от [BaseButton](type-BaseButton.md). Кнопки в [ButtonGroup](type-ButtonGroup.md) рассматриваются как радиокнопки: одновременно можно нажать не более одной кнопки. Некоторые типы кнопок (например, [CheckBox](type-CheckBox.md)) могут иметь особый вид в этом состоянии.
Каждый член [ButtonGroup](type-ButtonGroup.md) должен иметь `BaseButton.toggle_mode`, установленный на `true`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-fe1527dc8dde13"></a>

### `get_buttons() → BaseButton[]`

[base_button.cpp, строка 649](../source/scene/019e9a782fb47f.html#f41)

Возвращает [Array](type-Array.md) [Button](type-Button.md)-ок, у которых это значение равно [ButtonGroup](type-ButtonGroup.md) (см. `BaseButton.button_group`).

<a id="entry-1cefc9e6edb7fb"></a>

### `get_pressed_button() → BaseButton`

[base_button.cpp, строка 664](../source/scene/019e9a782fb47f.html#f43)

Возвращает текущую нажатую кнопку.

## Свойства

<a id="entry-cd8d301bef116f"></a>

### `allow_unpress`

Тип `bool` · Запись `set_allow_unpress` · Чтение `is_allow_unpress` · По умолчанию `false`

Если `true`, можно отжать все кнопки в этой [ButtonGroup](type-ButtonGroup.md).

<a id="entry-ecdfbb0de29ed2"></a>

### `resource_local_to_scene`

Тип `bool` · Запись `set_local_to_scene` · Чтение `is_local_to_scene` · Переопределяет `Resource` · По умолчанию `true`

Свойство унаследовано от [Resource](type-Resource.md). Здесь приведено значение для ButtonGroup.

Если `true`, ресурс дублируется для каждого экземпляра всех сцен, использующих его. Во время выполнения ресурс может быть изменен в одной сцене, не влияя на другие экземпляры (см. `PackedScene.instantiate`).
**Примечание:** Изменение этого свойства во время выполнения не влияет на уже созданные дублирующие ресурсы.

## Сигналы

<a id="entry-7bd34d52d4c1d7"></a>

### `pressed(button: BaseButton)`

Издается при нажатии одной из кнопок группы.

## Дополнительные методы в дампе Windows

<a id="entry-54597272e7121a"></a>

### `set_allow_unpress(enabled: bool) → void`

[base_button.cpp, строка 674](../source/scene/019e9a782fb47f.html#f44)

Записывает значение свойства `allow_unpress`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7efbf30203a348"></a>

### `is_allow_unpress() → bool`

[base_button.cpp, строка 677](../source/scene/019e9a782fb47f.html#f45)

Возвращает значение свойства `allow_unpress`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [scene/gui/base_button.cpp](../source/scene/019e9a782fb47f.html)
