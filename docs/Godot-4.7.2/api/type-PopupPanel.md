# PopupPanel

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Popup](type-Popup.md) → [Window](type-Window.md) → [Viewport](type-Viewport.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PopupPanel.xml)

Всплывающее окно с фоном панели.

Всплывающее окно с настраиваемым фоном панели. Любые дочерние элементы управления, добавленные в этот узел, будут растянуты в соответствии с размером панели (аналогично тому, как работает [PanelContainer](type-PanelContainer.md)). Если вы создаете окна, см. [Window](type-Window.md).

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-17784d30d367f6"></a>

### `canvas_item_default_texture_filter`

Тип `int` · Запись `set_default_canvas_item_texture_filter` · Чтение `get_default_canvas_item_texture_filter` · Переопределяет `Viewport` · Перечисление `Viewport.DefaultCanvasItemTextureFilter` · По умолчанию `4`

Свойство унаследовано от [Viewport](type-Viewport.md). Здесь приведено значение для PopupPanel.

Режим фильтрации по умолчанию, используемый узлами [CanvasItem](type-CanvasItem.md) в этом окне просмотра.

<a id="entry-6844791f741f72"></a>

### `canvas_item_default_texture_repeat`

Тип `int` · Запись `set_default_canvas_item_texture_repeat` · Чтение `get_default_canvas_item_texture_repeat` · Переопределяет `Viewport` · Перечисление `Viewport.DefaultCanvasItemTextureRepeat` · По умолчанию `3`

Свойство унаследовано от [Viewport](type-Viewport.md). Здесь приведено значение для PopupPanel.

Режим повтора по умолчанию, используемый узлами [CanvasItem](type-CanvasItem.md) в этом окне просмотра.

<a id="entry-2c4ac7cf3de367"></a>

### `transparent`

Тип `bool` · Запись `set_flag` · Чтение `get_flag` · Переопределяет `Window` · По умолчанию `true`

Свойство унаследовано от [Window](type-Window.md). Здесь приведено значение для PopupPanel.

Если `true`, фон [Window](type-Window.md) может быть прозрачным. Лучше всего использовать это со встроенными окнами.
**Примечание:** Поддержка прозрачности реализована в Linux, macOS и Windows, но доступность может зависеть от драйвера графического процессора, диспетчера отображения и возможностей композитора.
**Примечание:** Это свойство не имеет эффекта, если `ProjectSettings.display/window/per_pixel_transparency/allowed` установлено в `false`.

<a id="entry-e9be177b2c655f"></a>

### `transparent_bg`

Тип `bool` · Запись `set_transparent_background` · Чтение `has_transparent_background` · Переопределяет `Viewport` · По умолчанию `true`

Свойство унаследовано от [Viewport](type-Viewport.md). Здесь приведено значение для PopupPanel.

Если `true`, то фон окна просмотра должен быть прозрачным.
**Примечание:** Из-за технических ограничений некоторые функции рендеринга отключаются, когда окно просмотра имеет прозрачный фон. В настоящее время это относится к отражениям в экранном пространстве, рассеиванию под поверхностью и глубине резкости (DOF).

## Элементы темы

<a id="entry-48355651c1e33d"></a>

### `panel`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) для фоновой панели.

## Реализация в исходниках

- [scene/gui/popup.cpp](../source/scene/4115cc50223dea.html)
