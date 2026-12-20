# GraphEdit

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/GraphEdit.xml)

Редактор графоподобных структур, использующий [GraphNode](type-GraphNode.md).

[GraphEdit](type-GraphEdit.md) предоставляет инструменты для создания, обработки и отображения различных графиков. Его основная цель в движке — питание систем визуального программирования, таких как визуальные шейдеры, но он также доступен для использования в пользовательских проектах.
[GraphEdit](type-GraphEdit.md) сам по себе является лишь пустым контейнером, представляющим бесконечную сетку, в которой могут быть размещены [GraphNode](type-GraphNode.md). Каждый [GraphNode](type-GraphNode.md) представляет собой узел в графике, отдельную единицу данных в связанной схеме. [GraphEdit](type-GraphEdit.md), в свою очередь, помогает контролировать различные взаимодействия с узлами и между узлами. Когда пользователь пытается подключить, отключить или удалить [GraphNode](type-GraphNode.md), в [GraphEdit](type-GraphEdit.md) выдается сигнал, но по умолчанию никаких действий не выполняется. Программист, использующий этот элемент управления, несет ответственность за реализацию необходимой логики для определения того, как должен обрабатываться каждый запрос.
**Производительность:** Настоятельно рекомендуется включить режим низкого использования процессора (см. `OS.low_processor_usage_mode`) при использовании GraphEdits.
**Примечание:** Имейте в виду, что `Node.get_children` также вернет узел уровня соединения с именем `_connection_layer` из-за технических ограничений. Это поведение может измениться в будущих выпусках.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-0b99a9c165e0c2"></a>

### `_get_connection_line(from_position: Vector2, to_position: Vector2) → PackedVector2Array`

Модификаторы `virtual const`

Виртуальный метод, который можно переопределить, чтобы настроить способ рисования соединений.

<a id="entry-5e6a15457d33b4"></a>

### `_is_in_input_hotzone(in_node: Object, in_port: int, mouse_position: Vector2) → bool`

Модификаторы `virtual`

Возвращает, находится ли `mouse_position` в зоне активного входа.
По умолчанию зона активного входа — это [Rect2](type-Rect2.md), расположенный таким образом, что его центр находится в `in_node`.`GraphNode.get_input_port_position`(`in_port`) (В случае выхода вместо этого вызовите `GraphNode.get_output_port_position`). Ширина зоны активного входа в два раза больше свойства темы `port_grab_distance_horizontal`, а ее высота в два раза больше `port_grab_distance_vertical`.
Ниже приведен пример кода, который поможет начать работу:


```
func _is_in_input_hotzone(in_node, in_port, mouse_position):
	var port_size = Vector2(get_theme_constant("port_grab_distance_horizontal"), get_theme_constant("port_grab_distance_vertical"))
	var port_pos = in_node.get_position() + in_node.get_input_port_position(in_port) - port_size / 2
	var rect = Rect2(port_pos, port_size)

	return rect.has_point(mouse_position)
```

<a id="entry-3326b944829419"></a>

### `_is_in_output_hotzone(in_node: Object, in_port: int, mouse_position: Vector2) → bool`

Модификаторы `virtual`

Возвращает, находится ли `mouse_position` в выходной горячей зоне. Для получения дополнительной информации о горячих зонах см. `_is_in_input_hotzone`.
Ниже приведен пример кода, который поможет начать работу:


```
func _is_in_output_hotzone(in_node, in_port, mouse_position):
	var port_size = Vector2(get_theme_constant("port_grab_distance_horizontal"), get_theme_constant("port_grab_distance_vertical"))
	var port_pos = in_node.get_position() + in_node.get_output_port_position(in_port) - port_size / 2
	var rect = Rect2(port_pos, port_size)

	return rect.has_point(mouse_position)
```

<a id="entry-93dd4dfb46567d"></a>

### `_is_node_hover_valid(from_node: StringName, from_port: int, to_node: StringName, to_port: int) → bool`

Модификаторы `virtual`

Этот виртуальный метод можно использовать для вставки дополнительного обнаружения ошибок, пока пользователь перетаскивает соединение через допустимый порт.
Верните `true`, если соединение действительно допустимо, или верните `false`, если соединение невозможно. Если соединение невозможно, то привязка к порту и, следовательно, запрос на соединение к этому порту не произойдет.
В этом примере соединение с тем же узлом подавляется:



```gdscript
func _is_node_hover_valid(from, from_port, to, to_port):
	return from != to
```




```csharp
public override bool _IsNodeHoverValid(StringName fromNode, int fromPort, StringName toNode, int toPort)
{
	return fromNode != toNode;
}
```

<a id="entry-130c882bbd7a7c"></a>

### `add_valid_connection_type(from_type: int, to_type: int) → void`

