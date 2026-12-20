# EditorDock

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [MarginContainer](type-MarginContainer.md) → [Container](type-Container.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorDock.xml)

Встраиваемый контейнер для редактора.

EditorDock — это узел [Container](type-Container.md), который можно закрепить в одном из слотов док-панели редактора. Док-панели добавляются плагинами, чтобы предоставить место для элементов управления, связанных с [EditorPlugin](type-EditorPlugin.md). Редактор поставляется с несколькими встроенными док-панелями, такими как док-панель сцены, док-панель файловой системы и т. д.
Вы можете добавить док-панель, используя `EditorPlugin.add_dock`. Док-панель можно настроить, изменив её свойства.


```
@tool
extends EditorPlugin

# Ссылка на док
var dock

# Инициализация плагина.
func _enter_tree():
	dock = EditorDock.new()
	dock.title = "My Dock"
	dock.dock_icon = preload("./dock_icon.png")
	dock.default_slot = EditorDock.DOCK_SLOT_RIGHT_UL
	var dock_content = preload("./dock_content.tscn").instantiate()
	dock.add_child(dock_content)
	add_dock(dock)

# Очистка плагинов.
func _exit_tree():
	remove_dock(dock)
	dock.queue_free()
	dock = null
```

**experimental** 

editor · Создание экземпляра через ClassDB доступно

## Руководства

- [Making plugins](../manual/tutorials/plugins/editor/making_plugins.html)

## Методы

<a id="entry-550d16ef9851ad"></a>

### `_load_layout_from_config(config: ConfigFile, section: String) → void`

Модификаторы `virtual`

Реализуйте этот метод для обработки загрузки макета этой панели Dock. Он эквивалентен методу `EditorPlugin._set_window_layout`. `section` — это уникальный раздел, основанный на `layout_key`.

<a id="entry-970b1f8334de82"></a>

### `_save_layout_to_config(config: ConfigFile, section: String) → void`

Модификаторы `virtual const`

Реализуйте этот метод для сохранения расположения элементов в доке. Он эквивалентен методу [EditorPlugin._get_window_layout]. `section` — это уникальный раздел, основанный на `layout_key`.

<a id="entry-d77e291e52aca5"></a>

### `_update_layout(layout: int) → void`

Модификаторы `virtual`

Реализуйте этот метод для обработки переключения макета для этой панели DockLayout. `layout` — одна из констант `DockLayout`.


```
func _update_layout(layout):
	box_container.vertical = (layout == DOCK_LAYOUT_VERTICAL)
```

<a id="entry-fe80cff670de5a"></a>

### `close() → void`

