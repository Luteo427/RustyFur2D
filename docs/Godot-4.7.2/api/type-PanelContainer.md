# PanelContainer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Container](type-Container.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PanelContainer.xml)

Контейнер, который хранит свои дочерние элементы управления в области [StyleBox](type-StyleBox.md).

Контейнер, который хранит свои дочерние элементы управления в области [StyleBox](type-StyleBox.md). Полезно для придания элементам управления контура.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Using Containers](../manual/tutorials/ui/gui_containers.html)
- [2D Role Playing Game (RPG) Demo](https://godotengine.org/asset-library/asset/2729)

## Свойства

<a id="entry-ae32592b096a0c"></a>

### `mouse_filter`

Тип `int` · Запись `set_mouse_filter` · Чтение `get_mouse_filter` · Переопределяет `Control` · Перечисление `Control.MouseFilter` · По умолчанию `0`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для PanelContainer.

Определяет, какие элементы управления смогут получать события ввода с помощью кнопки мыши через `_gui_input` и сигналы `mouse_entered` и `mouse_exited`. Также определяет, как эти события должны распространяться. См. константы, чтобы узнать, что делает каждая из них. Используйте `get_mouse_filter_with_override`, чтобы определить, может ли элемент управления получать ввод с помощью мыши, поскольку `mouse_behavior_recursive` также влияет на него.

## Элементы темы

<a id="entry-48355651c1e33d"></a>

### `panel`

Категория темы `style` · Тип `StyleBox`

Стиль фона [PanelContainer](type-PanelContainer.md).

## Реализация в исходниках

- [scene/gui/panel_container.cpp](../source/scene/0d53670e5db556.html)