[graph_edit.cpp, строка 2641](../source/scene/56ff82391e27b0.html#f105)

Позволяет устанавливать соединение между двумя разными типами портов. Тип порта определяется индивидуально для левого и правого порта каждого слота с помощью метода `GraphNode.set_slot`.
См. также `is_valid_connection_type` и `remove_valid_connection_type`.

<a id="entry-fb317996ff1a0f"></a>

### `add_valid_left_disconnect_type(type: int) → void`

[graph_edit.cpp, строка 2530](../source/scene/56ff82391e27b0.html#f92)

Позволяет отключать узлы при перетаскивании из левого порта слота [GraphNode](type-GraphNode.md), если он имеет указанный тип. См. также `remove_valid_left_disconnect_type`.

<a id="entry-c147376aa4449e"></a>

### `add_valid_right_disconnect_type(type: int) → void`

[graph_edit.cpp, строка 2522](../source/scene/56ff82391e27b0.html#f90)

Позволяет отключать узлы при перетаскивании из правого порта слота [GraphNode](type-GraphNode.md), если он имеет указанный тип. См. также `remove_valid_right_disconnect_type`.

<a id="entry-e9f43cd45f5101"></a>

### `arrange_nodes() → void`

[graph_edit.cpp, строка 2960](../source/scene/56ff82391e27b0.html#f153)

Переупорядочивает выбранные узлы в макете, с минимальным количеством пересечений между соединениями и равномерным горизонтальным и вертикальным зазором между узлами.

<a id="entry-0750e6b891f754"></a>

### `attach_graph_element_to_frame(element: StringName, frame: StringName) → void`

[graph_edit.cpp, строка 2656](../source/scene/56ff82391e27b0.html#f108)

Прикрепляет `element` [GraphElement](type-GraphElement.md) к `frame` [GraphFrame](type-GraphFrame.md).

<a id="entry-dadc5ca831c8a8"></a>

### `clear_connections() → void`

[graph_edit.cpp, строка 2388](../source/scene/56ff82391e27b0.html#f74)

Удаляет все соединения между узлами.

<a id="entry-cf18e8e0caa9b6"></a>

### `connect_node(from_node: StringName, from_port: int, to_node: StringName, to_port: int, keep_alive: bool = false) → int`

[graph_edit.cpp, строка 258](../source/scene/56ff82391e27b0.html#f17)

Перечисление результата `Error`

Создайте соединение между `from_port` `from_node` [GraphNode](type-GraphNode.md) и `to_port` `to_node` [GraphNode](type-GraphNode.md). Если соединение уже существует, соединение не создается.
Соединения с `keep_alive`, установленным на `false`, могут быть удалены автоматически, если они недействительны во время перерисовки.

<a id="entry-fb09807a009325"></a>

### `detach_graph_element_from_frame(element: StringName) → void`

[graph_edit.cpp, строка 2670](../source/scene/56ff82391e27b0.html#f109)

Отсоединяет `element` [GraphElement](type-GraphElement.md) от [GraphFrame](type-GraphFrame.md), к которому он в данный момент прикреплен.

<a id="entry-1d807e3a20ad85"></a>

### `disconnect_node(from_node: StringName, from_port: int, to_node: StringName, to_port: int) → void`

[graph_edit.cpp, строка 314](../source/scene/56ff82391e27b0.html#f19)

Удаляет связь между `from_port` `from_node` [GraphNode](type-GraphNode.md) и `to_port` `to_node` [GraphNode](type-GraphNode.md). Если связь не существует, то связь не удаляется.

<a id="entry-5f7a69547bc317"></a>

### `force_connection_drag_end() → void`

[graph_edit.cpp, строка 2403](../source/scene/56ff82391e27b0.html#f75)

Завершает создание текущего соединения. Другими словами, если вы перетаскиваете соединение, вы можете использовать этот метод, чтобы прервать процесс и удалить линию, которая следовала за вашим курсором.
Лучше всего использовать его вместе с `connection_drag_started` и `connection_drag_ended` для добавления пользовательского поведения, например добавления узла с помощью сочетаний клавиш.
**Примечание:** Этот метод подавляет любые другие сигналы запроса на соединение, кроме `connection_drag_ended`.

<a id="entry-e61d72e5a2e64f"></a>

### `get_attached_nodes_of_frame(frame: StringName) → StringName[]`

[graph_edit.cpp, строка 2695](../source/scene/56ff82391e27b0.html#f111)

Возвращает массив имен узлов, прикрепленных к [GraphFrame](type-GraphFrame.md) с заданным именем.

<a id="entry-6105e5d75feeef"></a>

### `get_closest_connection_at_point(point: Vector2, max_distance: float = 4.0) → Dictionary`

[graph_edit.cpp, строка 1551](../source/scene/56ff82391e27b0.html#f59)

Модификаторы `const`

Возвращает ближайшее соединение в заданной точке в пространстве экрана. Если соединение не найдено в пределах `max_distance` пикселей, возвращается пустой [Dictionary](type-Dictionary.md).
Соединение представляется как [Dictionary](type-Dictionary.md) в виде:


```
{
	from_node: StringName,
	from_port: int,
	to_node: StringName,
	to_port: int,
	keep_alive: bool
}
```


Например, получение соединения в заданной позиции мыши может быть достигнуто следующим образом:



```gdscript
var connection = get_closest_connection_at_point(mouse_event.get_position())
```

<a id="entry-9eae987f61d10f"></a>

### `get_connection_count(from_node: StringName, from_port: int) → int`

[graph_edit.cpp, строка 342](../source/scene/56ff82391e27b0.html#f21)

Возвращает количество соединений из `from_port` `from_node`.

<a id="entry-1cb407fe195cf5"></a>

### `get_connection_line(from_node: Vector2, to_node: Vector2) → PackedVector2Array`

[graph_edit.cpp, строка 1526](../source/scene/56ff82391e27b0.html#f58)

Модификаторы `const`

Возвращает точки, которые составят связь между `from_node` и `to_node`.

<a id="entry-b4f0a8fca172e1"></a>

### `get_connection_list_from_node(node: StringName) → Dictionary[]`

Модификаторы `const`

Возвращает [Array](type-Array.md), содержащий список всех соединений для `node`.
Соединение представлено как [Dictionary](type-Dictionary.md) в форме:


```
{
	from_node: StringName,
	from_port: int,
	to_node: StringName,
	to_port: int,
	keep_alive: bool
}
```


**Пример:** Получить все соединения на определенном порту:


```
func get_connection_list_from_port(node, port):
	var connections = get_connection_list_from_node(node)
	var result = []
	for connection in connections:
		var dict = {}
		if connection["from_node"] == node and connection["from_port"] == port:
			dict["node"] = connection["to_node"]
			dict["port"] = connection["to_port"]
			dict["type"] = "левый"
			result.push_back(dict)
		elif connection["to_node"] == node and connection["to_port"] == port:
			dict["node"] = connection["from_node"]
			dict["port"] = connection["from_port"]
			dict["type"] = "правый"
			result.push_back(dict)
	return result
```

<a id="entry-022e5c97838215"></a>

### `get_connections_intersecting_with_rect(rect: Rect2) → Dictionary[]`

[graph_edit.cpp, строка 1574](../source/scene/56ff82391e27b0.html#f60)

Модификаторы `const`

Возвращает [Array](type-Array.md), содержащий список соединений, которые пересекаются с заданным [Rect2](type-Rect2.md).
Соединение представлено как [Dictionary](type-Dictionary.md) в форме:


```
{
	from_node: StringName,
	from_port: int,
	to_node: StringName,
	to_port: int,
	keep_alive: bool
}
```

<a id="entry-09c495eab1138b"></a>

### `get_element_frame(element: StringName) → GraphFrame`

[graph_edit.cpp, строка 2685](../source/scene/56ff82391e27b0.html#f110)

Возвращает [GraphFrame](type-GraphFrame.md), содержащий [GraphElement](type-GraphElement.md) с указанным именем.

<a id="entry-ad06402c7b665c"></a>

### `get_menu_hbox() → HBoxContainer`

[graph_edit.cpp, строка 2943](../source/scene/56ff82391e27b0.html#f149)

Получает [HBoxContainer](type-HBoxContainer.md), содержащий элементы управления масштабированием и привязкой к сетке в левом верхнем углу графика. Вы можете использовать этот метод для изменения положения панели инструментов или добавления к ней собственных элементов управления.
**Предупреждение:** Это обязательный внутренний узел, его удаление и освобождение может привести к сбою. Если вы хотите скрыть его или любой из его дочерних элементов, используйте их свойство `CanvasItem.visible`.

<a id="entry-4b6a3506960a20"></a>

### `is_node_connected(from_node: StringName, from_port: int, to_node: StringName, to_port: int) → bool`

[graph_edit.cpp, строка 304](../source/scene/56ff82391e27b0.html#f18)

Возвращает `true`, если `from_port` узла `from_node` [GraphNode](type-GraphNode.md) подключен к `to_port` узла `to_node` [GraphNode](type-GraphNode.md).

<a id="entry-b3407625a9722c"></a>

### `is_valid_connection_type(from_type: int, to_type: int) → bool`

[graph_edit.cpp, строка 2651](../source/scene/56ff82391e27b0.html#f107)

Модификаторы `const`

Возвращает, возможно ли установить соединение между двумя разными типами портов. Тип порта определяется индивидуально для левого и правого порта каждого слота с помощью метода `GraphNode.set_slot`.
См. также `add_valid_connection_type` и `remove_valid_connection_type`.

<a id="entry-acd70215dfdc08"></a>

### `remove_valid_connection_type(from_type: int, to_type: int) → void`

[graph_edit.cpp, строка 2646](../source/scene/56ff82391e27b0.html#f106)

Запрещает соединение между двумя различными типами портов, ранее разрешенными `add_valid_connection_type`. Тип порта определяется индивидуально для левого и правого порта каждого слота с помощью метода `GraphNode.set_slot`.
См. также `is_valid_connection_type`.

<a id="entry-90b3bca70f610d"></a>

### `remove_valid_left_disconnect_type(type: int) → void`

[graph_edit.cpp, строка 2534](../source/scene/56ff82391e27b0.html#f93)

Запрещает отключать узлы при перетаскивании из левого порта слота [GraphNode](type-GraphNode.md), если он имеет указанный тип. Используйте это для запрета, отключений, ранее разрешенного с помощью `add_valid_left_disconnect_type`.

<a id="entry-d8bfc7e3e6832b"></a>

### `remove_valid_right_disconnect_type(type: int) → void`

[graph_edit.cpp, строка 2526](../source/scene/56ff82391e27b0.html#f91)

Запрещает отключать узлы при перетаскивании из правого порта слота [GraphNode](type-GraphNode.md), если он имеет указанный тип. Используйте это для запрета отключений, ранее разрешенного с помощью `add_valid_right_disconnect_type`.

<a id="entry-7b2050fdcd36ef"></a>

### `set_connection_activity(from_node: StringName, from_port: int, to_node: StringName, to_port: int, amount: float) → void`

[graph_edit.cpp, строка 2354](../source/scene/56ff82391e27b0.html#f72)

Устанавливает окраску соединения между `from_node` `from_port` и `to_node` `to_port` с цветом, предоставленным в свойстве темы `activity`. Цвет линейно интерполируется между цветом соединения и цветом активности с использованием `amount` в качестве веса.

<a id="entry-f91cad916ee153"></a>

### `set_selected(node: Node) → void`

[graph_edit.cpp, строка 1971](../source/scene/56ff82391e27b0.html#f67)

Устанавливает указанный `node` как выбранный.

## Свойства

<a id="entry-d9f7b0a7b24b87"></a>

### `clip_contents`

Тип `bool` · Запись `set_clip_contents` · Чтение `is_clipping_contents` · Переопределяет `Control` · По умолчанию `true`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для GraphEdit.

Включает, следует ли обрезать отрисовку дочерних элементов на основе [CanvasItem](type-CanvasItem.md) до прямоугольника этого элемента управления. Если `true`, части дочернего элемента, которые будут видны за пределами прямоугольника этого элемента управления, не будут отрисовываться и не будут получать входные данные.

<a id="entry-273f1093cc7781"></a>

### `connection_lines_antialiased`

Тип `bool` · Запись `set_connection_lines_antialiased` · Чтение `is_connection_lines_antialiased` · По умолчанию `true`

Если `true`, линии между узлами будут использовать сглаживание.

<a id="entry-105692944fe0bb"></a>

### `connection_lines_curvature`

Тип `float` · Запись `set_connection_lines_curvature` · Чтение `get_connection_lines_curvature` · По умолчанию `0.5`

Кривизна линий между узлами. 0 приводит к прямым линиям.

<a id="entry-5beca32481af1f"></a>

### `connection_lines_thickness`

Тип `float` · Запись `set_connection_lines_thickness` · Чтение `get_connection_lines_thickness` · По умолчанию `4.0`

Толщина линий между узлами.

<a id="entry-29069025fbe285"></a>

### `connections`

Тип `Dictionary[]` · Запись `set_connections` · Чтение `get_connection_list` · По умолчанию `[]`

Связи между [GraphNode](type-GraphNode.md).
Связь представлена как [Dictionary](type-Dictionary.md) в форме:


```
{
	from_node: StringName,
	from_port: int,
	to_node: StringName,
	to_port: int,
	keep_alive: bool
}
```


Связи с `keep_alive`, установленным на `false`, могут быть удалены автоматически, если они недействительны во время перерисовки.

<a id="entry-56f8355b279026"></a>

### `focus_mode`

Тип `int` · Запись `set_focus_mode` · Чтение `get_focus_mode` · Переопределяет `Control` · Перечисление `Control.FocusMode` · По умолчанию `2`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для GraphEdit.

Определяет, какие элементы управления могут быть сфокусированы. Только один элемент управления может быть сфокусирован одновременно, и сфокусированный элемент управления будет получать события клавиатуры, геймпада и мыши в `_gui_input`. Используйте `get_focus_mode_with_override`, чтобы определить, может ли элемент управления захватить фокус, поскольку `focus_behavior_recursive` также влияет на него. См. также `grab_focus`.

<a id="entry-c7d5edbe7056ac"></a>

### `grid_pattern`

Тип `int` · Запись `set_grid_pattern` · Чтение `get_grid_pattern` · Перечисление `GraphEdit.GridPattern` · По умолчанию `0`

Узор, используемый для рисования сетки.

<a id="entry-4cd24f5c5284d6"></a>

### `minimap_enabled`

Тип `bool` · Запись `set_minimap_enabled` · Чтение `is_minimap_enabled` · По умолчанию `true`

Если `true`, мини-карта видна.

<a id="entry-af792b35493f21"></a>

### `minimap_opacity`

Тип `float` · Запись `set_minimap_opacity` · Чтение `get_minimap_opacity` · По умолчанию `0.65`

Непрозрачность прямоугольника миникарты.

<a id="entry-587a4dc85e34ef"></a>

### `minimap_size`

Тип `Vector2` · Запись `set_minimap_size` · Чтение `get_minimap_size` · По умолчанию `Vector2(240, 160)`

Размер прямоугольника миникарты. Сама карта основана на размере области сетки и масштабируется, чтобы вписаться в этот прямоугольник.

<a id="entry-7a97ac763d0590"></a>

### `panning_scheme`

Тип `int` · Запись `set_panning_scheme` · Чтение `get_panning_scheme` · Перечисление `GraphEdit.PanningScheme` · По умолчанию `0`

Определяет схему управления панорамированием с помощью колесика мыши.

<a id="entry-6c431a05ff94fd"></a>

### `right_disconnects`

Тип `bool` · Запись `set_right_disconnects` · Чтение `is_right_disconnects_enabled` · По умолчанию `false`

Если `true`, позволяет отключать существующие соединения в GraphEdit путем перетаскивания правого конца.

<a id="entry-bb46ca0b385223"></a>

### `scroll_offset`

Тип `Vector2` · Запись `set_scroll_offset` · Чтение `get_scroll_offset` · По умолчанию `Vector2(0, 0)`

Смещение прокрутки.

<a id="entry-edfe331e503501"></a>

### `show_arrange_button`

Тип `bool` · Запись `set_show_arrange_button` · Чтение `is_showing_arrange_button` · По умолчанию `true`

Если `true`, кнопка для автоматического упорядочивания узлов графа будет видна.

<a id="entry-44a0d825aa4f56"></a>

### `show_grid`

Тип `bool` · Запись `set_show_grid` · Чтение `is_showing_grid` · По умолчанию `true`

Если `true`, сетка видна.

<a id="entry-d68e8961d2f168"></a>

### `show_grid_buttons`

Тип `bool` · Запись `set_show_grid_buttons` · Чтение `is_showing_grid_buttons` · По умолчанию `true`

Если `true`, то видны кнопки, позволяющие настраивать параметры сетки и привязки.

<a id="entry-e3fb3b07f6b36e"></a>

### `show_menu`

Тип `bool` · Запись `set_show_menu` · Чтение `is_showing_menu` · По умолчанию `true`

Если `true`, панель инструментов меню видна.

<a id="entry-6147d3636906ce"></a>

### `show_minimap_button`

Тип `bool` · Запись `set_show_minimap_button` · Чтение `is_showing_minimap_button` · По умолчанию `true`

Если `true`, кнопка переключения мини-карты будет видна.

<a id="entry-ae7817bc2eb498"></a>

### `show_zoom_buttons`

Тип `bool` · Запись `set_show_zoom_buttons` · Чтение `is_showing_zoom_buttons` · По умолчанию `true`

Если `true`, видны кнопки, позволяющие изменять и сбрасывать уровень масштабирования.

<a id="entry-8b43a4ce79cc63"></a>

### `show_zoom_label`

Тип `bool` · Запись `set_show_zoom_label` · Чтение `is_showing_zoom_label` · По умолчанию `false`

Если `true`, то виден текст с текущим уровнем масштабирования. Уровень масштабирования отображается в процентах.

<a id="entry-ad3f26f5efbc57"></a>

### `snapping_distance`

Тип `int` · Запись `set_snapping_distance` · Чтение `get_snapping_distance` · По умолчанию `20`

Расстояние привязки в пикселях, также определяет расстояние между линиями сетки.

<a id="entry-0440204228583b"></a>

### `snapping_enabled`

Тип `bool` · Запись `set_snapping_enabled` · Чтение `is_snapping_enabled` · По умолчанию `true`

Если `true`, включает привязку.

<a id="entry-15ebf04d10aa52"></a>

### `type_names`

Тип `Dictionary` · Запись `set_type_names` · Чтение `get_type_names` · По умолчанию `{}`

[Dictionary](type-Dictionary.md) удобочитаемых названий типов портов.

<a id="entry-0b390e4d8567f6"></a>

### `zoom`

Тип `float` · Запись `set_zoom` · Чтение `get_zoom` · По умолчанию `1.0`

Текущее значение масштабирования.

<a id="entry-23e90d655a047e"></a>

### `zoom_max`

Тип `float` · Запись `set_zoom_max` · Чтение `get_zoom_max` · По умолчанию `2.0736003`

Максимальный предел масштабирования.

<a id="entry-007eaf38b8e4c6"></a>

### `zoom_min`

Тип `float` · Запись `set_zoom_min` · Чтение `get_zoom_min` · По умолчанию `0.23256795`

Минимальный предел масштабирования.

<a id="entry-fd658a9dad859c"></a>

### `zoom_step`

Тип `float` · Запись `set_zoom_step` · Чтение `get_zoom_step` · По умолчанию `1.2`

Шаг каждого уровня масштабирования.

## Элементы темы

<a id="entry-07bd52594912c5"></a>

### `activity`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

Цвет линии соединения интерполируется на основе значения активности соединения (см. `set_connection_activity`).

<a id="entry-645b67a2d643f8"></a>

### `connection_hover_tint_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0, 0, 0, 0.3)`

Цвет, который смешивается с соединительной линией при наведении на нее курсора мыши.

<a id="entry-1fb1dabcfecdfa"></a>

### `connection_rim_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.1, 0.1, 0.1, 0.6)`

Цвет ободка вокруг каждой соединительной линии используется для того, чтобы сделать пересекающиеся линии более различимыми.

<a id="entry-5245d02e664629"></a>

### `connection_valid_target_tint_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 0.4)`

Цвет, который смешивается с линией соединения, когда текущее перетаскиваемое соединение наводится на допустимый целевой порт.

<a id="entry-11d8ba7f8d70a3"></a>

### `grid_major`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 0.2)`

Цвет основных линий/точек сетки.

<a id="entry-7397e2b7fceb20"></a>

### `grid_minor`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 0.05)`

Цвет второстепенных линий/точек сетки.

<a id="entry-81065d7d7ff5b0"></a>

### `selection_fill`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 0.3)`

Цвет заливки прямоугольника выделения.

<a id="entry-3a3b05e10d639a"></a>

### `selection_stroke`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 0.8)`

Цвет контура прямоугольника выделения.

<a id="entry-6e22ed3e23a91c"></a>

### `connection_hover_thickness`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Расширяет линию соединения при наведении курсора мыши на определенный процент. Значение `0` отключает подсветку. Значение `100` удваивает ширину линии.

<a id="entry-78a1b66408fbf4"></a>

### `port_hotzone_inner_extent`

Категория темы `constant` · Тип `int` · По умолчанию `22`

Горизонтальный диапазон, в пределах которого можно захватить порт (внутренняя сторона).

<a id="entry-d356eb4dc97569"></a>

### `port_hotzone_outer_extent`

Категория темы `constant` · Тип `int` · По умолчанию `26`

Горизонтальный диапазон, в пределах которого можно захватить порт (внешняя сторона).

<a id="entry-a6fa66f85c9f1f"></a>

### `grid_toggle`

Категория темы `icon` · Тип `Texture2D`

Значок кнопки переключения сетки.

<a id="entry-d4b5fab715d7bd"></a>

### `layout`

Категория темы `icon` · Тип `Texture2D`

Значок кнопки макета для автоматического размещения графика.

<a id="entry-b94905c6af9b7d"></a>

### `minimap_toggle`

Категория темы `icon` · Тип `Texture2D`

Значок кнопки переключения мини-карты.

<a id="entry-c3b891b594706a"></a>

### `snapping_toggle`

Категория темы `icon` · Тип `Texture2D`

Значок для кнопки-переключателя привязки.

<a id="entry-02c16c9602001c"></a>

### `zoom_in`

Категория темы `icon` · Тип `Texture2D`

Значок кнопки увеличения масштаба.

<a id="entry-8310c6714edc4a"></a>

### `zoom_out`

Категория темы `icon` · Тип `Texture2D`

Значок кнопки уменьшения масштаба.

<a id="entry-0292be0057fe0c"></a>

### `zoom_reset`

Категория темы `icon` · Тип `Texture2D`

Значок кнопки сброса масштаба.

<a id="entry-5a2f9370fb899b"></a>

### `menu_panel`

Категория темы `style` · Тип `StyleBox`

StyleBox, используемый для оформления панели меню GraphEdit.

<a id="entry-48355651c1e33d"></a>

### `panel`

Категория темы `style` · Тип `StyleBox`

Фон, нарисованный под сеткой.

<a id="entry-21344d354eaab8"></a>

### `panel_focus`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) используется, когда фокус находится на [GraphEdit](type-GraphEdit.md) (при использовании со вспомогательными приложениями).

## Сигналы

<a id="entry-9dc2045719e811"></a>

### `begin_node_move()`

Вызывается в начале движения [GraphElement](type-GraphElement.md).

<a id="entry-0713c06ffd379b"></a>

### `connection_drag_ended()`

Выдается в конце перетаскивания соединения.

<a id="entry-37e6eb0eeaa974"></a>

### `connection_drag_started(from_node: StringName, from_port: int, is_output: bool)`

Выдается в начале перетаскивания соединения.

<a id="entry-460cc2286e3785"></a>

### `connection_from_empty(to_node: StringName, to_port: int, release_position: Vector2)`

Вызывается, когда пользователь перетаскивает соединение из входного порта в пустое пространство графика.

<a id="entry-542d44f4d97096"></a>

### `connection_request(from_node: StringName, from_port: int, to_node: StringName, to_port: int)`

Отправляется в GraphEdit при попытке создания соединения между `from_port` `from_node` [GraphNode](type-GraphNode.md) и `to_port` `to_node` [GraphNode](type-GraphNode.md).

<a id="entry-1087012d752778"></a>

### `connection_to_empty(from_node: StringName, from_port: int, release_position: Vector2)`

Вызывается, когда пользователь перетаскивает соединение из выходного порта в пустое пространство графика.

<a id="entry-c552e684d9f3ff"></a>

### `copy_nodes_request()`

Выдается, когда этот [GraphEdit](type-GraphEdit.md) захватывает действие `ui_copy` (`Ctrl + C` по умолчанию). В общем случае этот сигнал указывает на то, что выбранные [GraphElement](type-GraphElement.md) должны быть скопированы.

<a id="entry-cd7949660dc5e6"></a>

### `cut_nodes_request()`

Выдается, когда этот [GraphEdit](type-GraphEdit.md) захватывает действие `ui_cut` (`Ctrl + X` по умолчанию). В общем случае этот сигнал указывает на то, что выбранные [GraphElement](type-GraphElement.md)-ы должны быть вырезаны.

<a id="entry-e82bdcf4e208c5"></a>

### `delete_nodes_request(nodes: StringName[])`

Выдается, когда этот [GraphEdit](type-GraphEdit.md) захватывает действие `ui_graph_delete` (`Delete` по умолчанию).
`nodes` — это массив имен узлов, которые следует удалить. Обычно они включают все выбранные узлы.

<a id="entry-aa762daecb006a"></a>

### `disconnection_request(from_node: StringName, from_port: int, to_node: StringName, to_port: int)`

Отправляется в GraphEdit при попытке удалить соединение между `from_port` из `from_node` [GraphNode](type-GraphNode.md) и `to_port` из `to_node` [GraphNode](type-GraphNode.md).

<a id="entry-06338e0ed1f3df"></a>

### `duplicate_nodes_request()`

Выдается, когда этот [GraphEdit](type-GraphEdit.md) захватывает действие `ui_graph_duplicate` (`Ctrl + D` по умолчанию). В общем случае этот сигнал указывает на то, что выбранные [GraphElement](type-GraphElement.md) должны быть дублированы.

<a id="entry-4c276821dacd0f"></a>

### `end_node_move()`

Выдается в конце движения [GraphElement](type-GraphElement.md).

<a id="entry-31f71e03a527b7"></a>

### `frame_rect_changed(frame: GraphFrame, new_rect: Rect2)`

Вызывается, когда [GraphFrame](type-GraphFrame.md) `frame` изменяет размер на `new_rect`.

<a id="entry-7305c8e2285a87"></a>

### `graph_elements_linked_to_frame_request(elements: Array, frame: StringName)`

Вызывается, когда один или несколько [GraphElement](type-GraphElement.md) помещаются на [GraphFrame](type-GraphFrame.md) с именем `frame`, когда они ранее не были прикреплены ни к какому другому.
`elements` — это массив [GraphElement](type-GraphElement.md), которые необходимо прикрепить.

<a id="entry-df7640e4db7b13"></a>

### `node_deselected(node: Node)`

Вызывается, когда указанный узел [GraphElement](type-GraphElement.md) отменяет выбор (теряет фокус).

<a id="entry-3827716cf1dcd6"></a>

### `node_selected(node: Node)`

Вызывается при выборе указанного узла [GraphElement](type-GraphElement.md).

<a id="entry-ceb1fcfb6cfdea"></a>

### `paste_nodes_request()`

Выдается, когда этот [GraphEdit](type-GraphEdit.md) захватывает действие `ui_paste` (`Ctrl + V` по умолчанию). В общем случае этот сигнал указывает на то, что ранее скопированные [GraphElement](type-GraphElement.md) должны быть вставлены.

<a id="entry-39734ff72d6fd1"></a>

### `popup_request(at_position: Vector2)`

Выдается при запросе всплывающего окна. Происходит при щелчке правой кнопкой мыши в GraphEdit. `at_position` — это положение указателя мыши при отправке сигнала.

<a id="entry-e5642723a26f69"></a>

### `scroll_offset_changed(offset: Vector2)`

Выдается, когда пользователь изменяет смещение прокрутки. Не будет выдаваться при изменении в коде.

## Константы и перечисления

<a id="entry-f7c59aa6564b5d"></a>

### `SCROLL_ZOOMS`

Значение `0` · Перечисление `PanningScheme`

`Mouse Wheel` будет увеличивать масштаб, `Ctrl + Mouse Wheel` будет перемещать вид.

<a id="entry-50973496edc19d"></a>

### `SCROLL_PANS`

Значение `1` · Перечисление `PanningScheme`

`Mouse Wheel` перемещает вид, `Ctrl + Mouse Wheel` масштабирует.

<a id="entry-e1211f83dc2852"></a>

### `GRID_PATTERN_LINES`

Значение `0` · Перечисление `GridPattern`

Нарисуйте сетку сплошными линиями.

<a id="entry-46a150327dcb51"></a>

### `GRID_PATTERN_DOTS`

Значение `1` · Перечисление `GridPattern`

Нарисуйте сетку с помощью точек.

## Дополнительные методы в дампе Windows

<a id="entry-7f068e5e4c6136"></a>

### `set_connections(connections: typedarray::Dictionary) → void`

[graph_edit.cpp, строка 2538](../source/scene/56ff82391e27b0.html#f94)

Записывает значение свойства `connections`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-593a4bd6641ca4"></a>

### `get_connection_list() → typedarray::Dictionary`

Возвращает значение свойства `connections`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-44e3e4043688ee"></a>

### `get_scroll_offset() → Vector2`

[graph_edit.cpp, строка 422](../source/scene/56ff82391e27b0.html#f26)

Возвращает значение свойства `scroll_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8d3da18e158c36"></a>

### `set_scroll_offset(offset: Vector2) → void`

[graph_edit.cpp, строка 408](../source/scene/56ff82391e27b0.html#f25)

Записывает значение свойства `scroll_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6c1e4f039066a5"></a>

### `set_panning_scheme(scheme: enum::GraphEdit.PanningScheme) → void`

[graph_edit.cpp, строка 2423](../source/scene/56ff82391e27b0.html#f77)

Записывает значение свойства `panning_scheme`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7a03d247ace3e5"></a>

### `get_panning_scheme() → enum::GraphEdit.PanningScheme`

[graph_edit.cpp, строка 2428](../source/scene/56ff82391e27b0.html#f78)

Возвращает значение свойства `panning_scheme`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f8f4ce656c52d3"></a>

### `set_zoom(zoom: float) → void`

[graph_edit.cpp, строка 2432](../source/scene/56ff82391e27b0.html#f79)

Записывает значение свойства `zoom`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-22fd187a9368b3"></a>

### `get_zoom() → float`

[graph_edit.cpp, строка 2465](../source/scene/56ff82391e27b0.html#f81)

Возвращает значение свойства `zoom`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-288fe551ecdc23"></a>

### `set_zoom_min(zoom_min: float) → void`

[graph_edit.cpp, строка 2484](../source/scene/56ff82391e27b0.html#f84)

Записывает значение свойства `zoom_min`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1cf7382a5c97ef"></a>

### `get_zoom_min() → float`

[graph_edit.cpp, строка 2495](../source/scene/56ff82391e27b0.html#f85)

Возвращает значение свойства `zoom_min`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c6425e15b318ff"></a>

### `set_zoom_max(zoom_max: float) → void`

[graph_edit.cpp, строка 2499](../source/scene/56ff82391e27b0.html#f86)

Записывает значение свойства `zoom_max`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9f7dcf2dfea29c"></a>

### `get_zoom_max() → float`

[graph_edit.cpp, строка 2510](../source/scene/56ff82391e27b0.html#f87)

Возвращает значение свойства `zoom_max`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b96f95ed820691"></a>

### `set_zoom_step(zoom_step: float) → void`

[graph_edit.cpp, строка 2469](../source/scene/56ff82391e27b0.html#f82)

Записывает значение свойства `zoom_step`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f0ae7ccd8ad906"></a>

### `get_zoom_step() → float`

[graph_edit.cpp, строка 2480](../source/scene/56ff82391e27b0.html#f83)

Возвращает значение свойства `zoom_step`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-39669d4b84fb00"></a>

### `set_show_grid(enable: bool) → void`

[graph_edit.cpp, строка 2734](../source/scene/56ff82391e27b0.html#f116)

Записывает значение свойства `show_grid`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8e5fc8d070e9f7"></a>

### `is_showing_grid() → bool`

[graph_edit.cpp, строка 2744](../source/scene/56ff82391e27b0.html#f117)

Возвращает значение свойства `show_grid`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8f61f9dd37eb1e"></a>

### `set_grid_pattern(pattern: enum::GraphEdit.GridPattern) → void`

[graph_edit.cpp, строка 2748](../source/scene/56ff82391e27b0.html#f118)

Записывает значение свойства `grid_pattern`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4de617795cdd7f"></a>

### `get_grid_pattern() → enum::GraphEdit.GridPattern`

[graph_edit.cpp, строка 2757](../source/scene/56ff82391e27b0.html#f119)

Возвращает значение свойства `grid_pattern`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d7cad082408d53"></a>

### `set_snapping_enabled(enable: bool) → void`

[graph_edit.cpp, строка 2708](../source/scene/56ff82391e27b0.html#f112)

Записывает значение свойства `snapping_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a6686afa3d06c4"></a>

### `is_snapping_enabled() → bool`

[graph_edit.cpp, строка 2718](../source/scene/56ff82391e27b0.html#f113)

Возвращает значение свойства `snapping_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-83aa863362ebd0"></a>

### `set_snapping_distance(pixels: int) → void`

[graph_edit.cpp, строка 2722](../source/scene/56ff82391e27b0.html#f114)

Записывает значение свойства `snapping_distance`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4e258953856f00"></a>

### `get_snapping_distance() → int`

[graph_edit.cpp, строка 2730](../source/scene/56ff82391e27b0.html#f115)

Возвращает значение свойства `snapping_distance`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-acd2d26ab09040"></a>

### `set_connection_lines_curvature(curvature: float) → void`

[graph_edit.cpp, строка 2897](../source/scene/56ff82391e27b0.html#f143)

Записывает значение свойства `connection_lines_curvature`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8afb409f333669"></a>

### `get_connection_lines_curvature() → float`

[graph_edit.cpp, строка 2906](../source/scene/56ff82391e27b0.html#f144)

Возвращает значение свойства `connection_lines_curvature`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-23b3ec26d027d0"></a>

### `set_connection_lines_thickness(pixels: float) → void`

[graph_edit.cpp, строка 2910](../source/scene/56ff82391e27b0.html#f145)

Записывает значение свойства `connection_lines_thickness`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-78757a747bd8fe"></a>

### `get_connection_lines_thickness() → float`

[graph_edit.cpp, строка 2923](../source/scene/56ff82391e27b0.html#f146)

Возвращает значение свойства `connection_lines_thickness`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5ceb3605229ad0"></a>

### `set_connection_lines_antialiased(pixels: bool) → void`

[graph_edit.cpp, строка 2927](../source/scene/56ff82391e27b0.html#f147)

Записывает значение свойства `connection_lines_antialiased`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a8d90402ee1e3c"></a>

### `is_connection_lines_antialiased() → bool`

[graph_edit.cpp, строка 2939](../source/scene/56ff82391e27b0.html#f148)

Возвращает значение свойства `connection_lines_antialiased`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-70c6d74065cbac"></a>

### `set_minimap_size(size: Vector2) → void`

[graph_edit.cpp, строка 2775](../source/scene/56ff82391e27b0.html#f123)

Записывает значение свойства `minimap_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cacebcd6b0c6a5"></a>

### `get_minimap_size() → Vector2`

[graph_edit.cpp, строка 2787](../source/scene/56ff82391e27b0.html#f124)

Возвращает значение свойства `minimap_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f6d01bb50936dd"></a>

### `set_minimap_opacity(opacity: float) → void`

[graph_edit.cpp, строка 2791](../source/scene/56ff82391e27b0.html#f125)

Записывает значение свойства `minimap_opacity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7153a36f906d1d"></a>

### `get_minimap_opacity() → float`

[graph_edit.cpp, строка 2799](../source/scene/56ff82391e27b0.html#f126)

Возвращает значение свойства `minimap_opacity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8a9f96e80c4ae4"></a>

### `set_minimap_enabled(enable: bool) → void`

[graph_edit.cpp, строка 2804](../source/scene/56ff82391e27b0.html#f127)

Записывает значение свойства `minimap_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-be8320d2efc600"></a>

### `is_minimap_enabled() → bool`

[graph_edit.cpp, строка 2813](../source/scene/56ff82391e27b0.html#f128)

Возвращает значение свойства `minimap_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-51381beead64c1"></a>

### `set_show_menu(hidden: bool) → void`

[graph_edit.cpp, строка 2817](../source/scene/56ff82391e27b0.html#f129)

Записывает значение свойства `show_menu`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c23acc7d2671dc"></a>

### `is_showing_menu() → bool`

[graph_edit.cpp, строка 2822](../source/scene/56ff82391e27b0.html#f130)

Возвращает значение свойства `show_menu`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fbd728e99b0960"></a>

### `set_show_zoom_label(enable: bool) → void`

[graph_edit.cpp, строка 2826](../source/scene/56ff82391e27b0.html#f131)

Записывает значение свойства `show_zoom_label`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b744c076d364af"></a>

### `is_showing_zoom_label() → bool`

[graph_edit.cpp, строка 2831](../source/scene/56ff82391e27b0.html#f132)

Возвращает значение свойства `show_zoom_label`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-90a5ff02af1fd6"></a>

### `set_show_grid_buttons(hidden: bool) → void`

[graph_edit.cpp, строка 2847](../source/scene/56ff82391e27b0.html#f135)

Записывает значение свойства `show_grid_buttons`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0c6f7c244abaf5"></a>

### `is_showing_grid_buttons() → bool`

[graph_edit.cpp, строка 2855](../source/scene/56ff82391e27b0.html#f136)

Возвращает значение свойства `show_grid_buttons`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4b441c41d62dcb"></a>

### `set_show_zoom_buttons(hidden: bool) → void`

[graph_edit.cpp, строка 2835](../source/scene/56ff82391e27b0.html#f133)

Записывает значение свойства `show_zoom_buttons`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6e619138372314"></a>

### `is_showing_zoom_buttons() → bool`

[graph_edit.cpp, строка 2843](../source/scene/56ff82391e27b0.html#f134)

Возвращает значение свойства `show_zoom_buttons`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8c4f3e763d0ce9"></a>

### `set_show_minimap_button(hidden: bool) → void`

[graph_edit.cpp, строка 2859](../source/scene/56ff82391e27b0.html#f137)

Записывает значение свойства `show_minimap_button`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-100c0511d90629"></a>

### `is_showing_minimap_button() → bool`

[graph_edit.cpp, строка 2864](../source/scene/56ff82391e27b0.html#f138)

Возвращает значение свойства `show_minimap_button`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ef714f1b9b29c9"></a>

### `set_show_arrange_button(hidden: bool) → void`

[graph_edit.cpp, строка 2868](../source/scene/56ff82391e27b0.html#f139)

Записывает значение свойства `show_arrange_button`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e3bd66d566054b"></a>

### `is_showing_arrange_button() → bool`

[graph_edit.cpp, строка 2873](../source/scene/56ff82391e27b0.html#f140)

Возвращает значение свойства `show_arrange_button`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-232d67947912a8"></a>

### `set_right_disconnects(enable: bool) → void`

[graph_edit.cpp, строка 2514](../source/scene/56ff82391e27b0.html#f88)

Записывает значение свойства `right_disconnects`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-159d00a9243fb3"></a>

### `is_right_disconnects_enabled() → bool`

[graph_edit.cpp, строка 2518](../source/scene/56ff82391e27b0.html#f89)

Возвращает значение свойства `right_disconnects`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e38723d022c4ff"></a>

### `set_type_names(type_names: Dictionary) → void`

[graph_edit.cpp, строка 1197](../source/scene/56ff82391e27b0.html#f52)

Записывает значение свойства `type_names`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-252408783e5567"></a>

### `get_type_names() → Dictionary`

[graph_edit.cpp, строка 1193](../source/scene/56ff82391e27b0.html#f51)

Возвращает значение свойства `type_names`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/mono/glue/GodotSharp/GodotSharp/Compat.cs](../source/modules/6813521cedc1d0.html)
- [scene/gui/graph_edit.compat.inc](../source/scene/4cedbf42e99e2f.html)
- [scene/gui/graph_edit.cpp](../source/scene/56ff82391e27b0.html)
- [scene/gui/graph_edit.h](../source/scene/c61ccd6a177f28.html)
