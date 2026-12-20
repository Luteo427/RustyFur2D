# Control

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Control.xml)

Базовый класс для всех элементов управления GUI. Адаптирует свое положение и размер на основе родительского элемента управления.

Базовый класс для всех узлов, связанных с пользовательским интерфейсом. [Control](type-Control.md) имеет ограничивающий прямоугольник, определяющий его границы, положение привязки относительно родительского элемента управления или текущей области просмотра, а также смещения относительно привязки. Смещения автоматически обновляются при изменении узла, любого из его родителей или размера экрана.
Для получения дополнительной информации о системе пользовательского интерфейса Godot, привязках, смещениях и контейнерах см. соответствующие руководства. Для создания гибких пользовательских интерфейсов вам потребуется сочетание элементов пользовательского интерфейса, наследующих от узлов [Control](type-Control.md) и [Container](type-Container.md).
**Примечание:** Поскольку [Node2D](type-Node2D.md) и [Control](type-Control.md) наследуют от [CanvasItem](type-CanvasItem.md), они разделяют несколько концепций класса, таких как свойства `CanvasItem.z_index` и `CanvasItem.visible`.
**Узлы пользовательского интерфейса и ввод**
Godot распространяет события ввода через области просмотра. Каждый [Viewport](type-Viewport.md) отвечает за передачу [InputEvent](type-InputEvent.md) своим дочерним узлам. Поскольку `SceneTree.root` является [Window](type-Window.md), это уже происходит автоматически для всех элементов пользовательского интерфейса в вашей игре.
Входные события передаются через [SceneTree](type-SceneTree.md) от корневого узла ко всем дочерним узлам путем вызова `Node._input`. Для элементов пользовательского интерфейса целесообразнее переопределить виртуальный метод `_gui_input`, который фильтрует несвязанные входные события, например, проверяя z-порядок, `mouse_filter`, фокус или нахождение события внутри ограничивающего прямоугольника элемента управления.
Вызовите `accept_event`, чтобы ни один другой узел не получил событие. После принятия входного сигнала он становится обработанным, поэтому `Node._unhandled_input` его обрабатывать не будет.
В фокусе может находиться только один узел [Control](type-Control.md). Только узел в фокусе будет получать события. Чтобы получить фокус, вызовите `grab_focus`. Узлы [Control](type-Control.md) теряют фокус, когда другой узел захватывает его, или если вы скрываете узел, находящийся в фокусе. Фокус не будет отображаться визуально, если он получен с помощью мыши/сенсорного ввода, он будет отображаться только при вводе с клавиатуры/геймпада (для доступности) или с помощью `grab_focus`.
Установите `mouse_filter` в `MOUSE_FILTER_IGNORE`, чтобы указать узлу [Control](type-Control.md) игнорировать события мыши или сенсорного ввода. Это понадобится, если вы разместите значок поверх кнопки.
Ресурсы [Theme](type-Theme.md) изменяют внешний вид элемента управления. `theme` узла [Control](type-Control.md) влияет на всех его прямых и косвенных дочерних элементов (пока цепочка элементов управления не прерывается). Чтобы переопределить некоторые элементы темы, вызовите один из методов `add_theme_*_override`, например `add_theme_font_override`. Вы также можете переопределить элементы темы в инспекторе.
**Примечание:** Элементы темы не являются свойствами [Object](type-Object.md). Это означает, что вы не можете получить доступ к их значениям с помощью методов `Object.get` и `Object.set`. Вместо этого используйте методы `get_theme_*` и `add_theme_*_override`, предоставляемые этим классом.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [GUI documentation index](../manual/tutorials/ui/index.html)
- [Custom drawing in 2D](../manual/tutorials/2d/custom_drawing_in_2d.html)
- [Control node gallery](../manual/tutorials/ui/control_node_gallery.html)
- [Multiple resolutions](../manual/tutorials/rendering/multiple_resolutions.html)
- [All GUI Demos](https://github.com/godotengine/godot-demo-projects/tree/master/gui)

## Методы

<a id="entry-ed77d71495ac7c"></a>

### `_accessibility_get_contextual_info() → String`

Модификаторы `virtual const`

Возвращает описание сочетаний клавиш и другую контекстную справку для этого элемента управления.

<a id="entry-e873488debe397"></a>

### `_can_drop_data(at_position: Vector2, data: Variant) → bool`

Модификаторы `virtual const`

Godot вызывает этот метод, чтобы проверить, можно ли перетащить `data` из метода `_get_drag_data` элемента управления в `at_position`. `at_position` является локальным для этого элемента управления.
Этот метод следует использовать только для проверки данных. Обрабатывайте данные в `_drop_data`.
**Примечание:** Если перетаскивание было инициировано сочетанием клавиш или `accessibility_drag`, `at_position` устанавливается равным `Vector2.INF`, а текущая позиция выбранного элемента/текста должна использоваться в качестве позиции перетаскивания.



```gdscript
func _can_drop_data(position, data):
	# Проверьте позицию, если она имеет к вам отношение.
	# В противном случае просто проверьте данные.
	return typeof(data) == TYPE_DICTIONARY and data.has("expected")
```




```csharp
public override bool _CanDropData(Vector2 atPosition, Variant data)
{
	// Проверьте позицию, если она имеет к вам отношение.
	// В противном случае просто проверьте данные.
	return data.VariantType == Variant.Type.Dictionary && data.AsGodotDictionary().ContainsKey("expected");
}
```

<a id="entry-fb132d0fdc9a54"></a>

### `_drop_data(at_position: Vector2, data: Variant) → void`

Модификаторы `virtual`

Godot вызывает этот метод, чтобы передать вам `data` из результата метода `_get_drag_data` элемента управления. Godot сначала вызывает `_can_drop_data`, чтобы проверить, разрешено ли перетаскивать `data` в `at_position`, где `at_position` является локальным для данного элемента управления.
**Примечание:** Если перетаскивание было инициировано сочетанием клавиш или `accessibility_drag`, `at_position` устанавливается равным `Vector2.INF`, а текущая позиция выбранного элемента/текста должна использоваться в качестве позиции перетаскивания.



```gdscript
func _can_drop_data(position, data):
	return typeof(data) == TYPE_DICTIONARY and data.has("color")

func _drop_data(position, data):
	var color = data["color"]
```




```csharp
public override bool _CanDropData(Vector2 atPosition, Variant data)
{
	return data.VariantType == Variant.Type.Dictionary && data.AsGodotDictionary().ContainsKey("color");
}

public override void _DropData(Vector2 atPosition, Variant data)
{
	Color color = data.AsGodotDictionary()["color"].AsColor();
}
```

<a id="entry-88bff3ddf8c478"></a>

### `_get_accessibility_container_name(node: Node) → String`

Модификаторы `virtual const`

Переопределите этот метод, чтобы вернуть понятное для человека описание положения дочернего элемента `node` в пользовательском контейнере, добавленном к `accessibility_name`.

<a id="entry-93f421845b020e"></a>

### `_get_cursor_shape(at_position: Vector2) → int`

Модификаторы `virtual const`

Виртуальный метод, который должен быть реализован пользователем. Возвращает форму курсора для позиции `at_position` в локальных координатах элемента управления, которая обычно используется при наведении курсора на этот элемент управления. См. `get_cursor_shape`.
Если не переопределен, по умолчанию используется `mouse_default_cursor_shape`.

<a id="entry-20430637c6a8ab"></a>

### `_get_drag_data(at_position: Vector2) → Variant`

Модификаторы `virtual`

Godot вызывает этот метод для получения данных, которые можно перетаскивать на элементы управления, ожидающие перетаскивания. Возвращает `null`, если данных для перетаскивания нет. Элементы управления, которые хотят получать перетаскиваемые данные, должны реализовывать `_can_drop_data` и `_drop_data`. `at_position` является локальным для этого элемента управления. Перетаскивание может быть принудительно выполнено с помощью `force_drag`.
Предварительный просмотр, который будет следовать за указателем мыши и должен отображать данные, можно установить с помощью `set_drag_preview`. Рекомендуется установить предварительный просмотр в этом методе.
**Примечание:** Если перетаскивание было инициировано сочетанием клавиш или `accessibility_drag`, `at_position` устанавливается равным `Vector2.INF`, а текущее положение выбранного элемента/текста должно использоваться в качестве позиции перетаскивания.



```gdscript
func _get_drag_data(position):
	var mydata = make_data() # Это ваш пользовательский метод генерации данных перетаскивания.
	set_drag_preview(make_preview(mydata)) # Это ваш пользовательский метод, генерирующий предварительный просмотр данных перетаскивания.
	return mydata
```




```csharp
public override Variant _GetDragData(Vector2 atPosition)
{
	var myData = MakeData(); // Это ваш пользовательский метод генерации данных перетаскивания.
	SetDragPreview(MakePreview(myData)); // Это ваш пользовательский метод, генерирующий предварительный просмотр данных перетаскивания.
	return myData;
}
```

<a id="entry-fcb7f071e4e15c"></a>

### `_get_maximum_size() → Vector2`

Модификаторы `virtual const`

Виртуальный метод, реализуемый пользователем. Возвращает максимальный размер для этого элемента управления. Альтернатива `custom_maximum_size` для управления максимальным размером с помощью кода. Фактический максимальный размер будет равен максимальному значению этих двух параметров (по каждой оси отдельно).
Если не переопределено, по умолчанию используется `Vector2.ZERO`.
**Примечание:** Этот метод не будет вызываться, если скрипт прикреплен к узлу [Control](type-Control.md), который уже переопределяет свой максимальный размер (например, [ScrollContainer](type-ScrollContainer.md)).
**Примечание:** Рекомендуется использовать `get_bound_minimum_size` вместо `get_combined_minimum_size` при реализации этого метода, поскольку первый учитывает ограничения максимального размера при вычислении минимального размера, а второй — нет.

<a id="entry-4803d31976ee09"></a>

### `_get_minimum_size() → Vector2`

Модификаторы `virtual const`

Виртуальный метод, реализуемый пользователем. Возвращает минимальный размер для этого элемента управления. Альтернатива `custom_minimum_size` для управления минимальным размером через код. Фактический минимальный размер будет максимальным значением этих двух (по каждой оси отдельно).
Если не переопределено, по умолчанию `Vector2.ZERO`.
**Примечание:** Этот метод не будет вызван, если скрипт прикреплен к узлу [Control](type-Control.md), который уже переопределяет его минимальный размер (например, [Label](type-Label.md), [Button](type-Button.md), [PanelContainer](type-PanelContainer.md) и т. д.). Его можно использовать только с большинством базовых узлов GUI, таких как [Control](type-Control.md), [Container](type-Container.md), [Panel](type-Panel.md) и т. д.

<a id="entry-4925fc43f11803"></a>

### `_get_tooltip(at_position: Vector2) → String`

Модификаторы `virtual const`

Виртуальный метод, который должен быть реализован пользователем. Возвращает текст всплывающей подсказки для позиции `at_position` в локальных координатах элемента управления, который обычно появляется, когда курсор находится над этим элементом управления. См. `get_tooltip`.
**Примечание:** Если этот метод возвращает пустую [String](type-String.md) и `_make_custom_tooltip` не переопределен, всплывающая подсказка не отображается.

<a id="entry-1063f51bbc27d7"></a>

### `_get_tooltip_auto_translate_mode_at(at_position: Vector2) → int`

Модификаторы `virtual const`

Перечисление результата `Node.AutoTranslateMode`

Возвращает режим автоматического перевода для заданной позиции `at_position`. Если он не реализован, будет использоваться свойство `tooltip_auto_translate_mode`.

<a id="entry-398aa7cbc77221"></a>

### `_gui_input(event: InputEvent) → void`

Модификаторы `virtual`

Виртуальный метод, реализуемый пользователем. Переопределите этот метод для обработки и принятия ввода в элементах пользовательского интерфейса. См. также `accept_event`.
**Пример:** Щелкните элемент управления, чтобы напечатать сообщение:



```gdscript
func _gui_input(event):
	if event is InputEventMouseButton:
		if event.button_index == MOUSE_BUTTON_LEFT and event.pressed:
			print("I've been clicked D:")
```




```csharp
public override void _GuiInput(InputEvent @event)
{
	if (@event is InputEventMouseButton mb)
	{
		if (mb.ButtonIndex == MouseButton.Left && mb.Pressed)
		{
			GD.Print("I've been clicked D:");
		}
	}
}
```



Если `event` наследует [InputEventMouse](type-InputEventMouse.md), этот метод **не** будет вызван, когда:
- элемент управления `mouse_filter` установлен на `MOUSE_FILTER_IGNORE`;
- элемент управления перекрыт другим элементом управления сверху, у которого `mouse_filter` не установлен на `MOUSE_FILTER_IGNORE`;
- родительский элемент управления имеет `mouse_filter` установлен на `MOUSE_FILTER_STOP` или принял событие;
- родительский элемент управления имеет `clip_contents`, а положение `event` находится вне прямоугольника родителя;
- положение `event` находится вне элемента управления (см. `_has_point`).
**Примечание:** Положение `event` определяется относительно начала координат этого элемента управления.

<a id="entry-b20955ab0a2c98"></a>

### `_has_point(point: Vector2) → bool`

Модификаторы `virtual const`

Виртуальный метод, который должен быть реализован пользователем. Возвращает значение, указывающее, находится ли заданная точка `point` внутри этого элемента управления.
Если не переопределено, поведение по умолчанию — проверка, находится ли точка внутри прямоугольника элемента управления.
**Примечание:** Если вы хотите проверить, находится ли точка внутри элемента управления, вы можете использовать `Rect2(Vector2.ZERO, size).has_point(point)`.

<a id="entry-1236c043bcaa9a"></a>

### `_make_custom_tooltip(for_text: String) → Object`

Модификаторы `virtual const`

Виртуальный метод, который должен быть реализован пользователем. Возвращает узел [Control](type-Control.md), который должен использоваться в качестве всплывающей подсказки вместо стандартной. `for_text` — возвращаемое значение `get_tooltip`.
Возвращаемый узел должен быть типа [Control](type-Control.md) или производного от Control. Он может иметь дочерние узлы любого типа. Он освобождается, когда всплывающая подсказка исчезает, поэтому всегда предоставляйте новый экземпляр (если вы хотите использовать уже существующий узел из дерева сцены, вы можете продублировать его и передать продублированный экземпляр). Если возвращается `null` или узел, не являющийся Control, будет использоваться стандартная всплывающая подсказка.
Возвращаемый узел будет добавлен в качестве дочернего элемента к [PopupPanel](type-PopupPanel.md), поэтому вам следует предоставлять только содержимое этой панели. Этот [PopupPanel](type-PopupPanel.md) можно оформить с помощью `Theme.set_stylebox` для типа `"TooltipPanel"` (см. `tooltip_text` для примера).
**Примечание:** Всплывающая подсказка уменьшается до минимального размера. Если вы хотите убедиться, что она полностью видна, вы можете установить для ее `custom_minimum_size` ненулевое значение.
**Примечание:** Узел (и любые соответствующие дочерние элементы) должны иметь `CanvasItem.visible` со значением `true` при возврате, иначе область просмотра, которая его создает, не сможет надежно рассчитать его минимальный размер.
**Примечание:** Если этот метод переопределен, он вызывается, даже если `get_tooltip` возвращает пустую строку. В этом случае со всплывающей подсказкой по умолчанию она не отображается. Чтобы скопировать это поведение, верните `null` в этом методе, когда `for_text` пуст.
**Пример:** Используйте созданный узел в качестве всплывающей подсказки:



```gdscript
func _make_custom_tooltip(for_text):
	var label = Label.new()
	label.text = for_text
	return label
```




```csharp
public override Control _MakeCustomTooltip(string forText)
{
	var label = new Label();
	label.Text = forText;
	return label;
}
```



**Пример:** Используйте экземпляр сцены в качестве всплывающей подсказки:



```gdscript
func _make_custom_tooltip(for_text):
	var tooltip = preload("res://some_tooltip_scene.tscn").instantiate()
	tooltip.get_node("Label").text = for_text
	return tooltip
```




```csharp
public override Control _MakeCustomTooltip(string forText)
{
	Node tooltip = ResourceLoader.Load<PackedScene>("res://some_tooltip_scene.tscn").Instantiate();
	tooltip.GetNode<Label>("Label").Text = forText;
	return tooltip;
}
```

<a id="entry-b661db4c0b2bce"></a>

### `_structured_text_parser(args: Array, text: String) → Vector3i[]`

Модификаторы `virtual const`

Функция переопределения пользовательского алгоритма BiDi.
Возвращает [Array](type-Array.md) из [Vector3i](type-Vector3i.md) текстовых диапазонов и направлений баз текста в порядке слева направо. Диапазоны должны охватывать весь исходный `text` без перекрытий. Алгоритм BiDi будет использоваться для каждого диапазона отдельно.

<a id="entry-e4665762db2e7d"></a>

### `accept_event() → void`

[control.cpp, строка 2543](../source/scene/2b7ba034670859.html#f153)

Отмечает событие ввода как обработанное. После того, как вы принимаете событие ввода, оно перестает распространяться, даже на узлы, прослушивающие `Node._unhandled_input` или `Node._unhandled_key_input`.
**Примечание:** Это не влияет на методы в [Input](type-Input.md), а только на способ распространения событий.

<a id="entry-b91ae90d79b831"></a>

### `accessibility_drag() → void`

[control.cpp, строка 2765](../source/scene/2b7ba034670859.html#f174)

Запускает операцию перетаскивания без использования мыши.

<a id="entry-3345bf56397e2c"></a>

### `accessibility_drop() → void`

[control.cpp, строка 2785](../source/scene/2b7ba034670859.html#f175)

Завершает операцию перетаскивания без использования мыши.

<a id="entry-4b9eef1291a107"></a>

### `add_theme_color_override(name: StringName, color: Color) → void`

[control.cpp, строка 4035](../source/scene/2b7ba034670859.html#f257)

Создает локальное переопределение для темы [Color](type-Color.md) с указанным `name`. Локальные переопределения всегда имеют приоритет при извлечении элементов темы для элемента управления. Переопределение можно удалить с помощью `remove_theme_color_override`.
С. также `get_theme_color`.
**Пример:** Переопределить цвет [Label](type-Label.md) и сбросить его позже:



```gdscript
# Для дочернего узла Label «MyLabel» переопределите цвет его шрифта с помощью пользовательского значения.
$MyLabel.add_theme_color_override("font_color", Color(1, 0.5, 0))
# Сбросить цвет шрифта дочерней метки.
$MyLabel.remove_theme_color_override("font_color")
# В качестве альтернативы его можно переопределить значением по умолчанию из типа метки.
$MyLabel.add_theme_color_override("font_color", get_theme_color("font_color", "Label"))
```




```csharp
// Для дочернего узла Label «MyLabel» переопределите цвет его шрифта с помощью пользовательского значения.
GetNode<Label>("MyLabel").AddThemeColorOverride("font_color", new Color(1, 0.5f, 0));
// Сбросить цвет шрифта дочерней метки.
GetNode<Label>("MyLabel").RemoveThemeColorOverride("font_color");
// В качестве альтернативы его можно переопределить значением по умолчанию из типа метки.
GetNode<Label>("MyLabel").AddThemeColorOverride("font_color", GetThemeColor("font_color", "Label"));
```

<a id="entry-523fdab8aa6801"></a>

### `add_theme_constant_override(name: StringName, constant: int) → void`

[control.cpp, строка 4041](../source/scene/2b7ba034670859.html#f258)

Создает локальное переопределение для константы темы с указанным `name`. Локальные переопределения всегда имеют приоритет при извлечении элементов темы для элемента управления. Переопределение можно удалить с помощью `remove_theme_constant_override`.
См. также `get_theme_constant`.

<a id="entry-8499ed428364b3"></a>

### `add_theme_font_override(name: StringName, font: Font) → void`

[control.cpp, строка 4016](../source/scene/2b7ba034670859.html#f255)

Создает локальное переопределение для темы [Font](type-Font.md) с указанным `name`. Локальные переопределения всегда имеют приоритет при извлечении элементов темы для элемента управления. Переопределение можно удалить с помощью `remove_theme_font_override`.
См. также `get_theme_font`.

<a id="entry-ae37cdab1749a0"></a>

### `add_theme_font_size_override(name: StringName, font_size: int) → void`

[control.cpp, строка 4029](../source/scene/2b7ba034670859.html#f256)

Создает локальное переопределение для размера шрифта темы с указанным `name`. Локальные переопределения всегда имеют приоритет при извлечении элементов темы для элемента управления. Переопределение можно удалить с помощью `remove_theme_font_size_override`.
См. также `get_theme_font_size`.

<a id="entry-6b83e338947a91"></a>

### `add_theme_icon_override(name: StringName, texture: Texture2D) → void`

[control.cpp, строка 3990](../source/scene/2b7ba034670859.html#f253)

Создает локальное переопределение для значка темы с указанным `name`. Локальные переопределения всегда имеют приоритет при извлечении элементов темы для элемента управления. Переопределение можно удалить с помощью `remove_theme_icon_override`.
См. также `get_theme_icon`.

<a id="entry-762752cfe49f48"></a>

### `add_theme_stylebox_override(name: StringName, stylebox: StyleBox) → void`

Создает локальное переопределение для темы [StyleBox](type-StyleBox.md) с указанным `name`. Локальные переопределения всегда имеют приоритет при извлечении элементов темы для элемента управления. Переопределение можно удалить с помощью `remove_theme_stylebox_override`.
См. также `get_theme_stylebox`.
**Пример:** Измените свойство в [StyleBox](type-StyleBox.md), продублировав его:



```gdscript
# В приведенном ниже фрагменте предполагается, что дочернему узлу «MyButton» назначен StyleBoxFlat.
# Ресурсы являются общими для всех экземпляров, поэтому нам нужно их дублировать.
# чтобы избежать изменения внешнего вида всех остальных кнопок.
var new_stylebox_normal = $MyButton.get_theme_stylebox("normal").duplicate()
new_stylebox_normal.border_width_top = 3
new_stylebox_normal.border_color = Color(0, 1, 0.5)
$MyButton.add_theme_stylebox_override("normal", new_stylebox_normal)
# Удалить переопределение stylebox.
$MyButton.remove_theme_stylebox_override("normal")
```




```csharp
// В приведенном ниже фрагменте предполагается, что дочернему узлу «MyButton» назначен StyleBoxFlat.
// Ресурсы являются общими для всех экземпляров, поэтому нам нужно их дублировать.
// чтобы избежать изменения внешнего вида всех остальных кнопок.
StyleBoxFlat newStyleboxNormal = GetNode<Button>("MyButton").GetThemeStylebox("normal").Duplicate() as StyleBoxFlat;
newStyleboxNormal.BorderWidthTop = 3;
newStyleboxNormal.BorderColor = new Color(0, 1, 0.5f);
GetNode<Button>("MyButton").AddThemeStyleboxOverride("normal", newStyleboxNormal);
// Удалить переопределение stylebox.
GetNode<Button>("MyButton").RemoveThemeStyleboxOverride("normal");
```

<a id="entry-ab2d1bdb9ecef6"></a>

### `begin_bulk_theme_override() → void`

[control.cpp, строка 4150](../source/scene/2b7ba034670859.html#f274)

Запрещает методам `*_theme_*_override` выдавать `NOTIFICATION_THEME_CHANGED` до тех пор, пока не будет вызван `end_bulk_theme_override`.

<a id="entry-51415b15f316ab"></a>

### `end_bulk_theme_override() → void`

[control.cpp, строка 4155](../source/scene/2b7ba034670859.html#f275)

Завершает массовое обновление переопределения темы. См. `begin_bulk_theme_override`.

<a id="entry-79d8f8b38c7e06"></a>

### `find_next_valid_focus() → Control`

[control.cpp, строка 3062](../source/scene/2b7ba034670859.html#f207)

Модификаторы `const`

Находит следующий (ниже в дереве) [Control](type-Control.md), который может получить фокус.

<a id="entry-dc3f437ddb515d"></a>

### `find_prev_valid_focus() → Control`

[control.cpp, строка 3169](../source/scene/2b7ba034670859.html#f209)

Модификаторы `const`

Находит предыдущий (выше в дереве) [Control](type-Control.md), который может получить фокус.

<a id="entry-7a906f1867db42"></a>

### `find_valid_focus_neighbor(side: int) → Control`

[control.cpp, строка 3410](../source/scene/2b7ba034670859.html#f217)

Модификаторы `const`

Аргумент `side` · Перечисление `Side`

Находит следующий [Control](type-Control.md), который может получить фокус на указанной `Side`.
**Примечание:** Это отличается от `get_focus_neighbor`, который возвращает путь указанного соседа фокуса.

<a id="entry-d285c0d5fd0902"></a>

### `force_drag(data: Variant, preview: Control) → void`

[control.cpp, строка 2754](../source/scene/2b7ba034670859.html#f173)

Принудительно перетаскивает и обходит `_get_drag_data` и `set_drag_preview`, передавая `data` и `preview`. Перетаскивание начнется, даже если мышь не находится над этим элементом управления и не нажата на него.
Методы `_can_drop_data` и `_drop_data` должны быть реализованы в элементах управления, которые хотят получать данные перетаскивания.

<a id="entry-40c19cebd725af"></a>

### `get_anchor(side: int) → float`

[control.cpp, строка 823](../source/scene/2b7ba034670859.html#f40)

Модификаторы `const`

Аргумент `side` · Перечисление `Side`

Возвращает якорь для указанного `Side`. Метод получения для `anchor_bottom`, `anchor_left`, `anchor_right` и `anchor_top`.

<a id="entry-039a908c489395"></a>

### `get_begin() → Vector2`

[control.cpp, строка 866](../source/scene/2b7ba034670859.html#f45)

Модификаторы `const`

Возвращает `offset_left` и `offset_top`. См. также `position`.

<a id="entry-d219ee70978e0b"></a>

### `get_bound_minimum_size() → Vector2`

[control.cpp, строка 2150](../source/scene/2b7ba034670859.html#f125)

Модификаторы `const`

Возвращает значение, ограничивающее `get_combined_minimum_size` значением `get_combined_maximum_size`.
Это значение представляет собой истинный минимальный размер контейнера, поскольку максимальный размер имеет приоритет над минимальным размером.
Например, если суммарный минимальный размер равен (100, 100), а суммарный максимальный размер равен (50, 150), то ограничивающий минимальный размер будет равен (50, 100).

<a id="entry-3db61d15f3dbcb"></a>

### `get_combined_maximum_size() → Vector2`

[control.cpp, строка 1856](../source/scene/2b7ba034670859.html#f100)

Модификаторы `const`

Возвращает суммарный максимальный размер, полученный из `custom_maximum_size` и `get_maximum_size`, а также `custom_maximum_size` родительского узла, если это узел управления с `propagate_maximum_size`, установленным в `true`.

<a id="entry-2de3439dfc2070"></a>

### `get_combined_minimum_size() → Vector2`

[control.cpp, строка 2142](../source/scene/2b7ba034670859.html#f124)

Модификаторы `const`

Возвращает суммарный минимальный размер, полученный из `custom_minimum_size` и `get_minimum_size`.

<a id="entry-289210bae78c20"></a>

### `get_combined_pivot_offset() → Vector2`

[control.cpp, строка 1695](../source/scene/2b7ba034670859.html#f90)

Модификаторы `const`

Возвращает суммарное значение `pivot_offset` и `pivot_offset_ratio` в пикселях. Коэффициент умножается на размер элемента управления.

<a id="entry-dfa0cbe01f3659"></a>

### `get_cursor_shape(at_position: Vector2 = Vector2(0, 0)) → int`

[control.cpp, строка 3538](../source/scene/2b7ba034670859.html#f221)

Модификаторы `const`

Перечисление результата `Control.CursorShape`

Возвращает форму курсора мыши для этого элемента управления при наведении на `at_position` в локальных координатах. Для большинства элементов управления это то же самое, что и `mouse_default_cursor_shape`, но некоторые встроенные элементы управления реализуют более сложную логику.
Вы можете переопределить `_get_cursor_shape`, чтобы реализовать пользовательское поведение для этого метода.

<a id="entry-e4ffdae3765322"></a>

### `get_end() → Vector2`

[control.cpp, строка 882](../source/scene/2b7ba034670859.html#f47)

Модификаторы `const`

Возвращает `offset_right` и `offset_bottom`.

<a id="entry-0b459785c43dba"></a>

### `get_focus_mode_with_override() → int`

[control.cpp, строка 2923](../source/scene/2b7ba034670859.html#f195)

Модификаторы `const`

Перечисление результата `Control.FocusMode`

Возвращает `focus_mode`, но учитывает `focus_behavior_recursive`. Если `focus_behavior_recursive` установлен на `FOCUS_BEHAVIOR_DISABLED` или установлен на `FOCUS_BEHAVIOR_INHERITED`, а его предок установлен на `FOCUS_BEHAVIOR_DISABLED`, то возвращается `FOCUS_NONE`.

<a id="entry-28dbf560e4de6c"></a>

### `get_focus_neighbor(side: int) → NodePath`

[control.cpp, строка 3262](../source/scene/2b7ba034670859.html#f211)

Модификаторы `const`

Аргумент `side` · Перечисление `Side`

Возвращает соседа фокуса для указанного `Side`. Метод получения для `focus_neighbor_bottom`, `focus_neighbor_left`, `focus_neighbor_right` и `focus_neighbor_top`.
**Примечание:** Чтобы найти следующий [Control](type-Control.md) на указанном `Side`, даже если сосед не назначен, используйте `find_valid_focus_neighbor`.

<a id="entry-658ffccf878493"></a>

### `get_global_rect() → Rect2`

[control.cpp, строка 1591](../source/scene/2b7ba034670859.html#f77)

Модификаторы `const`

Возвращает положение и размер элемента управления относительно содержащего его холста. См. `global_position` и `size`.
**Примечание:** Если сам узел или любой родительский [CanvasItem](type-CanvasItem.md) между узлом и холстом имеет нестандартный поворот или наклон, то результирующий размер, скорее всего, не имеет смысла.
**Примечание:** Установка `Viewport.gui_snap_controls_to_pixels` в `true` может привести к неточностям округления между отображаемым элементом управления и возвращаемым [Rect2](type-Rect2.md).

<a id="entry-892d4c73299b67"></a>

### `get_maximum_size() → Vector2`

[control.cpp, строка 1813](../source/scene/2b7ba034670859.html#f98)

Модификаторы `const`

Возвращает максимальный размер для этого элемента управления. См. `custom_maximum_size`.

<a id="entry-38499d00a3ef6b"></a>

### `get_minimum_size() → Vector2`

[control.cpp, строка 1935](../source/scene/2b7ba034670859.html#f106)

Модификаторы `const`

Возвращает минимальный размер для этого элемента управления. См. `custom_minimum_size`.

<a id="entry-2d81b948a51fb4"></a>

### `get_mouse_filter_with_override() → int`

[control.cpp, строка 2581](../source/scene/2b7ba034670859.html#f157)

Модификаторы `const`

Перечисление результата `Control.MouseFilter`

Возвращает `mouse_filter`, но учитывает `mouse_behavior_recursive`. Если `mouse_behavior_recursive` установлен на `MOUSE_BEHAVIOR_DISABLED` или установлен на `MOUSE_BEHAVIOR_INHERITED`, а его предок установлен на `MOUSE_BEHAVIOR_DISABLED`, то возвращается `MOUSE_FILTER_IGNORE`.

<a id="entry-0eb8c46a5b2851"></a>

### `get_offset(offset: int) → float`

[control.cpp, строка 841](../source/scene/2b7ba034670859.html#f42)

Модификаторы `const`

Аргумент `offset` · Перечисление `Side`

Возвращает смещение для указанного `Side`. Метод получения для `offset_bottom`, `offset_left`, `offset_right` и `offset_top`.

<a id="entry-f2e564336f784e"></a>

### `get_parent_area_size() → Vector2`

[control.cpp, строка 736](../source/scene/2b7ba034670859.html#f33)

Модификаторы `const`

Возвращает ширину/высоту, занимаемую родительским элементом управления.

<a id="entry-33ed94004fc9af"></a>

### `get_parent_control() → Control`

[control.cpp, строка 681](../source/scene/2b7ba034670859.html#f29)

Модификаторы `const`

Возвращает родительский управляющий узел.

<a id="entry-7e0472bf397443"></a>

### `get_rect() → Rect2`

[control.cpp, строка 1585](../source/scene/2b7ba034670859.html#f76)

Модификаторы `const`

Возвращает положение и размер элемента управления в системе координат содержащего узла. См. `position`, `scale` и `size`.
**Примечание:** Если `rotation` не является поворотом по умолчанию, результирующий размер не имеет смысла.
**Примечание:** Установка `Viewport.gui_snap_controls_to_pixels` в `true` может привести к неточностям округления между отображаемым элементом управления и возвращаемым [Rect2](type-Rect2.md).

<a id="entry-5923e18d41279d"></a>

### `get_screen_position() → Vector2`

[control.cpp, строка 1510](../source/scene/2b7ba034670859.html#f70)

Модификаторы `const`

Возвращает положение этого [Control](type-Control.md) в глобальных экранных координатах (т. е. с учетом положения окна). В основном полезно для плагинов редактора.
Эквивалентно `get_screen_transform().origin` (см. `CanvasItem.get_screen_transform`).
**Пример:** Отобразить всплывающее окно в позиции курсора мыши:


```
popup_menu.position = get_screen_position() + get_screen_transform().basis_xform(get_local_mouse_position())

# Приведённый выше код эквивалентен следующему:
popup_menu.position = get_screen_transform() * get_local_mouse_position()

popup_menu.reset_size()
popup_menu.popup()
```

<a id="entry-f4914b4bbd8555"></a>

### `get_theme_color(name: StringName, theme_type: StringName = &"") → Color`

[control.cpp, строка 3773](../source/scene/2b7ba034670859.html#f242)

Модификаторы `const`

Возвращает [Color](type-Color.md) из первой совпадающей [Theme](type-Theme.md) в дереве, если эта [Theme](type-Theme.md) имеет элемент цвета с указанными `name` и `theme_type`. Если `theme_type` опущен, в качестве типа используется имя класса текущего элемента управления или `theme_type_variation`, если он определен. Если тип является именем класса, его родительские классы также проверяются в порядке наследования. Если тип является вариацией, его базовые типы проверяются в порядке зависимости, затем проверяются имя класса элемента управления и его родительские классы.
Для текущего элемента управления сначала рассматриваются его локальные переопределения (см. `add_theme_color_override`), затем его назначенная `theme`. После текущего элемента управления рассматриваются каждый родительский элемент управления и назначенная ему `theme`; элементы управления без назначенной `theme` пропускаются. Если в дереве не найдено соответствующей [Theme](type-Theme.md), используются пользовательский проект [Theme](type-Theme.md) (см. `ProjectSettings.gui/theme/custom`) и [Theme](type-Theme.md) по умолчанию (см. [ThemeDB](type-ThemeDB.md)).



```gdscript
func _ready():
	# Получить цвет шрифта, определенный для текущего класса элемента управления, если он существует.
	modulate = get_theme_color("font_color")
	# Получите цвет шрифта, определенный для класса Button.
	modulate = get_theme_color("font_color", "Button")
```




```csharp
public override void _Ready()
{
	// Получить цвет шрифта, определенный для текущего класса элемента управления, если он существует.
	Modulate = GetThemeColor("font_color");
	// Получите цвет шрифта, определенный для класса Button.
	Modulate = GetThemeColor("font_color", "Button");
}
```

<a id="entry-699b4f54d8944d"></a>

### `get_theme_constant(name: StringName, theme_type: StringName = &"") → int`

[control.cpp, строка 3797](../source/scene/2b7ba034670859.html#f243)

Модификаторы `const`

Возвращает константу из первой совпадающей [Theme](type-Theme.md) в дереве, если эта [Theme](type-Theme.md) имеет константный элемент с указанными `name` и `theme_type`.
Подробности см. в `get_theme_color`.

<a id="entry-c89fdeee98fa44"></a>

### `get_theme_default_base_scale() → float`

[control.cpp, строка 4133](../source/scene/2b7ba034670859.html#f271)

Модификаторы `const`

Возвращает базовое значение масштаба по умолчанию из первой соответствующей [Theme](type-Theme.md) в дереве, если эта [Theme](type-Theme.md) имеет допустимое значение `Theme.default_base_scale`.
Подробнее см. в `get_theme_color`.

<a id="entry-e9475efab1061a"></a>

### `get_theme_default_font() → Font`

[control.cpp, строка 4138](../source/scene/2b7ba034670859.html#f272)

Модификаторы `const`

Возвращает шрифт по умолчанию из первой соответствующей [Theme](type-Theme.md) в дереве, если эта [Theme](type-Theme.md) имеет допустимое значение `Theme.default_font`.
Подробности см. в `get_theme_color`.

<a id="entry-09bc48f0de0929"></a>

### `get_theme_default_font_size() → int`

[control.cpp, строка 4143](../source/scene/2b7ba034670859.html#f273)

Модификаторы `const`

Возвращает значение размера шрифта по умолчанию из первой соответствующей [Theme](type-Theme.md) в дереве, если эта [Theme](type-Theme.md) имеет допустимое значение `Theme.default_font_size`.
Подробности см. в `get_theme_color`.

<a id="entry-761745813c289c"></a>

### `get_theme_font(name: StringName, theme_type: StringName = &"") → Font`

[control.cpp, строка 3725](../source/scene/2b7ba034670859.html#f240)

Модификаторы `const`

Возвращает [Font](type-Font.md) из первой соответствующей [Theme](type-Theme.md) в дереве, если эта [Theme](type-Theme.md) имеет элемент шрифта с указанными `name` и `name`.
Подробности см. в `get_theme_color`.

<a id="entry-fdd203c4fe9639"></a>

### `get_theme_font_size(name: StringName, theme_type: StringName = &"") → int`

[control.cpp, строка 3749](../source/scene/2b7ba034670859.html#f241)

Модификаторы `const`

Возвращает размер шрифта из первой соответствующей [Theme](type-Theme.md) в дереве, если эта [Theme](type-Theme.md) имеет элемент размера шрифта с указанными `name` и `theme_type`.
Подробности см. в `get_theme_color`.

<a id="entry-d7cefa90c473f9"></a>

### `get_theme_icon(name: StringName, theme_type: StringName = &"") → Texture2D`

[control.cpp, строка 3677](../source/scene/2b7ba034670859.html#f238)

Модификаторы `const`

Возвращает значок из первой соответствующей [Theme](type-Theme.md) в дереве, если эта [Theme](type-Theme.md) имеет элемент значка с указанными `name` и `theme_type`.
Подробности см. в `get_theme_color`.

<a id="entry-d73a5656c345d6"></a>

### `get_theme_stylebox(name: StringName, theme_type: StringName = &"") → StyleBox`

[control.cpp, строка 3701](../source/scene/2b7ba034670859.html#f239)

Модификаторы `const`

Возвращает [StyleBox](type-StyleBox.md) из первой соответствующей [Theme](type-Theme.md) в дереве, если эта [Theme](type-Theme.md) имеет элемент stylebox с указанными `name` и `theme_type`.
Подробнее см. `get_theme_color`.

<a id="entry-85c7454892ac88"></a>

### `get_tooltip(at_position: Vector2 = Vector2(0, 0)) → String`

[control.cpp, строка 4348](../source/scene/2b7ba034670859.html#f292)

Модификаторы `const`

Возвращает текст всплывающей подсказки для позиции `at_position` в локальных координатах элемента управления, который обычно отображается, когда курсор находится над этим элементом управления. По умолчанию возвращает `tooltip_text`.
Вы можете переопределить `_get_tooltip`, чтобы реализовать пользовательское поведение для этого метода.
**Примечание:** Если этот метод возвращает пустую [String](type-String.md) и `_make_custom_tooltip` не переопределен, всплывающая подсказка не отображается.

<a id="entry-e3eddfbad2f563"></a>

### `grab_click_focus() → void`

[control.cpp, строка 3018](../source/scene/2b7ba034670859.html#f204)

Создает [InputEventMouseButton](type-InputEventMouseButton.md), который пытается щелкнуть элемент управления. Если событие получено, элемент управления получает фокус.



```gdscript
func _process(delta):
	grab_click_focus() # При щелчке по другому узлу управления вместо него будет выполнен щелчок по этому узлу.
```




```csharp
public override void _Process(double delta)
{
	GrabClickFocus(); // При щелчке по другому узлу управления вместо него будет выполнен щелчок по этому узлу.
}
```

<a id="entry-26b23cd65f9d35"></a>

### `grab_focus(hide_focus: bool = false) → void`

[control.cpp, строка 2999](../source/scene/2b7ba034670859.html#f203)

Перехватывает фокус у другого элемента управления и становится сфокусированным элементом управления (см. `focus_mode`).
Если `hide_focus` имеет значение `true`, элемент управления не будет визуально отображать свое сфокусированное состояние. Не оказывает никакого эффекта на [LineEdit](type-LineEdit.md) и [TextEdit](type-TextEdit.md), если `ProjectSettings.gui/common/show_focus_state_on_pointer_event` установлен на `Text Input Controls`, или на любой элемент управления, если он установлен на `Always`.
**Примечание:** Использование этого метода вместе с `Callable.call_deferred` делает его более надежным, особенно при вызове внутри `Node._ready`.

<a id="entry-18bbc9caae08ae"></a>

### `has_focus(ignore_hidden_focus: bool = false) → bool`

[control.cpp, строка 2994](../source/scene/2b7ba034670859.html#f202)

Модификаторы `const`

Возвращает `true`, если это текущий сфокусированный элемент управления. См. `focus_mode`.
Если `ignore_hidden_focus` равно `true`, элементы управления, фокус которых скрыт, всегда будут возвращать `false`. Скрытый фокус срабатывает автоматически, когда элементы управления получают фокус с помощью ввода мыши, или вручную с помощью `grab_focus` с `hide_focus`, установленным в `true`.

<a id="entry-d8cd017f3a2ef5"></a>

### `has_theme_color(name: StringName, theme_type: StringName = &"") → bool`

[control.cpp, строка 3954](../source/scene/2b7ba034670859.html#f251)

Модификаторы `const`

Возвращает `true`, если в дереве есть соответствующая [Theme](type-Theme.md), которая имеет элемент цвета с указанными `name` и `theme_type`.
Подробнее см. `get_theme_color`.

<a id="entry-f8ec9ea5a1d123"></a>

### `has_theme_color_override(name: StringName) → bool`

[control.cpp, строка 4119](../source/scene/2b7ba034670859.html#f269)

Модификаторы `const`

Возвращает `true`, если есть локальное переопределение для темы [Color](type-Color.md) с указанным `name` в этом узле [Control](type-Control.md).
См. `add_theme_color_override`.

<a id="entry-ee4535d2d5dd66"></a>

### `has_theme_constant(name: StringName, theme_type: StringName = &"") → bool`

[control.cpp, строка 3971](../source/scene/2b7ba034670859.html#f252)

Модификаторы `const`

Возвращает `true`, если в дереве есть соответствующая [Theme](type-Theme.md), которая имеет постоянный элемент с указанными `name` и `theme_type`.
Подробнее см. `get_theme_color`.

<a id="entry-21ea8c24e0ea9e"></a>

### `has_theme_constant_override(name: StringName) → bool`

[control.cpp, строка 4125](../source/scene/2b7ba034670859.html#f270)

Модификаторы `const`

Возвращает `true`, если есть локальное переопределение для константы темы с указанным `name` в этом узле [Control](type-Control.md).
См. `add_theme_constant_override`.

<a id="entry-e2ee9778d0d045"></a>

### `has_theme_font(name: StringName, theme_type: StringName = &"") → bool`

[control.cpp, строка 3920](../source/scene/2b7ba034670859.html#f249)

Модификаторы `const`

Возвращает `true`, если в дереве есть соответствующая [Theme](type-Theme.md), которая имеет элемент шрифта с указанными `name` и `theme_type`.
Подробнее см. `get_theme_color`.

<a id="entry-a090104a7e2d2c"></a>

### `has_theme_font_override(name: StringName) → bool`

[control.cpp, строка 4107](../source/scene/2b7ba034670859.html#f267)

Модификаторы `const`

Возвращает `true`, если есть локальное переопределение для темы [Font](type-Font.md) с указанным `name` в этом узле [Control](type-Control.md).
См. `add_theme_font_override`.

<a id="entry-2e36e15d0979cc"></a>

### `has_theme_font_size(name: StringName, theme_type: StringName = &"") → bool`

[control.cpp, строка 3937](../source/scene/2b7ba034670859.html#f250)

Модификаторы `const`

Возвращает `true`, если в дереве есть соответствующая [Theme](type-Theme.md), которая имеет элемент размера шрифта с указанными `name` и `theme_type`.
Подробности см. в `get_theme_color`.

<a id="entry-94a048aae8fb39"></a>

### `has_theme_font_size_override(name: StringName) → bool`

[control.cpp, строка 4113](../source/scene/2b7ba034670859.html#f268)

Модификаторы `const`

Возвращает `true`, если есть локальное переопределение для размера шрифта темы с указанным `name` в этом узле [Control](type-Control.md).
См. `add_theme_font_size_override`.

<a id="entry-f7975bd9693ca0"></a>

### `has_theme_icon(name: StringName, theme_type: StringName = &"") → bool`

[control.cpp, строка 3886](../source/scene/2b7ba034670859.html#f247)

Модификаторы `const`

Возвращает `true`, если в дереве есть соответствующая [Theme](type-Theme.md), которая имеет элемент значка с указанными `name` и `theme_type`.
Подробнее см. `get_theme_color`.

<a id="entry-a5db2a01415f37"></a>

### `has_theme_icon_override(name: StringName) → bool`

[control.cpp, строка 4095](../source/scene/2b7ba034670859.html#f265)

Модификаторы `const`

Возвращает `true`, если есть локальное переопределение для значка темы с указанным `name` в этом узле [Control](type-Control.md).
См. `add_theme_icon_override`.

<a id="entry-df8d34f101269f"></a>

### `has_theme_stylebox(name: StringName, theme_type: StringName = &"") → bool`

[control.cpp, строка 3903](../source/scene/2b7ba034670859.html#f248)

Модификаторы `const`

Возвращает `true`, если в дереве есть соответствующая [Theme](type-Theme.md), которая имеет элемент stylebox с указанными `name` и `theme_type`.
Подробнее см. `get_theme_color`.

<a id="entry-638627532f7abe"></a>

### `has_theme_stylebox_override(name: StringName) → bool`

[control.cpp, строка 4101](../source/scene/2b7ba034670859.html#f266)

Модификаторы `const`

Возвращает `true`, если есть локальное переопределение для темы [StyleBox](type-StyleBox.md) с указанным `name` в этом узле [Control](type-Control.md).
См. `add_theme_stylebox_override`.

<a id="entry-5183040574ac82"></a>

### `is_drag_successful() → bool`

[control.cpp, строка 2896](../source/scene/2b7ba034670859.html#f192)

Модификаторы `const`

Возвращает `true`, если операция перетаскивания прошла успешно. Альтернатива `Viewport.gui_is_drag_successful`.
Лучше всего использовать с `Node.NOTIFICATION_DRAG_END`.

<a id="entry-1f99865bca8012"></a>

### `is_layout_rtl() → bool`

[control.cpp, строка 4193](../source/scene/2b7ba034670859.html#f279)

Модификаторы `const`

Возвращает `true`, если макет справа налево. См. также `layout_direction`.

<a id="entry-48e54bc8c589e2"></a>

### `release_focus() → void`

[control.cpp, строка 3025](../source/scene/2b7ba034670859.html#f205)

Откажитесь от фокуса. Никакой другой элемент управления не сможет получить входные данные.

<a id="entry-d340ddcba93716"></a>

### `remove_theme_color_override(name: StringName) → void`

[control.cpp, строка 4083](../source/scene/2b7ba034670859.html#f263)

Удаляет локальное переопределение для темы [Color](type-Color.md) с указанным `name`, ранее добавленное с помощью `add_theme_color_override` или через панель инспектора.

<a id="entry-6050612bb8ba22"></a>

### `remove_theme_constant_override(name: StringName) → void`

[control.cpp, строка 4089](../source/scene/2b7ba034670859.html#f264)

Удаляет локальное переопределение для константы темы с указанным `name`, ранее добавленное `add_theme_constant_override` или через панель инспектора.

<a id="entry-9919d5de8502c1"></a>

### `remove_theme_font_override(name: StringName) → void`

[control.cpp, строка 4067](../source/scene/2b7ba034670859.html#f261)

Удаляет локальное переопределение для темы [Font](type-Font.md) с указанным `name`, ранее добавленное `add_theme_font_override` или через панель инспектора.

<a id="entry-f28bb6d6ec37da"></a>

### `remove_theme_font_size_override(name: StringName) → void`

[control.cpp, строка 4077](../source/scene/2b7ba034670859.html#f262)

Удаляет локальное переопределение размера шрифта темы с указанным `name`, ранее добавленное `add_theme_font_size_override` или через панель инспектора.

<a id="entry-dce4e0a4e962b5"></a>

### `remove_theme_icon_override(name: StringName) → void`

[control.cpp, строка 4047](../source/scene/2b7ba034670859.html#f259)

Удаляет локальное переопределение для значка темы с указанным `name`, ранее добавленное `add_theme_icon_override` или через панель инспектора.

<a id="entry-5af5fd8c599fa8"></a>

### `remove_theme_stylebox_override(name: StringName) → void`

Удаляет локальное переопределение для темы [StyleBox](type-StyleBox.md) с указанным `name`, ранее добавленное `add_theme_stylebox_override` или через панель инспектора.

<a id="entry-54f2afc11d6198"></a>

### `reset_size() → void`

[control.cpp, строка 1568](../source/scene/2b7ba034670859.html#f74)

Сбрасывает размер до `get_combined_minimum_size`. Это эквивалентно вызову `set_size(Vector2())` (или любого размера ниже минимального).

<a id="entry-152991e6ebeace"></a>

### `set_anchor(side: int, anchor: float, keep_offset: bool = false, push_opposite_anchor: bool = true) → void`

[control.cpp, строка 790](../source/scene/2b7ba034670859.html#f39)

Аргумент `side` · Перечисление `Side`

Устанавливает якорь для указанного `Side` на `anchor`. Метод установки для `anchor_bottom`, `anchor_left`, `anchor_right` и `anchor_top`.
Если `keep_offset` равен `true`, смещения не обновляются после этой операции.
Если `push_opposite_anchor` равен `true` и противоположный якорь перекрывает этот якорь, противоположный якорь будет иметь переопределенное значение. Например, если установить левый якорь на 1, а правый якорь имеет значение 0,5, правый якорь также получит значение 1. Если `push_opposite_anchor` равен `false`, левый якорь получит значение 0,5.

<a id="entry-54a53cbcf35c0b"></a>

### `set_anchor_and_offset(side: int, anchor: float, offset: float, push_opposite_anchor: bool = false) → void`

[control.cpp, строка 848](../source/scene/2b7ba034670859.html#f43)

Аргумент `side` · Перечисление `Side`

Работает так же, как `set_anchor`, но вместо аргумента `keep_offset` и автоматического обновления смещения, он позволяет установить смещение самостоятельно (см. `set_offset`).

<a id="entry-4c3cdae2dd28aa"></a>

### `set_anchors_and_offsets_preset(preset: int, resize_mode: int = 0, margin: int = 0) → void`

[control.cpp, строка 1399](../source/scene/2b7ba034670859.html#f62)

Аргумент `preset` · Перечисление `Control.LayoutPreset`

Аргумент `resize_mode` · Перечисление `Control.LayoutPresetMode`

Устанавливает как предустановку якоря, так и предустановку смещения. См. `set_anchors_preset` и `set_offsets_preset`.

<a id="entry-b7b364d494e221"></a>

### `set_anchors_preset(preset: int, keep_offsets: bool = false) → void`

[control.cpp, строка 1146](../source/scene/2b7ba034670859.html#f60)

Аргумент `preset` · Перечисление `Control.LayoutPreset`

Устанавливает якоря на `preset` из `Control.LayoutPreset` enum. Это код, эквивалентный использованию меню Layout в 2D-редакторе.
Если `keep_offsets` равен `true`, положение элемента управления также будет обновлено.

<a id="entry-ee18e3224b335e"></a>

### `set_begin(position: Vector2) → void`

[control.cpp, строка 854](../source/scene/2b7ba034670859.html#f44)

Устанавливает `offset_left` и `offset_top` одновременно. Эквивалентно изменению `position`.

<a id="entry-92c281636415a6"></a>

### `set_drag_forwarding(drag_func: Callable, can_drop_func: Callable, drop_func: Callable) → void`

[control.cpp, строка 2693](../source/scene/2b7ba034670859.html#f169)

Устанавливает заданные вызываемые объекты для использования вместо собственных виртуальных методов перетаскивания элемента управления. Если вызываемый объект пуст, соответствующий ему виртуальный метод используется как обычно.
Аргументы для каждого вызываемого объекта должны быть точно такими же, как и соответствующие им виртуальные методы, которые будут:
- `drag_func` соответствует `_get_drag_data` и требует [Vector2](type-Vector2.md);
- `can_drop_func` соответствует `_can_drop_data` и требует как [Vector2](type-Vector2.md), так и [Variant](type-Variant.md);
- `drop_func` соответствует `_drop_data` и требует как [Vector2](type-Vector2.md), так и [Variant](type-Variant.md).

<a id="entry-d6231d40fbaa6f"></a>

### `set_drag_preview(control: Control) → void`

[control.cpp, строка 2889](../source/scene/2b7ba034670859.html#f191)

Показывает заданный элемент управления на указателе мыши. Хорошее время для вызова этого метода — в `_get_drag_data`. Элемент управления не должен находиться в дереве сцены. Вы не должны освобождать элемент управления и не должны сохранять ссылку на элемент управления после окончания перетаскивания. Он будет автоматически удален после завершения перетаскивания.



```gdscript
@export var color = Color(1, 0, 0, 1)

func _get_drag_data(position):
	# Используйте элемент управления, которого нет в дереве
	var cpb = ColorPickerButton.new()
	cpb.color = color
	cpb.size = Vector2(50, 50)
	set_drag_preview(cpb)
	return color
```




```csharp
[Export]
private Color _color = new Color(1, 0, 0, 1);

public override Variant _GetDragData(Vector2 atPosition)
{
	// Используйте элемент управления, которого нет в дереве
	var cpb = new ColorPickerButton();
	cpb.Color = _color;
	cpb.Size = new Vector2(50, 50);
	SetDragPreview(cpb);
	return _color;
}
```

<a id="entry-f4a01433604400"></a>

### `set_end(position: Vector2) → void`

[control.cpp, строка 871](../source/scene/2b7ba034670859.html#f46)

Устанавливает `offset_right` и `offset_bottom` одновременно.

<a id="entry-9972273cdb6aea"></a>

### `set_focus_neighbor(side: int, neighbor: NodePath) → void`

[control.cpp, строка 3256](../source/scene/2b7ba034670859.html#f210)

Аргумент `side` · Перечисление `Side`

Устанавливает соседа фокуса для указанного `Side` на [Control](type-Control.md) в `neighbor` пути узла. Метод установки для `focus_neighbor_bottom`, `focus_neighbor_left`, `focus_neighbor_right` и `focus_neighbor_top`.

<a id="entry-23bea9452e3c8e"></a>

### `set_global_position(position: Vector2, keep_offsets: bool = false) → void`

[control.cpp, строка 1496](../source/scene/2b7ba034670859.html#f68)

Устанавливает `global_position` на заданное `position`.
Если `keep_offsets` равно `true`, вместо смещений будут обновлены якоря элемента управления.

<a id="entry-102dd7d7d6ccba"></a>

### `set_offset(side: int, offset: float) → void`

[control.cpp, строка 830](../source/scene/2b7ba034670859.html#f41)

Аргумент `side` · Перечисление `Side`

Устанавливает смещение для указанного `Side` на `offset`. Метод установки для `offset_bottom`, `offset_left`, `offset_right` и `offset_top`.

<a id="entry-413f9f896382e5"></a>

### `set_offsets_preset(preset: int, resize_mode: int = 0, margin: int = 0) → void`

[control.cpp, строка 1263](../source/scene/2b7ba034670859.html#f61)

Аргумент `preset` · Перечисление `Control.LayoutPreset`

Аргумент `resize_mode` · Перечисление `Control.LayoutPresetMode`

Устанавливает смещения на `preset` из `Control.LayoutPreset`. Это код, эквивалентный использованию меню Layout в 2D-редакторе.
Используйте параметр `resize_mode` с константами из `Control.LayoutPresetMode`, чтобы лучше определить результирующий размер [Control](type-Control.md). Постоянный размер будет игнорироваться, если используется с предустановками, которые изменяют размер, например, `PRESET_LEFT_WIDE`.
Используйте параметр `margin`, чтобы определить зазор между [Control](type-Control.md) и краями.

<a id="entry-982f6cc426a5be"></a>

### `set_position(position: Vector2, keep_offsets: bool = false) → void`

[control.cpp, строка 1468](../source/scene/2b7ba034670859.html#f65)

Устанавливает `position` на заданное `position`.
Если `keep_offsets` равно `true`, то вместо смещений будут обновлены якоря элемента управления.

<a id="entry-88052c37f15d54"></a>

### `set_size(size: Vector2, keep_offsets: bool = false) → void`

[control.cpp, строка 1525](../source/scene/2b7ba034670859.html#f72)

Устанавливает размер (см. `size`).
Если `keep_offsets` равен `true`, вместо смещений будут обновлены якоря элемента управления.

<a id="entry-10bb9f51848fcc"></a>

### `update_maximum_size() → void`

[control.cpp, строка 1732](../source/scene/2b7ba034670859.html#f94)

Аннулирует кэш максимального размера в этом узле и в родительских узлах до верхнего уровня. Предназначен для использования с `get_maximum_size` при изменении возвращаемого значения. Установка `custom_maximum_size` напрямую автоматически вызывает этот метод.
**Примечание:** Вызов этого метода также вызывает `update_minimum_size`, поскольку на суммарный минимальный размер может повлиять изменение максимального размера.

<a id="entry-b82247b666589d"></a>

### `update_minimum_size() → void`

[control.cpp, строка 1893](../source/scene/2b7ba034670859.html#f104)

Аннулирует кэш минимального размера в этом узле и в родительских узлах до верхнего уровня. Предназначен для использования с `get_minimum_size` при изменении возвращаемого значения. Установка `custom_minimum_size` напрямую автоматически вызывает этот метод.

<a id="entry-08dd02fc676650"></a>

### `warp_mouse(position: Vector2) → void`

[control.cpp, строка 2654](../source/scene/2b7ba034670859.html#f165)

Перемещает курсор мыши в `position`, относительно `position` этого [Control](type-Control.md).
**Примечание:** `warp_mouse` поддерживается только в Windows, macOS и Linux. Он не действует на Android, iOS и Web.

## Свойства

<a id="entry-a586ea659c4aea"></a>

### `accessibility_controls_nodes`

Тип `NodePath[]` · Запись `set_accessibility_controls_nodes` · Чтение `get_accessibility_controls_nodes` · По умолчанию `[]`

Пути к узлам, которые контролируются данным узлом.

<a id="entry-5fec6ceee4ae53"></a>

### `accessibility_described_by_nodes`

Тип `NodePath[]` · Запись `set_accessibility_described_by_nodes` · Чтение `get_accessibility_described_by_nodes` · По умолчанию `[]`

Пути к узлам, описывающие данный узел.

<a id="entry-14b8edf59ccb7d"></a>

### `accessibility_description`

Тип `String` · Запись `set_accessibility_description` · Чтение `get_accessibility_description` · По умолчанию `""`

Удобочитаемое описание узла, которое передается вспомогательным приложениям.

<a id="entry-ef2a4db3b0e007"></a>

### `accessibility_flow_to_nodes`

Тип `NodePath[]` · Запись `set_accessibility_flow_to_nodes` · Чтение `get_accessibility_flow_to_nodes` · По умолчанию `[]`

Пути к узлам, в которые впадает данный узел.

<a id="entry-20af8e5216fc66"></a>

### `accessibility_labeled_by_nodes`

Тип `NodePath[]` · Запись `set_accessibility_labeled_by_nodes` · Чтение `get_accessibility_labeled_by_nodes` · По умолчанию `[]`

Пути к узлам, которые маркируют данный узел.

<a id="entry-0a52d78dbd9c7a"></a>

### `accessibility_live`

Тип `int` · Запись `set_accessibility_live` · Чтение `get_accessibility_live` · Перечисление `AccessibilityServer.AccessibilityLiveMode` · По умолчанию `0`

Режим обновления активной области. Активная область — это [Node](type-Node.md), который обновляется в результате внешнего события, когда фокус пользователя может быть в другом месте.

<a id="entry-c26063e247973e"></a>

### `accessibility_name`

Тип `String` · Запись `set_accessibility_name` · Чтение `get_accessibility_name` · По умолчанию `""`

Удобочитаемое имя узла, которое сообщается вспомогательным приложениям.

<a id="entry-af089df4744e1d"></a>

### `anchor_bottom`

Тип `float` · Запись `_set_anchor` · Чтение `get_anchor` · По умолчанию `0.0`

Прикрепляет нижний край узла к началу координат, центру или концу его родительского элемента управления. Изменяет способ обновления нижнего смещения при перемещении узла или изменении его размера. Для удобства можно использовать одну из констант `Anchor`.

<a id="entry-c51d16535f62eb"></a>

### `anchor_left`

Тип `float` · Запись `_set_anchor` · Чтение `get_anchor` · По умолчанию `0.0`

Привязывает левый край узла к началу координат, центру или концу его родительского элемента управления. Изменяет способ обновления левого смещения при перемещении узла или изменении размера. Для удобства можно использовать одну из констант `Anchor`.

<a id="entry-718604d545b48f"></a>

### `anchor_right`

Тип `float` · Запись `_set_anchor` · Чтение `get_anchor` · По умолчанию `0.0`

Привязывает правый край узла к началу координат, центру или концу его родительского элемента управления. Изменяет способ обновления правого смещения при перемещении узла или изменении его размера. Для удобства можно использовать одну из констант `Anchor`.

<a id="entry-88cf6951b1756d"></a>

### `anchor_top`

Тип `float` · Запись `_set_anchor` · Чтение `get_anchor` · По умолчанию `0.0`

Прикрепляет верхний край узла к началу координат, центру или концу его родительского элемента управления. Изменяет способ обновления верхнего смещения при перемещении узла или изменении его размера. Для удобства можно использовать одну из констант `Anchor`.

<a id="entry-f0b5966fd2244d"></a>

### `auto_translate`

Тип `bool` · Запись `set_auto_translate` · Чтение `is_auto_translating`

Включает/выключает автоматическую замену текста на переведенную версию в зависимости от текущей локали.

**deprecated** Вместо этого используйте `Node.auto_translate_mode` и `Node.can_auto_translate`.

<a id="entry-d9f7b0a7b24b87"></a>

### `clip_contents`

Тип `bool` · Запись `set_clip_contents` · Чтение `is_clipping_contents` · По умолчанию `false`

Включает, следует ли обрезать отрисовку дочерних элементов на основе [CanvasItem](type-CanvasItem.md) до прямоугольника этого элемента управления. Если `true`, части дочернего элемента, которые будут видны за пределами прямоугольника этого элемента управления, не будут отрисовываться и не будут получать входные данные.

<a id="entry-2c7febc30d23c4"></a>

### `custom_maximum_size`

Тип `Vector2` · Запись `set_custom_maximum_size` · Чтение `get_custom_maximum_size` · По умолчанию `Vector2(-1, -1)`

Максимальный размер ограничивающего прямоугольника этого элемента управления. Если задано значение больше или равное `(0, 0)`, ограничивающий прямоугольник узла никогда не превысит этот размер. Значение меньше `(0, 0)` означает отсутствие максимального размера.
**Примечание:** Окончательный эффективный максимальный размер может зависеть от размера родительского контейнера и распространяемых максимальных размеров. См. также: `get_combined_maximum_size`.
**Примечание:** Не все подтипы [Control](type-Control.md) корректно обрабатывают пользовательский максимальный размер, что может привести к неожиданному поведению, если содержимое элемента управления превышает этот размер.
**Примечание:** Это значение имеет приоритет над `custom_minimum_size`. Например, если вы установите `custom_maximum_size` равным `(100, 100)` и `custom_minimum_size` равным `(200, 200)`, результирующий размер будет `(100, 100)`.
**Примечание:** Рекомендуется использовать `get_bound_minimum_size` вместо `get_combined_minimum_size` при использовании этого свойства, поскольку первый учитывает ограничения максимального размера при вычислении минимального размера, а второй — нет.

<a id="entry-a0a14960869662"></a>

### `custom_minimum_size`

Тип `Vector2` · Запись `set_custom_minimum_size` · Чтение `get_custom_minimum_size` · По умолчанию `Vector2(0, 0)`

Минимальный размер ограничивающего прямоугольника узла. Если вы установите значение больше `(0, 0)`, ограничивающий прямоугольник узла всегда будет иметь как минимум этот размер. Обратите внимание, что для узлов [Control](type-Control.md) внутренний минимальный размер возвращается методом `get_minimum_size`. Он зависит от содержимого элемента управления, например, текста, текстур или блоков стилей. Фактический минимальный размер — это максимальное значение этого свойства и внутренний минимальный размер (см. `get_combined_minimum_size`).
**Примечание:** `custom_maximum_size` имеет приоритет над этим свойством. Например, если вы установите `custom_minimum_size` равным `(200, 200)` и `custom_maximum_size` равным `(100, 100)`, результирующий размер будет `(100, 100)`.

<a id="entry-437eed45b86e26"></a>

### `focus_behavior_recursive`

Тип `int` · Запись `set_focus_behavior_recursive` · Чтение `get_focus_behavior_recursive` · Перечисление `Control.FocusBehaviorRecursive` · По умолчанию `0`

Определяет, какие элементы управления могут быть сфокусированы вместе с `focus_mode`. См. `get_focus_mode_with_override`. Поскольку поведение по умолчанию — `FOCUS_BEHAVIOR_INHERITED`, это можно использовать для предотвращения фокусировки всех дочерних элементов управления.

<a id="entry-56f8355b279026"></a>

### `focus_mode`

Тип `int` · Запись `set_focus_mode` · Чтение `get_focus_mode` · Перечисление `Control.FocusMode` · По умолчанию `0`

Определяет, какие элементы управления могут быть сфокусированы. Только один элемент управления может быть сфокусирован одновременно, и сфокусированный элемент управления будет получать события клавиатуры, геймпада и мыши в `_gui_input`. Используйте `get_focus_mode_with_override`, чтобы определить, может ли элемент управления захватить фокус, поскольку `focus_behavior_recursive` также влияет на него. См. также `grab_focus`.

<a id="entry-2ca2a1b56b1ea2"></a>

### `focus_neighbor_bottom`

Тип `NodePath` · Запись `set_focus_neighbor` · Чтение `get_focus_neighbor` · По умолчанию `NodePath("")` · keywords `focus_neighbour_bottom`

Сообщает Godot, какому узлу следует передать фокус, если пользователь нажимает стрелку вниз на клавиатуре или вниз на геймпаде по умолчанию. Вы можете изменить клавишу, отредактировав действие ввода `ProjectSettings.input/ui_down`. Узел должен быть [Control](type-Control.md). Если это свойство не задано, Godot передаст фокус ближайшему [Control](type-Control.md) к нижней части этого.

<a id="entry-dad5ff32125209"></a>

### `focus_neighbor_left`

Тип `NodePath` · Запись `set_focus_neighbor` · Чтение `get_focus_neighbor` · По умолчанию `NodePath("")` · keywords `focus_neighbour_left`

Сообщает Godot, какому узлу следует передать фокус, если пользователь нажимает левую стрелку на клавиатуре или левую на геймпаде по умолчанию. Вы можете изменить клавишу, отредактировав действие ввода `ProjectSettings.input/ui_left`. Узел должен быть [Control](type-Control.md). Если это свойство не задано, Godot передаст фокус ближайшему [Control](type-Control.md) слева от этого.

<a id="entry-2a483d6fce7fb6"></a>

### `focus_neighbor_right`

Тип `NodePath` · Запись `set_focus_neighbor` · Чтение `get_focus_neighbor` · По умолчанию `NodePath("")` · keywords `focus_neighbour_right`

Сообщает Godot, какому узлу следует передать фокус, если пользователь нажимает стрелку вправо на клавиатуре или вправо на геймпаде по умолчанию. Вы можете изменить клавишу, отредактировав действие ввода `ProjectSettings.input/ui_right`. Узел должен быть [Control](type-Control.md). Если это свойство не задано, Godot передаст фокус ближайшему [Control](type-Control.md) справа от этого.

<a id="entry-b5699463dfe06d"></a>

### `focus_neighbor_top`

Тип `NodePath` · Запись `set_focus_neighbor` · Чтение `get_focus_neighbor` · По умолчанию `NodePath("")` · keywords `focus_neighbour_top`

Сообщает Godot, какому узлу следует передать фокус, если пользователь нажимает верхнюю стрелку на клавиатуре или верхнюю на геймпаде по умолчанию. Вы можете изменить клавишу, отредактировав действие ввода `ProjectSettings.input/ui_up`. Узел должен быть [Control](type-Control.md). Если это свойство не задано, Godot передаст фокус ближайшему [Control](type-Control.md) к верхней части этого.

<a id="entry-a0d08e578f0b93"></a>

### `focus_next`

Тип `NodePath` · Запись `set_focus_next` · Чтение `get_focus_next` · По умолчанию `NodePath("")`

Сообщает Godot, на какой узел следует направить фокус, если пользователь нажимает `Tab` на клавиатуре по умолчанию. Вы можете изменить клавишу, отредактировав действие ввода `ProjectSettings.input/ui_focus_next`. 
Если это свойство не задано, Godot выберет «лучшее предположение» на основе окружающих узлов в дереве сцены.

<a id="entry-82a2e30ca65a06"></a>

### `focus_previous`

Тип `NodePath` · Запись `set_focus_previous` · Чтение `get_focus_previous` · По умолчанию `NodePath("")`

Сообщает Godot, на какой узел следует направить фокус, если пользователь нажимает `Shift + Tab` на клавиатуре по умолчанию. Вы можете изменить клавишу, отредактировав действие ввода `ProjectSettings.input/ui_focus_prev`. 
Если это свойство не задано, Godot выберет «лучшее предположение» на основе окружающих узлов в дереве сцены.

<a id="entry-dd53d1f661f164"></a>

### `global_position`

Тип `Vector2` · Запись `_set_global_position` · Чтение `get_global_position`

Глобальное положение узла относительно мира (обычно по отношению к [CanvasLayer](type-CanvasLayer.md)).

<a id="entry-99d973c88d80bd"></a>

### `grow_horizontal`

Тип `int` · Запись `set_h_grow_direction` · Чтение `get_h_grow_direction` · Перечисление `Control.GrowDirection` · По умолчанию `1`

Controls the direction on the horizontal axis in which the control should grow if its horizontal minimum size is changed to be greater than its current size, as the control always has to be at least the minimum size.

<a id="entry-61010b6e6bf0bc"></a>

### `grow_vertical`

Тип `int` · Запись `set_v_grow_direction` · Чтение `get_v_grow_direction` · Перечисление `Control.GrowDirection` · По умолчанию `1`

Controls the direction on the vertical axis in which the control should grow if its vertical minimum size is changed to be greater than its current size, as the control always has to be at least the minimum size.

<a id="entry-f47e54251d2244"></a>

### `layout_direction`

Тип `int` · Запись `set_layout_direction` · Чтение `get_layout_direction` · Перечисление `Control.LayoutDirection` · По умолчанию `0`

Управляет направлением макета и направлением написания текста. Для некоторых языков (например, арабского и иврита) необходимы макеты справа налево. См. также `is_layout_rtl`.

<a id="entry-905b2ea1f24859"></a>

### `localize_numeral_system`

Тип `bool` · Запись `set_localize_numeral_system` · Чтение `is_localizing_numeral_system` · По умолчанию `true`

Если `true`, автоматически преобразует номера строк кода, индексы списков, значения [SpinBox](type-SpinBox.md) и [ProgressBar](type-ProgressBar.md) из западно-арабской системы счисления (0..9) в системы счисления, используемые в текущей локали.
**Примечание:** Числа в тексте не преобразуются автоматически, это можно сделать вручную, используя `TextServer.format_number`.

<a id="entry-827cc302a7a9d9"></a>

### `mouse_behavior_recursive`

Тип `int` · Запись `set_mouse_behavior_recursive` · Чтение `get_mouse_behavior_recursive` · Перечисление `Control.MouseBehaviorRecursive` · По умолчанию `0`

Определяет, какие элементы управления могут получать ввод мыши вместе с `mouse_filter`. См. `get_mouse_filter_with_override`. Поскольку поведение по умолчанию — `MOUSE_BEHAVIOR_INHERITED`, это можно использовать для предотвращения получения ввода мыши всеми дочерними элементами управления.

<a id="entry-930044eb81a4b0"></a>

### `mouse_default_cursor_shape`

Тип `int` · Запись `set_default_cursor_shape` · Чтение `get_default_cursor_shape` · Перечисление `Control.CursorShape` · По умолчанию `0`

Форма курсора по умолчанию для этого элемента управления. Полезно для плагинов Godot и приложений или игр, которые используют системные курсоры мыши.
**Примечание:** В Linux формы могут различаться в зависимости от темы курсора системы.

<a id="entry-ae32592b096a0c"></a>

### `mouse_filter`

Тип `int` · Запись `set_mouse_filter` · Чтение `get_mouse_filter` · Перечисление `Control.MouseFilter` · По умолчанию `0`

Определяет, какие элементы управления смогут получать события ввода с помощью кнопки мыши через `_gui_input` и сигналы `mouse_entered` и `mouse_exited`. Также определяет, как эти события должны распространяться. См. константы, чтобы узнать, что делает каждая из них. Используйте `get_mouse_filter_with_override`, чтобы определить, может ли элемент управления получать ввод с помощью мыши, поскольку `mouse_behavior_recursive` также влияет на него.

<a id="entry-7bfb84f9e692b4"></a>

### `mouse_force_pass_scroll_events`

Тип `bool` · Запись `set_force_pass_scroll_events` · Чтение `is_force_pass_scroll_events` · По умолчанию `true`

При включении события колеса прокрутки, обработанные `_gui_input`, будут передаваться родительскому элементу управления, даже если `mouse_filter` установлен на `MOUSE_FILTER_STOP`.
Вы должны отключить его в корне вашего пользовательского интерфейса, если вы не хотите, чтобы события прокрутки передавались в обработку `Node._unhandled_input`.
**Примечание:** Поскольку это свойство по умолчанию равно `true`, это позволяет вложенным прокручиваемым контейнерам работать из коробки.

<a id="entry-eb63b8559b8066"></a>

### `offset_bottom`

Тип `float` · Запись `set_offset` · Чтение `get_offset` · По умолчанию `0.0`

Расстояние между нижним краем узла и его родительским элементом управления, основанное на `anchor_bottom`.
Смещения часто контролируются одним или несколькими родительскими узлами [Container](type-Container.md), поэтому вам не следует изменять их вручную, если ваш узел является прямым потомком [Container](type-Container.md). Смещения обновляются автоматически при перемещении или изменении размера узла.

<a id="entry-7f5e376b61ade9"></a>

### `offset_left`

Тип `float` · Запись `set_offset` · Чтение `get_offset` · По умолчанию `0.0`

Расстояние между левым краем узла и его родительским элементом управления, основанное на `anchor_left`. 
Смещения часто контролируются одним или несколькими родительскими узлами [Container](type-Container.md), поэтому вам не следует изменять их вручную, если ваш узел является прямым потомком [Container](type-Container.md). Смещения обновляются автоматически при перемещении или изменении размера узла.

<a id="entry-f5c5ad9a2ce9de"></a>

### `offset_right`

Тип `float` · Запись `set_offset` · Чтение `get_offset` · По умолчанию `0.0`

Расстояние между правым краем узла и его родительским элементом управления, основанное на `anchor_right`. 
Смещения часто контролируются одним или несколькими родительскими узлами [Container](type-Container.md), поэтому вам не следует изменять их вручную, если ваш узел является прямым потомком [Container](type-Container.md). Смещения обновляются автоматически при перемещении или изменении размера узла.

<a id="entry-190d23b032dbfe"></a>

### `offset_top`

Тип `float` · Запись `set_offset` · Чтение `get_offset` · По умолчанию `0.0`

Расстояние между верхним краем узла и его родительским элементом управления, основанное на `anchor_top`.
Смещения часто контролируются одним или несколькими родительскими узлами [Container](type-Container.md), поэтому вам не следует изменять их вручную, если ваш узел является прямым потомком [Container](type-Container.md). Смещения обновляются автоматически при перемещении или изменении размера узла.

<a id="entry-386e1ec118a279"></a>

### `offset_transform_enabled`

Тип `bool` · Запись `set_offset_transform_enabled` · Чтение `is_offset_transform_enabled` · По умолчанию `false`

Если `true`, применяются все свойства преобразования смещения. В противном случае преобразование смещения не применяется, и свойства не оказывают никакого эффекта.

<a id="entry-8fe68f3ad3d7de"></a>

### `offset_transform_pivot`

Тип `Vector2` · Запись `set_offset_transform_pivot` · Чтение `get_offset_transform_pivot` · По умолчанию `Vector2(0, 0)`

Позиция опорной точки, используемая `offset_transform_rotation` и `offset_transform_scale`, измеряется в абсолютных единицах.
Конечная позиция опорной точки — это суммарное значение этого свойства и `offset_transform_pivot_ratio`.
Не оказывает никакого эффекта, если `offset_transform_enabled` не имеет значения `true`.

<a id="entry-f740a9ecf384d1"></a>

### `offset_transform_pivot_ratio`

Тип `Vector2` · Запись `set_offset_transform_pivot_ratio` · Чтение `get_offset_transform_pivot_ratio` · По умолчанию `Vector2(0.5, 0.5)`

Аналогично `offset_transform_pivot`, но выражено в единицах относительно [Control](type-Control.md) `size`, где `Vector2(0, 0)` — верхний левый угол этого элемента управления, а `Vector2(1, 1)` — его нижний правый угол.
Окончательная позиция точки опоры — это суммарное значение этого свойства и `offset_transform_pivot`.
Не оказывает никакого эффекта, если `offset_transform_enabled` не имеет значения `true`.

<a id="entry-41414c9b785960"></a>

### `offset_transform_position`

Тип `Vector2` · Запись `set_offset_transform_position` · Чтение `get_offset_transform_position` · По умолчанию `Vector2(0, 0)`

Смещение положения в абсолютных единицах. Итоговое смещение представляет собой суммарное значение этого свойства и `offset_transform_position_ratio`.
Не оказывает никакого эффекта, если `offset_transform_enabled` не имеет значения `true`.

<a id="entry-ca21170e9e2db4"></a>

### `offset_transform_position_ratio`

Тип `Vector2` · Запись `set_offset_transform_position_ratio` · Чтение `get_offset_transform_position_ratio` · По умолчанию `Vector2(0, 0)`

Аналогично `offset_transform_position`, но выражено в единицах относительно [Control](type-Control.md) `size`, где `Vector2(0, 0)` — верхний левый угол этого элемента управления, а `Vector2(1, 1)` — его нижний правый угол.
Итоговое смещение — это суммарное значение этого свойства и `offset_transform_position`.
Не оказывает никакого эффекта, если `offset_transform_enabled` не имеет значения `true`.

<a id="entry-61341cc399ebc9"></a>

### `offset_transform_rotation`

Тип `float` · Запись `set_offset_transform_rotation` · Чтение `get_offset_transform_rotation` · По умолчанию `0.0`

Смещение вращения. Точка опоры вращения определяется параметрами `offset_transform_pivot` и `offset_transform_pivot_ratio`.
Не оказывает никакого эффекта, если параметр `offset_transform_enabled` не имеет значения `true`.

<a id="entry-3b6e5ae51af5f9"></a>

### `offset_transform_scale`

Тип `Vector2` · Запись `set_offset_transform_scale` · Чтение `get_offset_transform_scale` · По умолчанию `Vector2(1, 1)`

Смещение масштаба. Опорная точка масштаба определяется параметрами `offset_transform_pivot` и `offset_transform_pivot_ratio`.
Не оказывает никакого эффекта, если параметр `offset_transform_enabled` не имеет значения `true`.

<a id="entry-a895a46bec51c4"></a>

### `offset_transform_visual_only`

Тип `bool` · Запись `set_offset_transform_visual_only` · Чтение `is_offset_transform_visual_only` · По умолчанию `true`

Если `true`, то смещение применяется только визуально и не влияет на ввод. Другими словами, этот элемент управления будет по-прежнему получать входные события в своем исходном местоположении до применения смещения.
Если `false`, то изменяется все преобразование этого элемента управления, и входные события будут регистрироваться там, где элемент управления находится визуально.
Не оказывает никакого эффекта, если `offset_transform_enabled` не имеет значения `true`.

<a id="entry-f3b676bf673813"></a>

### `physics_interpolation_mode`

Тип `int` · Запись `set_physics_interpolation_mode` · Чтение `get_physics_interpolation_mode` · Переопределяет `Node` · Перечисление `Node.PhysicsInterpolationMode` · По умолчанию `2`

Свойство унаследовано от [Node](type-Node.md). Здесь приведено значение для Control.

Режим интерполяции физики для данного узла. Действует только в том случае, если `ProjectSettings.physics/common/physics_interpolation` или `SceneTree.physics_interpolation` имеет значение `true`.
По умолчанию узлы наследуют режим интерполяции физики от своего родителя. Это свойство может включать или отключать интерполяцию физики индивидуально для каждого узла, независимо от режима интерполяции физики их родителей.
**Примечание:** В некоторых типах узлов, таких как [VehicleWheel3D](type-VehicleWheel3D.md), интерполяция физики отключена по умолчанию, поскольку они используют собственное решение.
**Примечание:** При телепортации узла в удалённое положение рекомендуется временно отключить интерполяцию с помощью `Node.reset_physics_interpolation` *после* перемещения узла. Это позволит избежать визуального перехода между старым и новым положением.

<a id="entry-03c7268aaa39ed"></a>

### `pivot_offset`

Тип `Vector2` · Запись `set_pivot_offset` · Чтение `get_pivot_offset` · По умолчанию `Vector2(0, 0)`

По умолчанию точкой опоры узла является его верхний левый угол. При изменении его `rotation` или `scale` он будет вращаться или масштабироваться вокруг этой точки опоры.
Фактическое смещение — это суммарное значение этого свойства и `pivot_offset_ratio`.

<a id="entry-be387173c0324f"></a>

### `pivot_offset_ratio`

Тип `Vector2` · Запись `set_pivot_offset_ratio` · Чтение `get_pivot_offset_ratio` · По умолчанию `Vector2(0, 0)`

Аналогично `pivot_offset`, но выражено в виде равномерного вектора, где `Vector2(0, 0)` — верхний левый угол этого элемента управления, а `Vector2(1, 1)` — его нижний правый угол. Установите это свойство в `Vector2(0.5, 0.5)`, чтобы выполнить поворот вокруг центра этого элемента управления.
Фактическое смещение — это суммарное значение этого свойства и `pivot_offset`.

<a id="entry-f9f73e2e142a3f"></a>

### `position`

Тип `Vector2` · Запись `_set_position` · Чтение `get_position` · По умолчанию `Vector2(0, 0)`

Положение узла относительно содержащего его узла. Соответствует верхнему левому углу прямоугольника. Свойство не зависит от `pivot_offset`.

<a id="entry-56038049ac7c13"></a>

### `propagate_maximum_size`

Тип `bool` · Запись `set_propagate_maximum_size` · Чтение `is_propagating_maximum_size` · По умолчанию `false`

Если `true`, дочерние элементы этого элемента управления будут использовать значение, возвращаемое `get_combined_maximum_size`, в своих собственных расчетах размера.

<a id="entry-60156d91126a74"></a>

### `rotation`

Тип `float` · Запись `set_rotation` · Чтение `get_rotation` · По умолчанию `0.0`

Вращение узла вокруг его опорной точки в радианах. См. `pivot_offset`, чтобы изменить положение опорной точки.
**Примечание:** Это свойство редактируется в инспекторе в градусах. Если вы хотите использовать градусы в скрипте, используйте `rotation_degrees`.

<a id="entry-bd666dbb6d0112"></a>

### `rotation_degrees`

Тип `float` · Запись `set_rotation_degrees` · Чтение `get_rotation_degrees`

Вспомогательное свойство для доступа к `rotation` в градусах вместо радиан.

<a id="entry-7d84d7ce9fb83a"></a>

### `scale`

Тип `Vector2` · Запись `set_scale` · Чтение `get_scale` · По умолчанию `Vector2(1, 1)`

Масштаб узла относительно его `size`. Измените это свойство, чтобы масштабировать узел вокруг его `pivot_offset`. Подсказка элемента управления также будет масштабироваться в соответствии с этим значением.
**Примечание:** Это свойство в основном предназначено для использования в целях анимации. Для поддержки нескольких разрешений в вашем проекте используйте соответствующий режим растяжения области просмотра, как описано в [документации](../manual/tutorials/rendering/multiple_resolutions.html), вместо того, чтобы масштабировать элементы управления по отдельности.
**Примечание:** `FontFile.oversampling` *не* учитывает [Control](type-Control.md) `scale`. Это означает, что масштабирование вверх/вниз приведет к тому, что растровые шрифты и растрированные (не MSDF) динамические шрифты будут выглядеть размытыми или пикселизированными. Чтобы текст оставался четким независимо от масштаба, можно включить рендеринг шрифта MSDF, включив `ProjectSettings.gui/theme/default_font_multichannel_signed_distance_field` (применяется только к шрифту проекта по умолчанию) или включив **Multichannel Signed Distance Field** в параметрах импорта DynamicFont для пользовательских шрифтов. В системных шрифтах `SystemFont.multichannel_signed_distance_field` можно включить в инспекторе.
**Примечание:** Если узел Control является дочерним элементом узла [Container](type-Container.md), масштаб будет сброшен до `Vector2(1, 1)` при создании экземпляра сцены. Чтобы задать масштаб элемента Control при его создании, подождите один кадр с помощью `await get_tree().process_frame`, а затем задайте его свойство `scale`.

<a id="entry-ed96ed4d2e47b6"></a>

### `shortcut_context`

Тип `Node` · Запись `set_shortcut_context` · Чтение `get_shortcut_context`

[Node](type-Node.md), который должен быть родителем сфокусированного [Control](type-Control.md), чтобы сочетание клавиш было активировано. Если `null`, сочетание клавиш может быть активировано, когда любой элемент управления находится в фокусе (глобальное сочетание клавиш). Это позволяет принимать сочетания клавиш только тогда, когда пользователь сфокусировал определенную область графического интерфейса.

<a id="entry-63160582f63405"></a>

### `size`

Тип `Vector2` · Запись `_set_size` · Чтение `get_size` · По умолчанию `Vector2(0, 0)`

Размер ограничивающего прямоугольника узла в системе координат узла. Узлы [Container](type-Container.md) обновляют это свойство автоматически.

<a id="entry-334fd647ff02d8"></a>

### `size_flags_horizontal`

Тип `int` · Запись `set_h_size_flags` · Чтение `get_h_size_flags` · Перечисление `Control.SizeFlags` · Битовая маска `true` · По умолчанию `1`

Сообщает родительским узлам [Container](type-Container.md), как они должны изменить размер и разместить узел на оси X. Используйте комбинацию констант `SizeFlags`, чтобы изменить флаги. Посмотрите константы, чтобы узнать, что делает каждая из них.

<a id="entry-8d00b8a987a01f"></a>

### `size_flags_stretch_ratio`

Тип `float` · Запись `set_stretch_ratio` · Чтение `get_stretch_ratio` · По умолчанию `1.0`

Если узел и хотя бы один из его соседей используют флаг размера `SIZE_EXPAND`, родительский [Container](type-Container.md) позволит ему занять больше или меньше места в зависимости от этого свойства. Если этот узел имеет коэффициент растяжения 2, а его сосед — коэффициент 1, этот узел займет две трети доступного пространства.

<a id="entry-e89628ccaf1ae6"></a>

### `size_flags_vertical`

Тип `int` · Запись `set_v_size_flags` · Чтение `get_v_size_flags` · Перечисление `Control.SizeFlags` · Битовая маска `true` · По умолчанию `1`

Сообщает родительским узлам [Container](type-Container.md), как они должны изменить размер и разместить узел на оси Y. Используйте комбинацию констант `SizeFlags`, чтобы изменить флаги. Посмотрите константы, чтобы узнать, что делает каждая из них.

<a id="entry-c8bd26b62b2b99"></a>

### `theme`

Тип `Theme` · Запись `set_theme` · Чтение `get_theme`

Ресурс [Theme](type-Theme.md), который использует этот узел и все его дочерние элементы [Control](type-Control.md) и [Window](type-Window.md). Если дочерний узел имеет свой собственный набор ресурсов [Theme](type-Theme.md), элементы темы объединяются с определениями дочернего элемента, имеющими более высокий приоритет.
**Примечание:** Стили [Window](type-Window.md) не будут иметь никакого эффекта, если окно не встроено.

<a id="entry-b012f48dccb33e"></a>

### `theme_type_variation`

Тип `StringName` · Запись `set_theme_type_variation` · Чтение `get_theme_type_variation` · По умолчанию `&""`

Имя вариации типа темы, используемой этим [Control](type-Control.md) для поиска собственных элементов темы. Если пусто, используется имя класса узла (например, `Button` для элемента управления [Button](type-Button.md)), а также имена классов всех родительских классов (в порядке наследования).
Если установлено, это свойство дает наивысший приоритет типу указанного имени. Этот тип, в свою очередь, может расширять другой тип, образуя цепочку зависимостей. См. `Theme.set_type_variation`. Если элемент темы не может быть найден с помощью этого типа или его базовых типов, поиск возвращается к именам классов.
**Примечание:** Для поиска собственных элементов [Control](type-Control.md) используйте различные методы `get_theme_*` без указания `theme_type`.
**Примечание:** Элементы темы ищутся в порядке дерева, от ветви к корню, где каждый узел [Control](type-Control.md) проверяется на предмет его свойства `theme`. Возвращается самое раннее совпадение с любым именем типа/класса. Тема уровня проекта и тема по умолчанию проверяются последними.

<a id="entry-ec064126375095"></a>

### `tooltip_auto_translate_mode`

Тип `int` · Запись `set_tooltip_auto_translate_mode` · Чтение `get_tooltip_auto_translate_mode` · Перечисление `Node.AutoTranslateMode` · По умолчанию `0`

Определяет, должен ли текст подсказки автоматически меняться на переведенную версию в зависимости от текущей локали. Использует тот же режим автоматического перевода, что и этот элемент управления, если задано значение `Node.AUTO_TRANSLATE_MODE_INHERIT`.
**Примечание:** Подсказки, настроенные с помощью `_make_custom_tooltip`, не используют этот режим автоматического перевода автоматически.

<a id="entry-91fb3d132e81ab"></a>

### `tooltip_text`

Тип `String` · Запись `set_tooltip_text` · Чтение `get_tooltip_text` · По умолчанию `""`

Текст подсказки по умолчанию. Подсказка появляется, когда курсор мыши пользователя остается неподвижным над этим элементом управления в течение нескольких секунд, при условии, что свойство `mouse_filter` не равно `MOUSE_FILTER_IGNORE`. Время, необходимое для появления подсказки, можно изменить с помощью настройки `ProjectSettings.gui/timers/tooltip_delay_sec`.
Эта строка является возвращаемым значением по умолчанию для `get_tooltip`. Переопределите `_get_tooltip` для динамической генерации текста подсказки. Переопределите `_make_custom_tooltip` для настройки пользовательского интерфейса и поведения подсказки.
Всплывающее окно подсказки будет использовать либо реализацию по умолчанию, либо пользовательскую, которую вы можете предоставить, переопределив `_make_custom_tooltip`. Подсказка по умолчанию включает [PopupPanel](type-PopupPanel.md) и [Label](type-Label.md), свойства темы которых можно настроить с помощью методов [Theme](type-Theme.md) с `"TooltipPanel"` и `"TooltipLabel"` соответственно. Например:



```gdscript
var style_box = StyleBoxFlat.new()
style_box.set_bg_color(Color(1, 1, 0))
style_box.set_border_width_all(2)
# Здесь мы предполагаем, что свойству `Theme` заранее назначена пользовательская тема.
theme.set_stylebox("panel", "TooltipPanel", style_box)
theme.set_color("font_color", "TooltipLabel", Color(0, 1, 1))
```




```csharp
var styleBox = new StyleBoxFlat();
styleBox.SetBgColor(new Color(1, 1, 0));
styleBox.SetBorderWidthAll(2);
// Здесь мы предполагаем, что свойству `Theme` заранее назначена пользовательская тема.
Theme.SetStyleBox("panel", "TooltipPanel", styleBox);
Theme.SetColor("font_color", "TooltipLabel", new Color(0, 1, 1));
```

<a id="entry-d45638f5e6c654"></a>

### `translation_context`

Тип `StringName` · Запись `set_translation_context` · Чтение `get_translation_context` · По умолчанию `&""`

Контекст перевода, используемый при переводе отображаемого текста этого элемента управления, если таковой имеется. Также используется при создании шаблонов перевода.

## Сигналы

<a id="entry-637c2f654ded47"></a>

### `focus_entered()`

Вызывается, когда узел получает фокус.

<a id="entry-f28d40f8b33a5b"></a>

### `focus_exited()`

Выдается, когда узел теряет фокус.

<a id="entry-d194dc700258c4"></a>

### `gui_input(event: InputEvent)`

[control.cpp, строка 2540](../source/scene/2b7ba034670859.html#f152)

Вызывается, когда узел получает [InputEvent](type-InputEvent.md).

<a id="entry-7a0fcde850d370"></a>

### `maximum_size_changed()`

Вызывается при изменении максимального размера узла.

<a id="entry-29c8c6bba57ac4"></a>

### `minimum_size_changed()`

Вызывается при изменении минимального размера узла.

<a id="entry-514c79594df1d8"></a>

### `mouse_entered()`

Вызывается, когда курсор мыши попадает в видимую область элемента управления (или любого дочернего элемента управления), которая не перекрыта другими элементами управления или окнами, при условии, что его `mouse_filter` позволяет событию достичь его, и независимо от того, находится ли он в фокусе в данный момент или нет.
**Примечание:** `CanvasItem.z_index` не влияет на то, какой элемент управления получает сигнал.

<a id="entry-ce0c850cc7e6b2"></a>

### `mouse_exited()`

Вызывается, когда курсор мыши покидает видимую область элемента управления (и всех дочерних элементов управления), которая не перекрыта другими элементами управления или окнами, при условии, что его `mouse_filter` позволяет событию достичь его, и независимо от того, находится ли он в фокусе в данный момент или нет.
**Примечание:** `CanvasItem.z_index` не влияет на то, какой элемент управления получает сигнал.
**Примечание:** Если вы хотите проверить, действительно ли мышь покинула область, игнорируя любые верхние узлы, вы можете использовать такой код:


```
func _on_mouse_exited():
	if not Rect2(Vector2(), size).has_point(get_local_mouse_position()):
		# Не зависает над областью.
```

<a id="entry-270700be3d9a0d"></a>

### `resized()`

Вызывается при изменении размера элемента управления.

<a id="entry-2adc0af8c2aa58"></a>

### `size_flags_changed()`

Выдается при изменении одного из флагов размера. См. `size_flags_horizontal` и `size_flags_vertical`.

<a id="entry-5e2303b90d6bc6"></a>

### `theme_changed()`

Вызывается при отправке уведомления `NOTIFICATION_THEME_CHANGED`.

## Константы и перечисления

<a id="entry-62930cab200f05"></a>

### `FOCUS_NONE`

Значение `0` · Перечисление `FocusMode`

Узел не может захватить фокус. Используйте с `focus_mode`.

<a id="entry-a76bdae41bca6e"></a>

### `FOCUS_CLICK`

Значение `1` · Перечисление `FocusMode`

Узел может захватывать фокус только по щелчкам мыши. Используйте с `focus_mode`.

<a id="entry-1560b3ca98b8f3"></a>

### `FOCUS_ALL`

Значение `2` · Перечисление `FocusMode`

Узел может захватывать фокус по щелчку мыши, используя стрелки и клавиши Tab на клавиатуре или кнопки D-pad на геймпаде. Используйте с `focus_mode`.

<a id="entry-b8c5cbec93231e"></a>

### `FOCUS_ACCESSIBILITY`

Значение `3` · Перечисление `FocusMode`

Узел может захватить фокус только когда активен экранный диктор. Используйте с `focus_mode`.

<a id="entry-6e5bb9b8b35cd5"></a>

### `FOCUS_BEHAVIOR_INHERITED`

Значение `0` · Перечисление `FocusBehaviorRecursive`

Наследует `focus_behavior_recursive` от родительского элемента управления. Если родительского элемента управления нет, это то же самое, что и `FOCUS_BEHAVIOR_ENABLED`.

<a id="entry-7e90b889e68b2c"></a>

### `FOCUS_BEHAVIOR_DISABLED`

Значение `1` · Перечисление `FocusBehaviorRecursive`

Предотвращает фокусировку элемента управления. `get_focus_mode_with_override` вернет `FOCUS_NONE`.

<a id="entry-d9cc11456c55de"></a>

### `FOCUS_BEHAVIOR_ENABLED`

Значение `2` · Перечисление `FocusBehaviorRecursive`

Позволяет фокусировать элемент управления в зависимости от `focus_mode`. Это можно использовать для игнорирования `focus_behavior_recursive` родительского элемента. `get_focus_mode_with_override` вернет `focus_mode`.

<a id="entry-530dfeb42eea9a"></a>

### `MOUSE_BEHAVIOR_INHERITED`

Значение `0` · Перечисление `MouseBehaviorRecursive`

Наследует `mouse_behavior_recursive` от родительского элемента управления. Если родительского элемента управления нет, это то же самое, что и `MOUSE_BEHAVIOR_ENABLED`.

<a id="entry-85a5f39ccbd2fd"></a>

### `MOUSE_BEHAVIOR_DISABLED`

Значение `1` · Перечисление `MouseBehaviorRecursive`

Запрещает элементу управления получать ввод с мыши. `get_mouse_filter_with_override` вернет `MOUSE_FILTER_IGNORE`.

<a id="entry-1ead068da229d8"></a>

### `MOUSE_BEHAVIOR_ENABLED`

Значение `2` · Перечисление `MouseBehaviorRecursive`

Позволяет элементу управления получать ввод с мыши в зависимости от `mouse_filter`. Это можно использовать для игнорирования `mouse_behavior_recursive` родительского элемента. `get_mouse_filter_with_override` вернет `mouse_filter`.

<a id="entry-2468e1f946ac98"></a>

### `NOTIFICATION_RESIZED`

Значение `40`

Отправляется, когда узел меняет размер. Используйте `size`, чтобы получить новый размер.

<a id="entry-ad9cea2ef4707e"></a>

### `NOTIFICATION_MOUSE_ENTER`

Значение `41`

Отправляется, когда курсор мыши попадает в видимую область элемента управления (или любого дочернего элемента управления), которая не перекрыта другими элементами управления или окнами, при условии, что его `mouse_filter` позволяет событию достичь его, и независимо от того, находится ли он в фокусе в данный момент или нет.
**Примечание:** `CanvasItem.z_index` не влияет на то, какой элемент управления получает уведомление.
См. также `NOTIFICATION_MOUSE_ENTER_SELF`.

<a id="entry-359d71891eb0c0"></a>

### `NOTIFICATION_MOUSE_EXIT`

Значение `42`

Отправляется, когда курсор мыши покидает видимую область элемента управления (и всех дочерних элементов управления), которая не перекрыта другими элементами управления или окнами, при условии, что его `mouse_filter` позволяет событию достичь его, и независимо от того, находится ли он в фокусе в данный момент или нет.
**Примечание:** `CanvasItem.z_index` не влияет на то, какой элемент управления получает уведомление.
См. также `NOTIFICATION_MOUSE_EXIT_SELF`.

<a id="entry-50280a2abd1594"></a>

### `NOTIFICATION_MOUSE_ENTER_SELF`

Значение `60`

Sent when the mouse cursor enters the control's visible area, that is not occluded behind other Controls or Windows, provided its `mouse_filter` lets the event reach it and regardless if it's currently focused or not.
**Note:** `CanvasItem.z_index` doesn't affect which Control receives the notification.
См. также `NOTIFICATION_MOUSE_ENTER`.

**experimental** Причина отправки данного уведомления может измениться в будущем.

<a id="entry-a44782debde20f"></a>

### `NOTIFICATION_MOUSE_EXIT_SELF`

Значение `61`

Отправляется, когда курсор мыши покидает видимую область элемента управления, которая не перекрыта другими элементами управления или окнами, при условии, что его `mouse_filter` позволяет событию достичь его, и независимо от того, находится ли он в фокусе в данный момент или нет.
**Примечание:** `CanvasItem.z_index` не влияет на то, какой элемент управления получит уведомление.
См. также `NOTIFICATION_MOUSE_EXIT`.

**experimental** Причина отправки данного уведомления может измениться в будущем.

<a id="entry-ddc9ef10f6b830"></a>

### `NOTIFICATION_FOCUS_ENTER`

Значение `43`

Отправляется, когда узел захватывает фокус.

<a id="entry-6f5945890aac77"></a>

### `NOTIFICATION_FOCUS_EXIT`

Значение `44`

Уведомление отправляется, когда узел теряет фокус.
Это уведомление отправляется в обратном порядке.

<a id="entry-33595ceb0bec86"></a>

### `NOTIFICATION_THEME_CHANGED`

Значение `45`

Отправляется, когда узлу необходимо обновить элементы темы. Это происходит в одном из следующих случаев:
- Свойство `theme` изменено на этом узле или любом из его предков.
- Свойство `theme_type_variation` изменено на этом узле.
- Изменено одно из переопределений свойств темы узла.
- Узел входит в дерево сцены.
**Примечание:** В качестве оптимизации это уведомление не будет отправлено из изменений, которые происходят, пока этот узел находится вне дерева сцены. Вместо этого все обновления элементов темы могут быть применены одновременно, когда узел входит в дерево сцены.
**Примечание:** Это уведомление получено вместе с `Node.NOTIFICATION_ENTER_TREE`, поэтому, если вы создаете сцену, дочерние узлы еще не будут инициализированы. Вы можете использовать его для настройки тем для этого узла, дочерних узлов, созданных из скрипта, или, если вы хотите получить доступ к дочерним узлам, добавленным в редакторе, убедитесь, что узел готов, используя `Node.is_node_ready`.


```
func _notification(what):
	if what == NOTIFICATION_THEME_CHANGED:
		if not is_node_ready():
			await ready # Дождитесь сигнала готовности.
		$Label.add_theme_color_override("font_color", Color.YELLOW)
```

<a id="entry-cd33c257f75c8c"></a>

### `NOTIFICATION_SCROLL_BEGIN`

Значение `47`

Отправляется, когда этот узел находится внутри [ScrollContainer](type-ScrollContainer.md), который начал прокручиваться при перетаскивании прокручиваемой области *с помощью события касания*. Это уведомление *не* отправляется при прокрутке путем перетаскивания полосы прокрутки, прокрутки колесиком мыши или прокрутки с помощью событий клавиатуры/геймпада.
**Примечание:** Этот сигнал выдается только на Android или iOS, или на настольных/веб-платформах, когда включен `ProjectSettings.input_devices/pointing/emulate_touch_from_mouse`.

<a id="entry-04c1f563987ed0"></a>

### `NOTIFICATION_SCROLL_END`

Значение `48`

Отправляется, когда этот узел находится внутри [ScrollContainer](type-ScrollContainer.md), который перестал прокручиваться при перетаскивании прокручиваемой области *событием касания*. Это уведомление *не* отправляется при прокрутке путем перетаскивания полосы прокрутки, прокрутки колесиком мыши или прокрутки с помощью событий клавиатуры/геймпада.
**Примечание:** Этот сигнал выдается только на Android или iOS, или на настольных/веб-платформах, когда включен `ProjectSettings.input_devices/pointing/emulate_touch_from_mouse`.

<a id="entry-b78574f99bdc32"></a>

### `NOTIFICATION_LAYOUT_DIRECTION_CHANGED`

Значение `49`

Отправляется, когда направление макета элемента управления изменяется с LTR или RTL или наоборот. Это уведомление распространяется на дочерние узлы Control в результате изменения `layout_direction`.

<a id="entry-62cee24ca3b15b"></a>

### `CURSOR_ARROW`

Значение `0` · Перечисление `CursorShape`

Показывать системный курсор мыши в виде стрелки, когда пользователь наводит курсор на узел. Использовать с `mouse_default_cursor_shape`.

<a id="entry-8a6938ad659011"></a>

### `CURSOR_IBEAM`

Значение `1` · Перечисление `CursorShape`

Показывать системный I-образный курсор мыши, когда пользователь наводит курсор на узел. I-образный указатель имеет форму, похожую на "I". Он сообщает пользователю, что он может выделить или вставить текст.

<a id="entry-6ad2da280f1e0b"></a>

### `CURSOR_POINTING_HAND`

Значение `2` · Перечисление `CursorShape`

Показывать курсор мыши в виде указывающей руки системы, когда пользователь наводит курсор на узел.

<a id="entry-429292f1c5e7e1"></a>

### `CURSOR_CROSS`

Значение `3` · Перечисление `CursorShape`

Показывать системный курсор мыши в виде крестика, когда пользователь наводит курсор на узел.

<a id="entry-8cd0e9ad257691"></a>

### `CURSOR_WAIT`

Значение `4` · Перечисление `CursorShape`

Показывать курсор мыши ожидания системы, когда пользователь наводит курсор на узел. Часто песочные часы.

<a id="entry-41ba345d96029e"></a>

### `CURSOR_BUSY`

Значение `5` · Перечисление `CursorShape`

Показывать занятый курсор мыши системы, когда пользователь наводит его на узел. Часто стрелка с маленькими песочными часами.

<a id="entry-1637da5347e233"></a>

### `CURSOR_DRAG`

Значение `6` · Перечисление `CursorShape`

Показывать системный курсор мыши для перетаскивания, часто сжатый кулак или символ креста, когда пользователь наводит курсор на узел. Он сообщает пользователю, что в данный момент он перетаскивает элемент, например узел в доке сцены.

<a id="entry-ee6df80f317665"></a>

### `CURSOR_CAN_DROP`

Значение `7` · Перечисление `CursorShape`

Показывать системный курсор мыши, когда пользователь наводит курсор на узел. Это может быть открытая ладонь. Он сообщает пользователю, что он может отпустить элемент, который он в данный момент захватывает, например, узел в доке сцены.

<a id="entry-f0112ba2517ed0"></a>

### `CURSOR_FORBIDDEN`

Значение `8` · Перечисление `CursorShape`

Показывать запрещенный системой курсор мыши, когда пользователь наводит его на узел. Часто перечеркнутый круг.

<a id="entry-28ebfffe7ed75f"></a>

### `CURSOR_VSIZE`

Значение `9` · Перечисление `CursorShape`

Показывать вертикальный курсор мыши системы изменения размера, когда пользователь наводит его на узел. Двунаправленная вертикальная стрелка. Она сообщает пользователю, что он может изменять размер окна или панели по вертикали.

<a id="entry-9f6c0d9c26452e"></a>

### `CURSOR_HSIZE`

Значение `10` · Перечисление `CursorShape`

Показывать горизонтальный курсор мыши системы изменения размера, когда пользователь наводит его на узел. Двунаправленная горизонтальная стрелка. Она сообщает пользователю, что он может изменять размер окна или панели по горизонтали.

<a id="entry-f4484dceeb1f9d"></a>

### `CURSOR_BDIAGSIZE`

Значение `11` · Перечисление `CursorShape`

Показывать курсор мыши для изменения размера окна системы, когда пользователь наводит его на узел. Курсор — это двунаправленная стрелка, которая идет из нижнего левого угла в верхний правый угол. Он сообщает пользователю, что он может изменять размер окна или панели как по горизонтали, так и по вертикали.

<a id="entry-464313268ae307"></a>

### `CURSOR_FDIAGSIZE`

Значение `12` · Перечисление `CursorShape`

Показывать курсор мыши для изменения размера окна системы, когда пользователь наводит его на узел. Курсор — это двунаправленная стрелка, которая идет из верхнего левого угла в нижний правый угол, противоположность `CURSOR_BDIAGSIZE`. Он сообщает пользователю, что он может изменять размер окна или панели как по горизонтали, так и по вертикали.

<a id="entry-a52c59ac91a9b5"></a>

### `CURSOR_MOVE`

Значение `13` · Перечисление `CursorShape`

Показывать курсор мыши перемещения системы, когда пользователь наводит его на узел. Он показывает 2 двунаправленные стрелки под углом 90 градусов. Он сообщает пользователю, что он может свободно перемещать элемент пользовательского интерфейса.

<a id="entry-bce44004d8f2a5"></a>

### `CURSOR_VSPLIT`

Значение `14` · Перечисление `CursorShape`

Показывать вертикальный разделенный курсор мыши системы, когда пользователь наводит курсор на узел. В Windows это то же самое, что и `CURSOR_VSIZE`.

<a id="entry-56435ab3f8c17b"></a>

### `CURSOR_HSPLIT`

Значение `15` · Перечисление `CursorShape`

Показывать горизонтальный разделенный курсор мыши системы, когда пользователь наводит курсор на узел. В Windows это то же самое, что и `CURSOR_HSIZE`.

<a id="entry-e626df33995fe0"></a>

### `CURSOR_HELP`

Значение `16` · Перечисление `CursorShape`

Показывать системную справку: курсор мыши при наведении на узел - вопросительный знак.

<a id="entry-0adafdc9e5a7f9"></a>

### `PRESET_TOP_LEFT`

Значение `0` · Перечисление `LayoutPreset`

Прикрепить все 4 якоря к верхнему левому углу границ родительского элемента управления. Использовать с `set_anchors_preset`.

<a id="entry-f3537e6ca50d53"></a>

### `PRESET_TOP_RIGHT`

Значение `1` · Перечисление `LayoutPreset`

Прикрепить все 4 якоря к правому верхнему краю границ родительского элемента управления. Использовать с `set_anchors_preset`.

<a id="entry-32b069b19fb2a0"></a>

### `PRESET_BOTTOM_LEFT`

Значение `2` · Перечисление `LayoutPreset`

Прикрепить все 4 якоря к нижнему левому углу границ родительского элемента управления. Использовать с `set_anchors_preset`.

<a id="entry-d77e2ba62719fb"></a>

### `PRESET_BOTTOM_RIGHT`

Значение `3` · Перечисление `LayoutPreset`

Прикрепить все 4 якоря к нижнему правому краю границ родительского элемента управления. Использовать с `set_anchors_preset`.

<a id="entry-410b75a9481447"></a>

### `PRESET_CENTER_LEFT`

Значение `4` · Перечисление `LayoutPreset`

Привязать все 4 якоря к центру левого края границ родительского элемента управления. Использовать с `set_anchors_preset`.

<a id="entry-aa69d79f058298"></a>

### `PRESET_CENTER_TOP`

Значение `5` · Перечисление `LayoutPreset`

Привяжите все 4 якоря к центру верхнего края границ родительского элемента управления. Используйте с `set_anchors_preset`.

<a id="entry-ebb85a83a9ae4d"></a>

### `PRESET_CENTER_RIGHT`

Значение `6` · Перечисление `LayoutPreset`

Привязать все 4 якоря к центру правого края границ родительского элемента управления. Использовать с `set_anchors_preset`.

<a id="entry-03919bf779d66d"></a>

### `PRESET_CENTER_BOTTOM`

Значение `7` · Перечисление `LayoutPreset`

Привяжите все 4 якоря к центру нижнего края границ родительского элемента управления. Используйте с `set_anchors_preset`.

<a id="entry-79e04be18c79e9"></a>

### `PRESET_CENTER`

Значение `8` · Перечисление `LayoutPreset`

Привязать все 4 якоря к центру границ родительского элемента управления. Использовать с `set_anchors_preset`.

<a id="entry-a44bbd87e835c2"></a>

### `PRESET_LEFT_WIDE`

Значение `9` · Перечисление `LayoutPreset`

Привязать все 4 якоря к левому краю родительского элемента управления. Левое смещение становится относительным к левому краю, а верхнее смещение — относительно верхнего левого угла родительского узла. Использовать с `set_anchors_preset`.

<a id="entry-a2b6a06335739a"></a>

### `PRESET_TOP_WIDE`

Значение `10` · Перечисление `LayoutPreset`

Привязать все 4 якоря к верхнему краю родительского элемента управления. Левое смещение становится относительно верхнего левого угла, верхнее смещение относительно верхнего края, а правое смещение относительно верхнего правого угла родительского узла. Использовать с `set_anchors_preset`.

<a id="entry-13ae7bfabf1877"></a>

### `PRESET_RIGHT_WIDE`

Значение `11` · Перечисление `LayoutPreset`

Привязать все 4 якоря к правому краю родительского элемента управления. Правое смещение становится относительным к правому краю, а верхнее смещение — относительно верхнего правого угла родителя узла. Использовать с `set_anchors_preset`.

<a id="entry-8d537abc835dca"></a>

### `PRESET_BOTTOM_WIDE`

Значение `12` · Перечисление `LayoutPreset`

Привязать все 4 якоря к нижнему краю родительского элемента управления. Левое смещение становится относительно нижнего левого угла, нижнее смещение относительно нижнего края, а правое смещение относительно нижнего правого угла родительского узла. Использовать с `set_anchors_preset`.

<a id="entry-9e337208115a9c"></a>

### `PRESET_VCENTER_WIDE`

Значение `13` · Перечисление `LayoutPreset`

Привяжите все 4 якоря к вертикальной линии, которая разрезает родительский элемент управления пополам. Используйте с `set_anchors_preset`.

<a id="entry-be3952cfe74330"></a>

### `PRESET_HCENTER_WIDE`

Значение `14` · Перечисление `LayoutPreset`

Привяжите все 4 якоря к горизонтальной линии, которая разрезает родительский элемент управления пополам. Используйте с `set_anchors_preset`.

<a id="entry-bf59bc3bf089e3"></a>

### `PRESET_FULL_RECT`

Значение `15` · Перечисление `LayoutPreset`

Привяжите все 4 якоря к соответствующим углам родительского элемента управления. Установите все 4 смещения на 0 после применения этого пресета, и [Control](type-Control.md) будет соответствовать своему родительскому элементу управления. Используйте с `set_anchors_preset`.

<a id="entry-94089c2864c2fb"></a>

### `PRESET_MODE_MINSIZE`

Значение `0` · Перечисление `LayoutPresetMode`

Размер элемента управления будет изменен до минимального.

<a id="entry-6918f8ec4f7cc2"></a>

### `PRESET_MODE_KEEP_WIDTH`

Значение `1` · Перечисление `LayoutPresetMode`

Ширина элемента управления не изменится.

<a id="entry-89c4aa6c16609a"></a>

### `PRESET_MODE_KEEP_HEIGHT`

Значение `2` · Перечисление `LayoutPresetMode`

Высота элемента управления не изменится.

<a id="entry-96ca61b2665ae8"></a>

### `PRESET_MODE_KEEP_SIZE`

Значение `3` · Перечисление `LayoutPresetMode`

Размер элемента управления не изменится.

<a id="entry-f1440f74160cdc"></a>

### `SIZE_SHRINK_BEGIN`

Значение `0` · Перечисление `SizeFlags` · Битовая маска `true`

Сообщает родительскому [Container](type-Container.md) о необходимости выровнять узел по его началу, либо по верхнему, либо по левому краю. Это взаимоисключающе с `SIZE_FILL` и другими флагами размера сжатия, но может использоваться с `SIZE_EXPAND` в некоторых контейнерах. Используйте с `size_flags_horizontal` и `size_flags_vertical`.
**Примечание:** Установка этого флага эквивалентна отсутствию флагов размера.

<a id="entry-7b8e71ea52f477"></a>

### `SIZE_FILL`

Значение `1` · Перечисление `SizeFlags` · Битовая маска `true`

Сообщает родительскому [Container](type-Container.md) расширить границы этого узла, чтобы заполнить все доступное пространство, не выталкивая другие узлы. Это взаимоисключающе с флагами размера сжатия. Используйте с `size_flags_horizontal` и `size_flags_vertical`.

<a id="entry-11e99633023cb5"></a>

### `SIZE_EXPAND`

Значение `2` · Перечисление `SizeFlags` · Битовая маска `true`

Сообщает родительскому [Container](type-Container.md) разрешить этому узлу занять все доступное пространство на помеченной вами оси. Если несколько соседних узлов настроены на расширение, они будут делить пространство на основе их коэффициента растяжения. См. `size_flags_stretch_ratio`. Используйте с `size_flags_horizontal` и `size_flags_vertical`.

<a id="entry-a0ef0faff4eaec"></a>

### `SIZE_EXPAND_FILL`

Значение `3` · Перечисление `SizeFlags` · Битовая маска `true`

Устанавливает флаги размера узла для заполнения и расширения. См. `SIZE_FILL` и `SIZE_EXPAND` для получения дополнительной информации.

<a id="entry-d16c057f812eff"></a>

### `SIZE_SHRINK_CENTER`

Значение `4` · Перечисление `SizeFlags` · Битовая маска `true`

Сообщает родительскому [Container](type-Container.md) центрировать узел в доступном пространстве. Является взаимоисключающим с `SIZE_FILL` и другими флагами размера сжатия, но может использоваться с `SIZE_EXPAND` в некоторых контейнерах. Используйте с `size_flags_horizontal` и `size_flags_vertical`.

<a id="entry-32df05cf171065"></a>

### `SIZE_SHRINK_END`

Значение `8` · Перечисление `SizeFlags` · Битовая маска `true`

Сообщает родительскому [Container](type-Container.md) о необходимости выровнять узел по его концу, либо по нижнему, либо по правому краю. Является взаимоисключающим с `SIZE_FILL` и другими флагами размера сжатия, но может использоваться с `SIZE_EXPAND` в некоторых контейнерах. Используйте с `size_flags_horizontal` и `size_flags_vertical`.

<a id="entry-0994d8dd48e6ef"></a>

### `MOUSE_FILTER_STOP`

Значение `0` · Перечисление `MouseFilter`

Элемент управления будет получать события ввода движения мыши и события ввода кнопки мыши, если щелкнуть по нему через `_gui_input`. Элемент управления также будет получать сигналы `mouse_entered` и `mouse_exited`. Эти события автоматически помечаются как обработанные и не будут распространяться дальше на другие элементы управления. Это также приводит к блокировке сигналов в других элементах управления.

<a id="entry-c7b06061c14205"></a>

### `MOUSE_FILTER_PASS`

Значение `1` · Перечисление `MouseFilter`

Элемент управления будет получать события ввода движения мыши и события ввода кнопки мыши, если на него нажато через `_gui_input`. Элемент управления также получит сигналы `mouse_entered` и `mouse_exited`.
Если этот элемент управления не обрабатывает событие, событие будет распространяться вверх к его родительскому элементу управления, если он есть. Событие всплывает вверх по иерархии узлов, пока не достигнет не-[CanvasItem](type-CanvasItem.md), элемента управления с `MOUSE_FILTER_STOP` или [CanvasItem](type-CanvasItem.md) с включенным `CanvasItem.top_level`. Это позволит сигналам срабатывать во всех элементах управления, которых он достигает. Если ни один элемент управления не обработал его, событие будет передано в `Node._shortcut_input` для дальнейшей обработки.

<a id="entry-3ad6a14d88a6f2"></a>

### `MOUSE_FILTER_IGNORE`

Значение `2` · Перечисление `MouseFilter`

Элемент управления не будет получать никаких событий ввода движения мыши или событий ввода кнопки мыши через `_gui_input`. Элемент управления также не будет получать сигналы `mouse_entered` или `mouse_exited`. Это не помешает другим элементам управления получать эти события или подавать сигналы. Проигнорированные события не будут обрабатываться автоматически. Если у дочернего элемента есть `MOUSE_FILTER_PASS` и этому элементу управления было передано событие, событие будет далее распространяться до родительского элемента управления.
**Примечание:** Если элемент управления получил `mouse_entered`, но не `mouse_exited`, изменение `mouse_filter` на `MOUSE_FILTER_IGNORE` приведет к испусканию `mouse_exited`.

<a id="entry-cc469e48aaec8d"></a>

### `GROW_DIRECTION_BEGIN`

Значение `0` · Перечисление `GrowDirection`

The control will grow to the left or top to make up if its minimum size is changed to be greater than its current size on the respective axis.

<a id="entry-0fecb44b5c05de"></a>

### `GROW_DIRECTION_END`

Значение `1` · Перечисление `GrowDirection`

The control will grow to the right or bottom to make up if its minimum size is changed to be greater than its current size on the respective axis.

<a id="entry-be66fab6b92de8"></a>

### `GROW_DIRECTION_BOTH`

Значение `2` · Перечисление `GrowDirection`

The control will grow in both directions equally to make up if its minimum size is changed to be greater than its current size.

<a id="entry-ba5d0b24bd5b8e"></a>

### `ANCHOR_BEGIN`

Значение `0` · Перечисление `Anchor`

Привязывает одну из 4 сторон якоря к началу координат `Rect` узла в левом верхнем углу. Используйте его с одной из переменных-членов `anchor_*`, например `anchor_left`. Чтобы изменить все 4 якоря одновременно, используйте `set_anchors_preset`.

<a id="entry-b2267dfc1f418c"></a>

### `ANCHOR_END`

Значение `1` · Перечисление `Anchor`

Привязывает одну из 4 сторон якоря к концу `Rect` узла в правом нижнем углу. Используйте его с одной из переменных-членов `anchor_*`, например `anchor_left`. Чтобы изменить все 4 якоря одновременно, используйте `set_anchors_preset`.

<a id="entry-d739ca353f6bdd"></a>

### `LAYOUT_DIRECTION_INHERITED`

Значение `0` · Перечисление `LayoutDirection`

Автоматическое направление макета, определяемое на основе направления макета родительского элемента управления.

<a id="entry-a5c273ba91cd82"></a>

### `LAYOUT_DIRECTION_APPLICATION_LOCALE`

Значение `1` · Перечисление `LayoutDirection`

Автоматическое направление макета, определяемое текущей локалью. Направление макета справа налево автоматически используется для языков, которым оно требуется, таких как арабский и иврит, но только если загружен допустимый файл перевода для данного языка (если только указанный язык не настроен как резервный в `ProjectSettings.internationalization/locale/fallback`). Для всех других языков (или если Godot не нашел допустимый файл перевода) используется направление макета слева направо. При использовании [TextServerFallback](type-TextServerFallback.md) (`ProjectSettings.internationalization/rendering/text_driver`) всегда используется направление макета слева направо независимо от языка. Направление макета справа налево также можно принудительно установить с помощью `ProjectSettings.internationalization/rendering/force_right_to_left_layout_direction`.

<a id="entry-600a1d70a2d02b"></a>

### `LAYOUT_DIRECTION_LTR`

Значение `2` · Перечисление `LayoutDirection`

Направление макета слева направо.

<a id="entry-8c84f7a3a62604"></a>

### `LAYOUT_DIRECTION_RTL`

Значение `3` · Перечисление `LayoutDirection`

Направление раскладки справа налево.

<a id="entry-fa6dcb9ecac04e"></a>

### `LAYOUT_DIRECTION_SYSTEM_LOCALE`

Значение `4` · Перечисление `LayoutDirection`

Автоматическое направление макета, определяемое системными настройками. Направление макета справа налево автоматически используется для языков, для которых оно требуется, например, для арабского и иврита, но только если загружен корректный файл перевода для данного языка. Для всех остальных языков (или если Godot не нашёл корректный файл перевода) используется направление макета слева направо. При использовании [TextServerFallback](type-TextServerFallback.md) (`ProjectSettings.internationalization/rendering/text_driver`) направление макета слева направо используется всегда, независимо от языка.

<a id="entry-b3a23efdfc98fe"></a>

### `LAYOUT_DIRECTION_MAX`

Значение `5` · Перечисление `LayoutDirection`

Представляет размер перечисления `LayoutDirection`.

<a id="entry-8d3be5a7a935e4"></a>

### `LAYOUT_DIRECTION_LOCALE`

Значение `1` · Перечисление `LayoutDirection`

**deprecated** Вместо этого используйте `LAYOUT_DIRECTION_APPLICATION_LOCALE`.

<a id="entry-3c8259a43bdc7e"></a>

### `TEXT_DIRECTION_INHERITED`

Значение `3` · Перечисление `TextDirection`

Направление написания текста совпадает с направлением макета.

<a id="entry-1913ddcb086c9e"></a>

### `TEXT_DIRECTION_AUTO`

Значение `0` · Перечисление `TextDirection`

Автоматическое направление написания текста, определяемое на основе текущей локали и содержимого текста.

<a id="entry-45443607ad741d"></a>

### `TEXT_DIRECTION_LTR`

Значение `1` · Перечисление `TextDirection`

Направление написания текста слева направо.

<a id="entry-eff682a8f591a7"></a>

### `TEXT_DIRECTION_RTL`

Значение `2` · Перечисление `TextDirection`

Направление текста справа налево.

## Дополнительные методы в дампе Windows

<a id="entry-b24e82c2ec7797"></a>

### `set_propagate_maximum_size(enable: bool) → void`

[control.cpp, строка 1702](../source/scene/2b7ba034670859.html#f91)

Записывает значение свойства `propagate_maximum_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-43dcea911db7bf"></a>

### `is_propagating_maximum_size() → bool`

[control.cpp, строка 1711](../source/scene/2b7ba034670859.html#f92)

Возвращает значение свойства `propagate_maximum_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-57a6d1d6930664"></a>

### `set_custom_maximum_size(size: Vector2) → void`

[control.cpp, строка 1784](../source/scene/2b7ba034670859.html#f96)

Записывает значение свойства `custom_maximum_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-65378f58b876c2"></a>

### `set_custom_minimum_size(size: Vector2) → void`

[control.cpp, строка 1942](../source/scene/2b7ba034670859.html#f107)

Записывает значение свойства `custom_minimum_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ecfc9913521f7f"></a>

### `set_rotation(radians: float) → void`

[control.cpp, строка 1634](../source/scene/2b7ba034670859.html#f82)

Записывает значение свойства `rotation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8a54c62bf0400c"></a>

### `set_rotation_degrees(degrees: float) → void`

[control.cpp, строка 1646](../source/scene/2b7ba034670859.html#f83)

Записывает значение свойства `rotation_degrees`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1ec71d75ee6449"></a>

### `set_scale(scale: Vector2) → void`

[control.cpp, строка 1610](../source/scene/2b7ba034670859.html#f80)

Записывает значение свойства `scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a93666b2b1c35c"></a>

### `set_pivot_offset(pivot_offset: Vector2) → void`

[control.cpp, строка 1678](../source/scene/2b7ba034670859.html#f88)

Записывает значение свойства `pivot_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a7a1ae8143a2c0"></a>

### `set_pivot_offset_ratio(ratio: Vector2) → void`

[control.cpp, строка 1661](../source/scene/2b7ba034670859.html#f86)

Записывает значение свойства `pivot_offset_ratio`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-00dc35fe223535"></a>

### `get_position() → Vector2`

[control.cpp, строка 1487](../source/scene/2b7ba034670859.html#f66)

Возвращает значение свойства `position`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a6aa39f0f65aba"></a>

### `get_size() → Vector2`

[control.cpp, строка 1563](../source/scene/2b7ba034670859.html#f73)

Возвращает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c3258c766a7352"></a>

### `get_rotation() → float`

[control.cpp, строка 1651](../source/scene/2b7ba034670859.html#f84)

Возвращает значение свойства `rotation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c851e5b0ec4425"></a>

### `get_rotation_degrees() → float`

[control.cpp, строка 1656](../source/scene/2b7ba034670859.html#f85)

Возвращает значение свойства `rotation_degrees`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c9bbbf68155d2e"></a>

### `get_scale() → Vector2`

[control.cpp, строка 1629](../source/scene/2b7ba034670859.html#f81)

Возвращает значение свойства `scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5c4b3915dff26f"></a>

### `get_pivot_offset() → Vector2`

[control.cpp, строка 1690](../source/scene/2b7ba034670859.html#f89)

Возвращает значение свойства `pivot_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-eb0dae0240ee02"></a>

### `get_pivot_offset_ratio() → Vector2`

[control.cpp, строка 1673](../source/scene/2b7ba034670859.html#f87)

Возвращает значение свойства `pivot_offset_ratio`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2cc865b3225e24"></a>

### `get_custom_maximum_size() → Vector2`

[control.cpp, строка 1808](../source/scene/2b7ba034670859.html#f97)

Возвращает значение свойства `custom_maximum_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c065a9df6b0df9"></a>

### `get_custom_minimum_size() → Vector2`

[control.cpp, строка 1958](../source/scene/2b7ba034670859.html#f108)

Возвращает значение свойства `custom_minimum_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3ec726cf6f1e1a"></a>

### `get_global_position() → Vector2`

[control.cpp, строка 1505](../source/scene/2b7ba034670859.html#f69)

Возвращает значение свойства `global_position`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b8c2efe8743ff6"></a>

### `set_focus_mode(mode: enum::Control.FocusMode) → void`

[control.cpp, строка 2903](../source/scene/2b7ba034670859.html#f193)

Записывает значение свойства `focus_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cb3e4a4f368000"></a>

### `get_focus_mode() → enum::Control.FocusMode`

[control.cpp, строка 2918](../source/scene/2b7ba034670859.html#f194)

Возвращает значение свойства `focus_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9de711271ceb5d"></a>

### `set_focus_behavior_recursive(focus_behavior_recursive: enum::Control.FocusBehaviorRecursive) → void`

[control.cpp, строка 2931](../source/scene/2b7ba034670859.html#f196)

Записывает значение свойства `focus_behavior_recursive`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f9e6f1811c6ef3"></a>

### `get_focus_behavior_recursive() → enum::Control.FocusBehaviorRecursive`

[control.cpp, строка 2942](../source/scene/2b7ba034670859.html#f197)

Возвращает значение свойства `focus_behavior_recursive`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fa4cc257560f8f"></a>

### `set_h_size_flags(flags: bitfield::Control.SizeFlags) → void`

[control.cpp, строка 2266](../source/scene/2b7ba034670859.html#f128)

Записывает значение свойства `size_flags_horizontal`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-48ce8e3c49189e"></a>

### `get_h_size_flags() → bitfield::Control.SizeFlags`

[control.cpp, строка 2275](../source/scene/2b7ba034670859.html#f129)

Возвращает значение свойства `size_flags_horizontal`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-713449e2605dc2"></a>

### `set_stretch_ratio(ratio: float) → void`

[control.cpp, строка 2294](../source/scene/2b7ba034670859.html#f132)

Записывает значение свойства `size_flags_stretch_ratio`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-62032035015425"></a>

### `get_stretch_ratio() → float`

[control.cpp, строка 2304](../source/scene/2b7ba034670859.html#f133)

Возвращает значение свойства `size_flags_stretch_ratio`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1c007ac4e6a661"></a>

### `set_v_size_flags(flags: bitfield::Control.SizeFlags) → void`

[control.cpp, строка 2280](../source/scene/2b7ba034670859.html#f130)

Записывает значение свойства `size_flags_vertical`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f6063626e273bf"></a>

### `get_v_size_flags() → bitfield::Control.SizeFlags`

[control.cpp, строка 2289](../source/scene/2b7ba034670859.html#f131)

Возвращает значение свойства `size_flags_vertical`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-aebf8b18d257eb"></a>

### `set_offset_transform_enabled(enabled: bool) → void`

[control.cpp, строка 2311](../source/scene/2b7ba034670859.html#f134)

Записывает значение свойства `offset_transform_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9a3896729d738c"></a>

### `is_offset_transform_enabled() → bool`

[control.cpp, строка 2329](../source/scene/2b7ba034670859.html#f135)

Возвращает значение свойства `offset_transform_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-274c24e9651f03"></a>

### `set_offset_transform_position(offset: Vector2) → void`

[control.cpp, строка 2333](../source/scene/2b7ba034670859.html#f136)

Записывает значение свойства `offset_transform_position`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0fcd91f3396c2e"></a>

### `get_offset_transform_position() → Vector2`

[control.cpp, строка 2350](../source/scene/2b7ba034670859.html#f137)

Возвращает значение свойства `offset_transform_position`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-df07d87a0ce16b"></a>

### `set_offset_transform_position_ratio(offset: Vector2) → void`

[control.cpp, строка 2358](../source/scene/2b7ba034670859.html#f138)

Записывает значение свойства `offset_transform_position_ratio`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e93e578c33adfc"></a>

### `get_offset_transform_position_ratio() → Vector2`

[control.cpp, строка 2375](../source/scene/2b7ba034670859.html#f139)

Возвращает значение свойства `offset_transform_position_ratio`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fb1de15084aa2b"></a>

### `set_offset_transform_scale(scale: Vector2) → void`

[control.cpp, строка 2383](../source/scene/2b7ba034670859.html#f140)

Записывает значение свойства `offset_transform_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ef2359f5511cba"></a>

### `get_offset_transform_scale() → Vector2`

[control.cpp, строка 2400](../source/scene/2b7ba034670859.html#f141)

Возвращает значение свойства `offset_transform_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-427437ff8bfb58"></a>

### `set_offset_transform_rotation(rotation: float) → void`

[control.cpp, строка 2408](../source/scene/2b7ba034670859.html#f142)

Записывает значение свойства `offset_transform_rotation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-daf807b4604efc"></a>

### `get_offset_transform_rotation() → float`

[control.cpp, строка 2425](../source/scene/2b7ba034670859.html#f143)

Возвращает значение свойства `offset_transform_rotation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0b7997242e527a"></a>

### `set_offset_transform_pivot(pivot: Vector2) → void`

[control.cpp, строка 2433](../source/scene/2b7ba034670859.html#f144)

Записывает значение свойства `offset_transform_pivot`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-84b15ad4957722"></a>

### `get_offset_transform_pivot() → Vector2`

[control.cpp, строка 2450](../source/scene/2b7ba034670859.html#f145)

Возвращает значение свойства `offset_transform_pivot`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-830984243b256f"></a>

### `set_offset_transform_pivot_ratio(pivot: Vector2) → void`

[control.cpp, строка 2458](../source/scene/2b7ba034670859.html#f146)

Записывает значение свойства `offset_transform_pivot_ratio`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-aad3284824bcd6"></a>

### `get_offset_transform_pivot_ratio() → Vector2`

[control.cpp, строка 2475](../source/scene/2b7ba034670859.html#f147)

Возвращает значение свойства `offset_transform_pivot_ratio`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c3ec364aa72cf9"></a>

### `set_offset_transform_visual_only(enabled: bool) → void`

[control.cpp, строка 2483](../source/scene/2b7ba034670859.html#f148)

Записывает значение свойства `offset_transform_visual_only`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-34334233dc970d"></a>

### `is_offset_transform_visual_only() → bool`

[control.cpp, строка 2500](../source/scene/2b7ba034670859.html#f149)

Возвращает значение свойства `offset_transform_visual_only`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b9377c4e3df47c"></a>

### `set_theme(theme: Theme) → void`

[control.cpp, строка 3622](../source/scene/2b7ba034670859.html#f234)

Записывает значение свойства `theme`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c49f18d0ae2b6b"></a>

### `get_theme() → Theme`

[control.cpp, строка 3654](../source/scene/2b7ba034670859.html#f235)

Возвращает значение свойства `theme`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c125f24390c70b"></a>

### `set_theme_type_variation(theme_type: StringName) → void`

[control.cpp, строка 3659](../source/scene/2b7ba034670859.html#f236)

Записывает значение свойства `theme_type_variation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-64a4d214defcd3"></a>

### `get_theme_type_variation() → StringName`

[control.cpp, строка 3670](../source/scene/2b7ba034670859.html#f237)

Возвращает значение свойства `theme_type_variation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c17fd6e1a35c2a"></a>

### `set_h_grow_direction(direction: enum::Control.GrowDirection) → void`

[control.cpp, строка 887](../source/scene/2b7ba034670859.html#f48)

Записывает значение свойства `grow_horizontal`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-17bddecb1857e8"></a>

### `get_h_grow_direction() → enum::Control.GrowDirection`

[control.cpp, строка 899](../source/scene/2b7ba034670859.html#f49)

Возвращает значение свойства `grow_horizontal`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c3cbb4b414d9b9"></a>

### `set_v_grow_direction(direction: enum::Control.GrowDirection) → void`

[control.cpp, строка 904](../source/scene/2b7ba034670859.html#f50)

Записывает значение свойства `grow_vertical`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-065b1d680fbed4"></a>

### `get_v_grow_direction() → enum::Control.GrowDirection`

[control.cpp, строка 916](../source/scene/2b7ba034670859.html#f51)

Возвращает значение свойства `grow_vertical`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-85c0004f4b0614"></a>

### `set_tooltip_auto_translate_mode(mode: enum::Node.AutoTranslateMode) → void`

[control.cpp, строка 4299](../source/scene/2b7ba034670859.html#f284)

Записывает значение свойства `tooltip_auto_translate_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c9adc2a7195049"></a>

### `get_tooltip_auto_translate_mode() → enum::Node.AutoTranslateMode`

[control.cpp, строка 4304](../source/scene/2b7ba034670859.html#f285)

Возвращает значение свойства `tooltip_auto_translate_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-774be86e39932b"></a>

### `set_tooltip_text(hint: String) → void`

[control.cpp, строка 4320](../source/scene/2b7ba034670859.html#f287)

Записывает значение свойства `tooltip_text`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0779f25f5fb104"></a>

### `get_tooltip_text() → String`

[control.cpp, строка 4326](../source/scene/2b7ba034670859.html#f288)

Возвращает значение свойства `tooltip_text`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f3f9d79004014c"></a>

### `set_translation_context(context: StringName) → void`

[control.cpp, строка 4331](../source/scene/2b7ba034670859.html#f289)

Записывает значение свойства `translation_context`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3fa959c1f32207"></a>

### `get_translation_context() → StringName`

[control.cpp, строка 4336](../source/scene/2b7ba034670859.html#f290)

Возвращает значение свойства `translation_context`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cbe038fb797ce0"></a>

### `set_default_cursor_shape(shape: enum::Control.CursorShape) → void`

[control.cpp, строка 3513](../source/scene/2b7ba034670859.html#f219)

Записывает значение свойства `mouse_default_cursor_shape`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-57bc04375d4b8a"></a>

### `get_default_cursor_shape() → enum::Control.CursorShape`

[control.cpp, строка 3533](../source/scene/2b7ba034670859.html#f220)

Возвращает значение свойства `mouse_default_cursor_shape`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-621e4e4bcdb10a"></a>

### `set_focus_next(next: NodePath) → void`

[control.cpp, строка 3268](../source/scene/2b7ba034670859.html#f212)

Записывает значение свойства `focus_next`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c265654ec308e3"></a>

### `get_focus_next() → NodePath`

[control.cpp, строка 3273](../source/scene/2b7ba034670859.html#f213)

Возвращает значение свойства `focus_next`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-78fb32987f3bc2"></a>

### `set_focus_previous(previous: NodePath) → void`

[control.cpp, строка 3278](../source/scene/2b7ba034670859.html#f214)

Записывает значение свойства `focus_previous`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9e83e7c0ffa2d7"></a>

### `get_focus_previous() → NodePath`

[control.cpp, строка 3283](../source/scene/2b7ba034670859.html#f215)

Возвращает значение свойства `focus_previous`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-50f37f801bc3f8"></a>

### `set_accessibility_name(name: String) → void`

[control.cpp, строка 2804](../source/scene/2b7ba034670859.html#f177)

Записывает значение свойства `accessibility_name`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ebab12e045ef28"></a>

### `get_accessibility_name() → String`

[control.cpp, строка 2813](../source/scene/2b7ba034670859.html#f178)

Возвращает значение свойства `accessibility_name`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b00bcebeefb53e"></a>

### `set_accessibility_description(description: String) → void`

[control.cpp, строка 2817](../source/scene/2b7ba034670859.html#f179)

Записывает значение свойства `accessibility_description`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7ab6fda563d2d6"></a>

### `get_accessibility_description() → String`

[control.cpp, строка 2825](../source/scene/2b7ba034670859.html#f180)

Возвращает значение свойства `accessibility_description`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-648f8ae4d09c43"></a>

### `set_accessibility_live(mode: enum::AccessibilityServer.AccessibilityLiveMode) → void`

[control.cpp, строка 2829](../source/scene/2b7ba034670859.html#f181)

Записывает значение свойства `accessibility_live`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9bac11819e699f"></a>

### `get_accessibility_live() → enum::AccessibilityServer.AccessibilityLiveMode`

[control.cpp, строка 2837](../source/scene/2b7ba034670859.html#f182)

Возвращает значение свойства `accessibility_live`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-998c03bc756c4b"></a>

### `set_accessibility_controls_nodes(node_path: typedarray::NodePath) → void`

[control.cpp, строка 2841](../source/scene/2b7ba034670859.html#f183)

Записывает значение свойства `accessibility_controls_nodes`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c7ef2d3101dc12"></a>

### `get_accessibility_controls_nodes() → typedarray::NodePath`

[control.cpp, строка 2849](../source/scene/2b7ba034670859.html#f184)

Возвращает значение свойства `accessibility_controls_nodes`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-92880feb6c4973"></a>

### `set_accessibility_described_by_nodes(node_path: typedarray::NodePath) → void`

[control.cpp, строка 2853](../source/scene/2b7ba034670859.html#f185)

Записывает значение свойства `accessibility_described_by_nodes`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6812e3bd26d76b"></a>

### `get_accessibility_described_by_nodes() → typedarray::NodePath`

[control.cpp, строка 2861](../source/scene/2b7ba034670859.html#f186)

Возвращает значение свойства `accessibility_described_by_nodes`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7a888bf74ba5fd"></a>

### `set_accessibility_labeled_by_nodes(node_path: typedarray::NodePath) → void`

[control.cpp, строка 2865](../source/scene/2b7ba034670859.html#f187)

Записывает значение свойства `accessibility_labeled_by_nodes`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-59004734ffa1ad"></a>

### `get_accessibility_labeled_by_nodes() → typedarray::NodePath`

[control.cpp, строка 2873](../source/scene/2b7ba034670859.html#f188)

Возвращает значение свойства `accessibility_labeled_by_nodes`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cb204bdd1ac62f"></a>

### `set_accessibility_flow_to_nodes(node_path: typedarray::NodePath) → void`

[control.cpp, строка 2877](../source/scene/2b7ba034670859.html#f189)

Записывает значение свойства `accessibility_flow_to_nodes`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d7ebcf4a938532"></a>

### `get_accessibility_flow_to_nodes() → typedarray::NodePath`

[control.cpp, строка 2885](../source/scene/2b7ba034670859.html#f190)

Возвращает значение свойства `accessibility_flow_to_nodes`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a080681d2e092f"></a>

### `set_mouse_filter(filter: enum::Control.MouseFilter) → void`

[control.cpp, строка 2559](../source/scene/2b7ba034670859.html#f155)

Записывает значение свойства `mouse_filter`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4e3d50c6eec277"></a>

### `get_mouse_filter() → enum::Control.MouseFilter`

[control.cpp, строка 2576](../source/scene/2b7ba034670859.html#f156)

Возвращает значение свойства `mouse_filter`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ff58333bd1d1c2"></a>

### `set_mouse_behavior_recursive(mouse_behavior_recursive: enum::Control.MouseBehaviorRecursive) → void`

[control.cpp, строка 2589](../source/scene/2b7ba034670859.html#f158)

Записывает значение свойства `mouse_behavior_recursive`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-33730bbd04bb91"></a>

### `get_mouse_behavior_recursive() → enum::Control.MouseBehaviorRecursive`

[control.cpp, строка 2599](../source/scene/2b7ba034670859.html#f159)

Возвращает значение свойства `mouse_behavior_recursive`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ec584c9f633571"></a>

### `set_force_pass_scroll_events(force_pass_scroll_events: bool) → void`

[control.cpp, строка 2644](../source/scene/2b7ba034670859.html#f163)

Записывает значение свойства `mouse_force_pass_scroll_events`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d903393d4c5862"></a>

### `is_force_pass_scroll_events() → bool`

[control.cpp, строка 2649](../source/scene/2b7ba034670859.html#f164)

Возвращает значение свойства `mouse_force_pass_scroll_events`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-da79459397d2c3"></a>

### `set_clip_contents(enable: bool) → void`

[control.cpp, строка 3561](../source/scene/2b7ba034670859.html#f224)

Записывает значение свойства `clip_contents`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ce92e17dfd252f"></a>

### `is_clipping_contents() → bool`

[control.cpp, строка 3570](../source/scene/2b7ba034670859.html#f225)

Возвращает значение свойства `clip_contents`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d9e9a0d14ebce5"></a>

### `set_shortcut_context(node: Node) → void`

[control.cpp, строка 2660](../source/scene/2b7ba034670859.html#f166)

Записывает значение свойства `shortcut_context`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-25efb31efb6e47"></a>

### `get_shortcut_context() → Node`

[control.cpp, строка 2669](../source/scene/2b7ba034670859.html#f167)

Возвращает значение свойства `shortcut_context`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-60307253009afb"></a>

### `set_layout_direction(direction: enum::Control.LayoutDirection) → void`

[control.cpp, строка 4176](../source/scene/2b7ba034670859.html#f277)

Записывает значение свойства `layout_direction`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a5788a17ad7c11"></a>

### `get_layout_direction() → enum::Control.LayoutDirection`

[control.cpp, строка 4188](../source/scene/2b7ba034670859.html#f278)

Возвращает значение свойства `layout_direction`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fc273765b5bdfd"></a>

### `set_auto_translate(enable: bool) → void`

[control.cpp, строка 4288](../source/scene/2b7ba034670859.html#f282)

Записывает значение свойства `auto_translate`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2ace949ce8658b"></a>

### `is_auto_translating() → bool`

[control.cpp, строка 4293](../source/scene/2b7ba034670859.html#f283)

Возвращает значение свойства `auto_translate`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a4f332e3fe3c47"></a>

### `set_localize_numeral_system(enable: bool) → void`

[control.cpp, строка 4271](../source/scene/2b7ba034670859.html#f280)

Записывает значение свойства `localize_numeral_system`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-310296b360741d"></a>

### `is_localizing_numeral_system() → bool`

[control.cpp, строка 4282](../source/scene/2b7ba034670859.html#f281)

Возвращает значение свойства `localize_numeral_system`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/control.compat.inc](../source/scene/e29cbe779583f3.html)
- [scene/gui/control.cpp](../source/scene/2b7ba034670859.html)
- [scene/gui/control.h](../source/scene/58dd60a2eef556.html)
