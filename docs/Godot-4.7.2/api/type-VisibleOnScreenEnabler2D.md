# VisibleOnScreenEnabler2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisibleOnScreenNotifier2D](type-VisibleOnScreenNotifier2D.md) → [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/VisibleOnScreenEnabler2D.xml)

Прямоугольная область двумерного пространства, которая, будучи видимой на экране, активирует целевой узел.

[VisibleOnScreenEnabler2D](type-VisibleOnScreenEnabler2D.md) содержит прямоугольную область 2D-пространства и целевой узел. Целевой узел будет автоматически включен (через свойство `Node.process_mode`), когда любая часть этой области станет видимой на экране, и автоматически отключен в противном случае. Это можно использовать, например, для активации врагов только при приближении к ним игрока.
См. [VisibleOnScreenNotifier2D](type-VisibleOnScreenNotifier2D.md), если вы хотите получать уведомления только тогда, когда область видна на экране.
**Примечание:** [VisibleOnScreenEnabler2D](type-VisibleOnScreenEnabler2D.md) использует код отбраковки рендеринга, чтобы определить, видна ли она на экране, поэтому он не будет работать, если `CanvasItem.visible` не установлен в `true`.

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-a72e4a09258929"></a>

### `enable_mode`

Тип `int` · Запись `set_enable_mode` · Чтение `get_enable_mode` · Перечисление `VisibleOnScreenEnabler2D.EnableMode` · По умолчанию `0`

Определяет, как включается целевой узел. Соответствует `Node.ProcessMode`. Когда узел отключен, он всегда использует `Node.PROCESS_MODE_DISABLED`.

<a id="entry-34b17f4e7312c5"></a>

### `enable_node_path`

Тип `NodePath` · Запись `set_enable_node_path` · Чтение `get_enable_node_path` · По умолчанию `NodePath("..")`

Путь к целевому узлу относительно [VisibleOnScreenEnabler2D](type-VisibleOnScreenEnabler2D.md). Целевой узел кэшируется; он назначается только при установке этого свойства (если [VisibleOnScreenEnabler2D](type-VisibleOnScreenEnabler2D.md) находится внутри дерева сцены) и каждый раз, когда [VisibleOnScreenEnabler2D](type-VisibleOnScreenEnabler2D.md) входит в дерево сцены. Если путь пустой, ни один узел не будет затронут. Если путь недействителен, генерируется ошибка.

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

<a id="entry-d92a177a6d535d"></a>

### `set_enable_mode(mode: enum::VisibleOnScreenEnabler2D.EnableMode) → void`

[visible_on_screen_notifier_2d.cpp, строка 162](../source/scene/5e78685505597d.html#f17)

Записывает значение свойства `enable_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c491c5a125a854"></a>

### `get_enable_mode() → enum::VisibleOnScreenEnabler2D.EnableMode`

[visible_on_screen_notifier_2d.cpp, строка 168](../source/scene/5e78685505597d.html#f18)

Возвращает значение свойства `enable_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cdfa3579eda5c4"></a>

### `set_enable_node_path(path: NodePath) → void`

[visible_on_screen_notifier_2d.cpp, строка 172](../source/scene/5e78685505597d.html#f19)

Записывает значение свойства `enable_node_path`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-43d5056f00dfef"></a>

### `get_enable_node_path() → NodePath`

[visible_on_screen_notifier_2d.cpp, строка 190](../source/scene/5e78685505597d.html#f20)

Возвращает значение свойства `enable_node_path`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [scene/2d/visible_on_screen_notifier_2d.cpp](../source/scene/5e78685505597d.html)