[editor_dock.cpp, строка 165](../source/editor/c4a74b2e8955ed.html#f8)

Закрывает панель Dock, скрывая соответствующую вкладку.

<a id="entry-b5b77dc289d509"></a>

### `make_visible() → void`

[editor_dock.cpp, строка 157](../source/editor/c4a74b2e8955ed.html#f6)

Фокусирует вкладку (или окно, если оно плавающее) док-панели. Если док-панель была закрыта, она откроется. Если это нижняя док-панель, делает видимой нижнюю панель.

<a id="entry-eeea510ab96a45"></a>

### `open() → void`

[editor_dock.cpp, строка 151](../source/editor/c4a74b2e8955ed.html#f5)

Открывает док-панель. Она появится в последнем использованном слоте док-панели. Если у док-панели нет слота по умолчанию, она будет открыта в плавающем режиме.
**Примечание:** Этот метод не фокусирует док-панель. Если вы хотите открыть и сфокусировать док-панель, используйте `make_visible`.

## Свойства

<a id="entry-88c776102279d9"></a>

### `accessibility_region`

Тип `bool` · Запись `set_accessibility_region` · Чтение `is_accessibility_region` · Переопределяет `Container` · По умолчанию `true`

Свойство унаследовано от [Container](type-Container.md). Здесь приведено значение для EditorDock.

Если `true`, этот контейнер помечается как область для обеспечения доступности. Используйте `Control.accessibility_name`, чтобы присвоить области описательное имя. Программы чтения с экрана могут перемещаться между областями с помощью навигации по ориентирам.

<a id="entry-c7366ff06fa23e"></a>

### `available_layouts`

Тип `int` · Запись `set_available_layouts` · Чтение `get_available_layouts` · Перечисление `EditorDock.DockLayout` · Битовая маска `true` · По умолчанию `5`

Доступные варианты расположения элементов для этой панели Dock представлены в виде битовой маски. По умолчанию панель Dock поддерживает вертикальное и плавающее расположение элементов.

<a id="entry-5c7dcad0691431"></a>

### `closable`

Тип `bool` · Запись `set_closable` · Чтение `is_closable` · По умолчанию `false`

Если `true`, панель Dock можно закрыть с помощью кнопки «Закрыть» во всплывающем окне. Панели Dock с включенной опцией `global` всегда можно закрыть.

<a id="entry-bfe2f4f439ef65"></a>

### `default_slot`

Тип `int` · Запись `set_default_slot` · Чтение `get_default_slot` · Перечисление `EditorDock.DockSlot` · По умолчанию `-1`

Слот док-панели по умолчанию, используемый при добавлении док-панели с помощью `EditorPlugin.add_dock`.
После добавления док-панели её можно переместить в другой слот, и редактор автоматически запомнит её положение между сессиями. Если вы удалите и снова добавите док-панель, её положение будет сброшено до значения по умолчанию.

<a id="entry-d6067cbb17160f"></a>

### `dock_icon`

Тип `Texture2D` · Запись `set_dock_icon` · Чтение `get_dock_icon`

Иконка для панели Dock в виде текстуры. Если указано, она переопределит `icon_name`.

<a id="entry-f00b40fd7d60da"></a>

### `dock_shortcut`

Тип `Shortcut` · Запись `set_dock_shortcut` · Чтение `get_dock_shortcut`

Быстрая клавиша для открытия док-станции.

<a id="entry-83a82f51ae37ce"></a>

### `force_show_icon`

Тип `bool` · Запись `set_force_show_icon` · Чтение `get_force_show_icon` · По умолчанию `false`

Если `true`, то на панели Dock всегда будет отображаться значок, независимо от `EditorSettings.interface/editor/docks/dock_tab_style` или `EditorSettings.interface/editor/docks/bottom_dock_tab_style`.

<a id="entry-cc8e20ca8df162"></a>

### `global`

Тип `bool` · Запись `set_global` · Чтение `is_global` · По умолчанию `true`

Если `true`, панель отображается в меню **Редактор > Панели редактора** и может быть закрыта. Панели, не являющиеся глобальными, также могут быть закрыты с помощью `close` или когда `closable` имеет значение `true`.

<a id="entry-78f35a0ac7c426"></a>

### `icon_name`

Тип `StringName` · Запись `set_icon_name` · Чтение `get_icon_name` · По умолчанию `&""`

Значок для панели Dock, название которого взято из типа темы `EditorIcons` в теме редактора. Список доступных значков можно найти [здесь](https://godot-editor-icons.github.io/).

<a id="entry-d434881902bf1f"></a>

### `layout_key`

Тип `String` · Запись `set_layout_key` · Чтение `get_layout_key` · По умолчанию `""`

Ключ, представляющий эту панель в файле макета редактора. Если поле пустое, будет использоваться отображаемое имя панели.

<a id="entry-bec99cf984c07b"></a>

### `title`

Тип `String` · Запись `set_title` · Чтение `get_title` · По умолчанию `""`

Заголовок вкладки панели Dock. Если поле пустое, будет использовано имя `Node.name` панели Dock. Если имя генерируется автоматически (содержит `@`), вместо него будет использовано имя первого дочернего элемента.

<a id="entry-e372efefb6b077"></a>

### `title_color`

Тип `Color` · Запись `set_title_color` · Чтение `get_title_color` · По умолчанию `Color(0, 0, 0, 0)`

Цвет заголовка вкладки в доке. Если его прозрачность равна `0.0`, будет использоваться цвет шрифта по умолчанию.

<a id="entry-63ef96043342f7"></a>

### `transient`

Тип `bool` · Запись `set_transient` · Чтение `is_transient` · По умолчанию `false`

Если `true`, панель Dock не открывается и не закрывается автоматически при загрузке макета редактора, а только перемещается. Её также нельзя открыть с помощью сочетания клавиш. Это относится к панелям Dock, которые открываются и закрываются в определённых случаях, например, при выборе узла [TileMap](type-TileMap.md) или [AnimationTree](type-AnimationTree.md).

## Сигналы

<a id="entry-d51f1acd2a8758"></a>

### `closed()`

Событие возникает при закрытии панели Dock с помощью кнопки «Закрыть» во всплывающем окне контекста, до того, как панель будет удалена из родительского элемента. См. `closable`.

<a id="entry-a3bed04daedb33"></a>

### `opened()`

Вызывается при открытии панели Dock через меню «Редактор > Панели редактора», до того, как она станет видимой.

## Константы и перечисления

<a id="entry-e2b0060c72119a"></a>

### `DOCK_LAYOUT_VERTICAL`

Значение `1` · Перечисление `DockLayout` · Битовая маска `true`

Позволяет размещать панель Dock в вертикальных слотах Dock по обеим сторонам редактора.

<a id="entry-4d9ce705894c8f"></a>

### `DOCK_LAYOUT_HORIZONTAL`

Значение `2` · Перечисление `DockLayout` · Битовая маска `true`

Позволяет расположить док-станцию в горизонтальные слоты внизу.

<a id="entry-147a0d9e4215bd"></a>

### `DOCK_LAYOUT_FLOATING`

Значение `4` · Перечисление `DockLayout` · Битовая маска `true`

Позволяет сделать док-станцию плавающей (открывается как отдельное окно).

<a id="entry-cb00e70a5b5dd3"></a>

### `DOCK_LAYOUT_ALL`

Значение `7` · Перечисление `DockLayout` · Битовая маска `true`

Позволяет разместить док-станцию во всех доступных слотах.

<a id="entry-f2bc1ad330282d"></a>

### `DOCK_SLOT_NONE`

Значение `-1` · Перечисление `DockSlot`

Док-панель закрыта.

<a id="entry-5c6ca3988bba40"></a>

### `DOCK_SLOT_LEFT_UL`

Значение `0` · Перечисление `DockSlot`

Слот для док-станции, левая сторона, вверху слева (в макете по умолчанию пуст).

<a id="entry-8ac822c05a0c99"></a>

### `DOCK_SLOT_LEFT_BL`

Значение `1` · Перечисление `DockSlot`

Слот для док-станции, левая сторона, внизу слева (в макете по умолчанию пуст).

<a id="entry-9e3cf2ec68ac40"></a>

### `DOCK_SLOT_LEFT_UR`

Значение `2` · Перечисление `DockSlot`

Слот док-станции, левая сторона, вверху справа (в макете по умолчанию включены док-станции «Сцена» и «Импорт»).

<a id="entry-4466843ec57189"></a>

### `DOCK_SLOT_LEFT_BR`

Значение `3` · Перечисление `DockSlot`

Док-слот, слева, внизу справа (в стандартной конфигурации включает док-станции файловой системы и истории).

<a id="entry-e3f0167192bae0"></a>

### `DOCK_SLOT_RIGHT_UL`

Значение `4` · Перечисление `DockSlot`

Док-слот, справа, в верхнем левом углу (в стандартной компоновке включает в себя док-станции «Инспектор», «Сигнал» и «Группа»).

<a id="entry-685da7559e1aee"></a>

### `DOCK_SLOT_RIGHT_BL`

Значение `5` · Перечисление `DockSlot`

Слот для док-станции, правая сторона, левый нижний угол (в макете по умолчанию пуст).

<a id="entry-d374bd79f8481c"></a>

### `DOCK_SLOT_RIGHT_UR`

Значение `6` · Перечисление `DockSlot`

Слот для док-станции, правая сторона, вверху справа (пустой в макете по умолчанию).

<a id="entry-54896f42b38610"></a>

### `DOCK_SLOT_RIGHT_BR`

Значение `7` · Перечисление `DockSlot`

Слот для док-станции, справа, внизу справа (в макете по умолчанию пуст).

<a id="entry-ab9c342c5499bf"></a>

### `DOCK_SLOT_BOTTOM`

Значение `8` · Перечисление `DockSlot`

Нижняя панель.

<a id="entry-074df777b371f2"></a>

### `DOCK_SLOT_BOTTOM_L`

Значение `9` · Перечисление `DockSlot`

Док слот расположен внизу, под нижней панелью, с левой стороны.

<a id="entry-48f890421ca855"></a>

### `DOCK_SLOT_BOTTOM_R`

Значение `10` · Перечисление `DockSlot`

Док слот расположен внизу, под нижней панелью, с правой стороны.

<a id="entry-e85960a7f2461a"></a>

### `DOCK_SLOT_MAX`

Значение `11` · Перечисление `DockSlot`

Представляет размер перечисления `DockSlot`.

## Дополнительные методы в дампе Windows

<a id="entry-7efff8fb9d0e4d"></a>

### `set_title(title: String) → void`

[editor_dock.cpp, строка 171](../source/editor/c4a74b2e8955ed.html#f9)

Записывает значение свойства `title`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f6c759ba4d234c"></a>

### `get_title() → String`

[editor_dock.h, строка 117](../source/editor/5b11383b962000.html#f1)

Возвращает значение свойства `title`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-263aef570ed75d"></a>

### `set_layout_key(layout_key: String) → void`

[editor_dock.h, строка 119](../source/editor/5b11383b962000.html#f2)

Записывает значение свойства `layout_key`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e94fad14485c28"></a>

### `get_layout_key() → String`

[editor_dock.h, строка 120](../source/editor/5b11383b962000.html#f3)

Возвращает значение свойства `layout_key`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a4d05b13b7ea2e"></a>

### `set_global(global: bool) → void`

[editor_dock.cpp, строка 180](../source/editor/c4a74b2e8955ed.html#f10)

Записывает значение свойства `global`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-79c3aeca5fc956"></a>

### `is_global() → bool`

[editor_dock.h, строка 123](../source/editor/5b11383b962000.html#f4)

Возвращает значение свойства `global`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6f17182ef7847e"></a>

### `set_transient(transient: bool) → void`

[editor_dock.h, строка 125](../source/editor/5b11383b962000.html#f5)

Записывает значение свойства `transient`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3a37252e56c8c3"></a>

### `is_transient() → bool`

[editor_dock.h, строка 126](../source/editor/5b11383b962000.html#f6)

Возвращает значение свойства `transient`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ebfc6c49d9cfd5"></a>

### `set_closable(closable: bool) → void`

[editor_dock.h, строка 128](../source/editor/5b11383b962000.html#f7)

Записывает значение свойства `closable`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7b69c85faab033"></a>

### `is_closable() → bool`

[editor_dock.h, строка 129](../source/editor/5b11383b962000.html#f8)

Возвращает значение свойства `closable`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7af99d141d9ed5"></a>

### `set_icon_name(icon_name: StringName) → void`

[editor_dock.cpp, строка 190](../source/editor/c4a74b2e8955ed.html#f11)

Записывает значение свойства `icon_name`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ed3361ed54e813"></a>

### `get_icon_name() → StringName`

[editor_dock.h, строка 132](../source/editor/5b11383b962000.html#f9)

Возвращает значение свойства `icon_name`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7c095b29bbe2e8"></a>

### `set_dock_icon(icon: Texture2D) → void`

[editor_dock.cpp, строка 198](../source/editor/c4a74b2e8955ed.html#f12)

Записывает значение свойства `dock_icon`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4994be16c99627"></a>

### `get_dock_icon() → Texture2D`

[editor_dock.h, строка 135](../source/editor/5b11383b962000.html#f10)

Возвращает значение свойства `dock_icon`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fc8ea802e2eb98"></a>

### `set_force_show_icon(force: bool) → void`

[editor_dock.cpp, строка 206](../source/editor/c4a74b2e8955ed.html#f13)

Записывает значение свойства `force_show_icon`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-55e3dfcab80bee"></a>

### `get_force_show_icon() → bool`

[editor_dock.h, строка 138](../source/editor/5b11383b962000.html#f11)

Возвращает значение свойства `force_show_icon`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-38632ae654bc8a"></a>

### `set_title_color(color: Color) → void`

[editor_dock.cpp, строка 214](../source/editor/c4a74b2e8955ed.html#f14)

Записывает значение свойства `title_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-91437e665bee08"></a>

### `get_title_color() → Color`

[editor_dock.h, строка 141](../source/editor/5b11383b962000.html#f12)

Возвращает значение свойства `title_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d9d9614ffa64f6"></a>

### `set_dock_shortcut(shortcut: Shortcut) → void`

[editor_dock.cpp, строка 222](../source/editor/c4a74b2e8955ed.html#f15)

Записывает значение свойства `dock_shortcut`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e40700a4d50766"></a>

### `get_dock_shortcut() → Shortcut`

[editor_dock.cpp, строка 238](../source/editor/c4a74b2e8955ed.html#f16)

Возвращает значение свойства `dock_shortcut`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2449260cfdd65e"></a>

### `set_default_slot(slot: enum::EditorDock.DockSlot) → void`

[editor_dock.cpp, строка 242](../source/editor/c4a74b2e8955ed.html#f17)

Записывает значение свойства `default_slot`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1bbdd7d51f73f7"></a>

### `get_default_slot() → enum::EditorDock.DockSlot`

[editor_dock.h, строка 147](../source/editor/5b11383b962000.html#f13)

Возвращает значение свойства `default_slot`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f56b85bec3840b"></a>

### `set_available_layouts(layouts: bitfield::EditorDock.DockLayout) → void`

[editor_dock.h, строка 149](../source/editor/5b11383b962000.html#f14)

Записывает значение свойства `available_layouts`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-26028da68fabbf"></a>

### `get_available_layouts() → bitfield::EditorDock.DockLayout`

[editor_dock.h, строка 150](../source/editor/5b11383b962000.html#f15)

Возвращает значение свойства `available_layouts`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [editor/docks/editor_dock.cpp](../source/editor/c4a74b2e8955ed.html)
- [editor/docks/editor_dock.h](../source/editor/5b11383b962000.html)
