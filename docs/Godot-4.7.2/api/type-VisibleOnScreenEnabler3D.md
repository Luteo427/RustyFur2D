# VisibleOnScreenEnabler3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisibleOnScreenNotifier3D](type-VisibleOnScreenNotifier3D.md) → [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/VisibleOnScreenEnabler3D.xml)

Область трехмерного пространства в форме коробки, которая, будучи видимой на экране, активирует целевой узел.

[VisibleOnScreenEnabler3D](type-VisibleOnScreenEnabler3D.md) содержит область в форме коробки трехмерного пространства и целевой узел. Целевой узел будет автоматически включен (через свойство `Node.process_mode`), когда любая часть этой области станет видимой на экране, и автоматически отключен в противном случае. Это можно использовать, например, для активации врагов только при приближении к ним игрока.
См. [VisibleOnScreenNotifier3D](type-VisibleOnScreenNotifier3D.md), если вы хотите получать уведомления только тогда, когда область видна на экране.
**Примечание:** [VisibleOnScreenEnabler3D](type-VisibleOnScreenEnabler3D.md) использует приблизительную эвристику, которая не учитывает стены и другие преграды, если только не используется отбраковка преград. Он также не будет работать, если `Node3D.visible` не установлен в `true`.

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-a72e4a09258929"></a>

### `enable_mode`

Тип `int` · Запись `set_enable_mode` · Чтение `get_enable_mode` · Перечисление `VisibleOnScreenEnabler3D.EnableMode` · По умолчанию `0`

Определяет, как включается целевой узел. Соответствует `Node.ProcessMode`. Когда узел отключен, он всегда использует `Node.PROCESS_MODE_DISABLED`.

<a id="entry-34b17f4e7312c5"></a>

### `enable_node_path`

Тип `NodePath` · Запись `set_enable_node_path` · Чтение `get_enable_node_path` · По умолчанию `NodePath("..")`

Путь к целевому узлу относительно [VisibleOnScreenEnabler3D](type-VisibleOnScreenEnabler3D.md). Целевой узел кэшируется; он назначается только при установке этого свойства (если [VisibleOnScreenEnabler3D](type-VisibleOnScreenEnabler3D.md) находится внутри дерева сцены) и каждый раз, когда [VisibleOnScreenEnabler3D](type-VisibleOnScreenEnabler3D.md) входит в дерево сцены. Если путь пустой, ни один узел не будет затронут. Если путь недействителен, генерируется ошибка.

## Константы и перечисления

<a id="entry-4ab2e2f38feeed"></a>

### `ENABLE_MODE_INHERIT`

Значение `0` · Перечисление `EnableMode`

Соответствует `Node.PROCESS_MODE_INHERIT`.

<a id="entry-1abbbdb262ed68"></a>

### `ENABLE_MODE_ALWAYS`

Значение `1` · Перечисление `EnableMode`

Соответствует `Node.PROCESS_MODE_ALWAYS`.

<a id="entry-40042e40a2711c"></a>

### `ENABLE_MODE_WHEN_PAUSED`

Значение `2` · Перечисление `EnableMode`

Соответствует `Node.PROCESS_MODE_WHEN_PAUSED`.

## Дополнительные методы в дампе Windows

<a id="entry-318df822a59dfa"></a>

### `set_enable_mode(mode: enum::VisibleOnScreenEnabler3D.EnableMode) → void`

[visible_on_screen_notifier_3d.cpp, строка 119](../source/scene/8f3cd86942e973.html#f11)

Записывает значение свойства `enable_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-254827557986f4"></a>

### `get_enable_mode() → enum::VisibleOnScreenEnabler3D.EnableMode`

[visible_on_screen_notifier_3d.cpp, строка 125](../source/scene/8f3cd86942e973.html#f12)

Возвращает значение свойства `enable_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cdfa3579eda5c4"></a>

### `set_enable_node_path(path: NodePath) → void`

[visible_on_screen_notifier_3d.cpp, строка 129](../source/scene/8f3cd86942e973.html#f13)

Записывает значение свойства `enable_node_path`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-43d5056f00dfef"></a>

### `get_enable_node_path() → NodePath`

[visible_on_screen_notifier_3d.cpp, строка 147](../source/scene/8f3cd86942e973.html#f14)

Возвращает значение свойства `enable_node_path`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [scene/3d/visible_on_screen_notifier_3d.cpp](../source/scene/8f3cd86942e973.html)
