# EditorPlugin

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorPlugin.xml)

Используется редактором для расширения его функциональности.

Плагины используются редактором для расширения функциональности. Наиболее распространенными типами плагинов являются те, которые редактируют заданный узел или тип ресурса, импортируют плагины и экспортируют плагины. См. также [EditorScript](type-EditorScript.md), чтобы добавить функции в редактор.
**Примечание:** Некоторые имена в этом классе содержат «left» или «right» (например, `DOCK_SLOT_LEFT_UL`). Эти API предполагают расположение слева направо и будут обратными при использовании расположения справа налево. Эти имена сохранены из соображений совместимости.

editor · Создание экземпляра через ClassDB доступно

## Руководства

- [Editor plugins documentation index](../manual/tutorials/plugins/editor/index.html)

## Методы

<a id="entry-3900a28b394c5e"></a>

### `_apply_changes() → void`

Модификаторы `virtual`

Этот метод вызывается, когда редактор собирается сохранить проект, переключиться на другую вкладку и т. д. Он просит плагин применить любые отложенные изменения состояния, чтобы обеспечить согласованность. 
Это используется, например, в редакторах шейдеров, чтобы дать плагину знать, что он должен применить код шейдера, написанный пользователем, к объекту.

<a id="entry-a351b6ea19f1c6"></a>

### `_build() → bool`

Модификаторы `virtual`

Этот метод вызывается, когда редактор собирается запустить проект. 
Затем плагин может выполнить требуемые операции перед запуском проекта. Этот метод должен возвращать логическое значение. Если этот метод возвращает `false`, проект не будет запущен. Запуск немедленно прерывается, поэтому это также предотвращает запуск всех методов `_build` других плагинов.

<a id="entry-4c1c077f72feea"></a>

### `_clear() → void`

Модификаторы `virtual`

Очистите все состояния и сбросьте редактируемый объект на ноль. Это гарантирует, что ваш плагин не будет продолжать редактировать существующий узел или узел из неправильной сцены.

<a id="entry-2a5814f504a36d"></a>

### `_disable_plugin() → void`

Модификаторы `virtual`

Вызывается движком, когда пользователь отключает [EditorPlugin](type-EditorPlugin.md) на вкладке «Плагин» окна настроек проекта.

<a id="entry-23cc4dd52a58b2"></a>

### `_edit(object: Object) → void`

Модификаторы `virtual`

Эта функция используется для плагинов, которые редактируют определенные типы объектов (узлы или ресурсы). Она запрашивает редактор для редактирования указанного объекта.
`object` может быть `null`, если плагин редактировал объект, но больше нет выбранного объекта, обрабатываемого этим плагином. Его можно использовать для очистки состояния редактирования.

<a id="entry-0de2a0e7e1f8cf"></a>

### `_enable_plugin() → void`

Модификаторы `virtual`

Вызывается движком, когда пользователь включает [EditorPlugin](type-EditorPlugin.md) на вкладке «Плагин» окна настроек проекта.

<a id="entry-3b92c3eecafd08"></a>

### `_forward_3d_draw_over_viewport(viewport_control: Control) → void`

Модификаторы `virtual`

Вызывается движком при обновлении области просмотра 3D-редактора. `viewport_control` — это наложение поверх области просмотра, которое можно использовать для рисования. Обновить область просмотра можно вручную, вызвав `update_overlays`.



```gdscript
func _forward_3d_draw_over_viewport(overlay):
	# Нарисуйте круг в месте расположения курсора.
	overlay.draw_circle(overlay.get_local_mouse_position(), 64, Color.WHITE)

func _forward_3d_gui_input(camera, event):
	if event is InputEventMouseMotion:
		# Перерисовывать область просмотра при перемещении курсора.
		update_overlays()
		return EditorPlugin.AFTER_GUI_INPUT_STOP
	return EditorPlugin.AFTER_GUI_INPUT_PASS
```




```csharp
public override void _Forward3DDrawOverViewport(Control viewportControl)
{
	// Нарисуйте круг в месте расположения курсора.
	viewportControl.DrawCircle(viewportControl.GetLocalMousePosition(), 64, Colors.White);
}

public override EditorPlugin.AfterGuiInput _Forward3DGuiInput(Camera3D viewportCamera, InputEvent @event)
{
	if (@event is InputEventMouseMotion)
	{
		// Перерисовывать область просмотра при перемещении курсора.
		UpdateOverlays();
		return EditorPlugin.AfterGuiInput.Stop;
	}
	return EditorPlugin.AfterGuiInput.Pass;
}
```

<a id="entry-d8d78f76044702"></a>

### `_forward_3d_force_draw_over_viewport(viewport_control: Control) → void`

Модификаторы `virtual`

Этот метод такой же, как `_forward_3d_draw_over_viewport`, за исключением того, что он рисует поверх всего. Полезно, когда вам нужен дополнительный слой, который отображается поверх всего остального.
Вам нужно включить вызов этого метода с помощью `set_force_draw_over_forwarding_enabled`.

<a id="entry-f6f0afc868783f"></a>

### `_forward_3d_gui_input(viewport_camera: Camera3D, event: InputEvent) → int`

Модификаторы `virtual`

Вызывается, когда в текущей редактируемой сцене есть корневой узел, реализуется `_handles`, и в окне 3D-просмотра происходит [InputEvent](type-InputEvent.md). Возвращаемое значение определяет, будет ли [InputEvent](type-InputEvent.md) использован или перенаправлен другим [EditorPlugin](type-EditorPlugin.md). См. `AfterGUIInput` для опций.



```gdscript
# Предотвращает попадание InputEvent в другие классы редактора.
func _forward_3d_gui_input(camera, event):
	return EditorPlugin.AFTER_GUI_INPUT_STOP
```




```csharp
// Предотвращает попадание InputEvent в другие классы редактора.
public override EditorPlugin.AfterGuiInput _Forward3DGuiInput(Camera3D camera, InputEvent @event)
{
	return EditorPlugin.AfterGuiInput.Stop;
}
```



Этот метод должен возвращать `AFTER_GUI_INPUT_PASS` для пересылки [InputEvent](type-InputEvent.md) другим классам редактора.



```gdscript
# Потребляет InputEventMouseMotion и пересылает другие типы InputEvent.
func _forward_3d_gui_input(camera, event):
	return EditorPlugin.AFTER_GUI_INPUT_STOP if event is InputEventMouseMotion else EditorPlugin.AFTER_GUI_INPUT_PASS
```




```csharp
//Потребляет InputEventMouseMotion и пересылает другие типы InputEvent.
public override EditorPlugin.AfterGuiInput _Forward3DGuiInput(Camera3D camera, InputEvent @event)
{
	return @event is InputEventMouseMotion ? EditorPlugin.AfterGuiInput.Stop : EditorPlugin.AfterGuiInput.Pass;
}
```

<a id="entry-10de7344732ccc"></a>

### `_forward_canvas_draw_over_viewport(viewport_control: Control) → void`

Модификаторы `virtual`

Вызывается движком при обновлении области просмотра 2D-редактора. `viewport_control` — это наложение поверх области просмотра, которое можно использовать для рисования. Обновить область просмотра можно вручную, вызвав `update_overlays`.



```gdscript
func _forward_canvas_draw_over_viewport(overlay):
	# Нарисуйте круг в месте расположения курсора.
	overlay.draw_circle(overlay.get_local_mouse_position(), 64, Color.WHITE)

func _forward_canvas_gui_input(event):
	if event is InputEventMouseMotion:
		# Перерисовывать область просмотра при перемещении курсора.
		update_overlays()
		return true
	return false
```




```csharp
public override void _ForwardCanvasDrawOverViewport(Control viewportControl)
{
	// Нарисуйте круг в месте расположения курсора.
	viewportControl.DrawCircle(viewportControl.GetLocalMousePosition(), 64, Colors.White);
}

public override bool _ForwardCanvasGuiInput(InputEvent @event)
{
	if (@event is InputEventMouseMotion)
	{
		// Перерисовывать область просмотра при перемещении курсора.
		UpdateOverlays();
		return true;
	}
	return false;
}
```

<a id="entry-44f81454bb89a2"></a>

### `_forward_canvas_force_draw_over_viewport(viewport_control: Control) → void`

Модификаторы `virtual`

Этот метод такой же, как `_forward_canvas_draw_over_viewport`, за исключением того, что он рисует поверх всего. Полезно, когда вам нужен дополнительный слой, который отображается поверх всего остального.
Вам нужно включить вызов этого метода с помощью `set_force_draw_over_forwarding_enabled`.

<a id="entry-97d20fc0731ce0"></a>

### `_forward_canvas_gui_input(event: InputEvent) → bool`

Модификаторы `virtual`

Вызывается, когда в текущей редактируемой сцене есть корневой узел, реализуется `_handles`, и в 2D-окне просмотра происходит [InputEvent](type-InputEvent.md). Если этот метод возвращает `true`, `event` перехватывается этим [EditorPlugin](type-EditorPlugin.md), в противном случае `event` пересылается другим классам Editor.



```gdscript
# Предотвращает попадание InputEvent в другие классы редактора.
func _forward_canvas_gui_input(event):
	return true
```




```csharp
// Предотвращает попадание InputEvent в другие классы редактора.
public override bool ForwardCanvasGuiInput(InputEvent @event)
{
	return true;
}
```



Этот метод должен возвращать `false`, чтобы переслать [InputEvent](type-InputEvent.md) другим классам редактора.



```gdscript
# Потребляет InputEventMouseMotion и пересылает другие типы InputEvent.
func _forward_canvas_gui_input(event):
	if (event is InputEventMouseMotion):
		return true
	return false
```




```csharp
// Потребляет InputEventMouseMotion и пересылает другие типы InputEvent.
public override bool _ForwardCanvasGuiInput(InputEvent @event)
{
	if (@event is InputEventMouseMotion)
	{
		return true;
	}
	return false;
}
```

<a id="entry-d37c91c2789dbf"></a>

### `_get_breakpoints() → PackedStringArray`

Модификаторы `virtual const`

Это для редакторов, которые редактируют объекты на основе скриптов. Вы можете вернуть список точек останова в формате (`script:line`), например: `res://path_to_script.gd:25`.

<a id="entry-8d905dbf19edf3"></a>

### `_get_plugin_icon() → Texture2D`

Модификаторы `virtual const`

Переопределите этот метод в вашем плагине, чтобы он возвращал [Texture2D](type-Texture2D.md) и добавлял значок.
Для плагинов, размещаемых на главном экране, значок отображается в верхней части экрана, справа от кнопок «2D», «3D», «Script», «Game» и «Asset Store».
В идеале значок плагина должен быть белым с прозрачным фоном и размером 16×16 пикселей.



```gdscript
func _get_plugin_icon():
	# Вы можете использовать собственную иконку:
	return preload("res://addons/my_plugin/my_plugin_icon.svg")
	# Или воспользуйтесь встроенной иконкой:
	return EditorInterface.get_editor_theme().get_icon("Node", "EditorIcons")
```




```csharp
public override Texture2D _GetPluginIcon()
{
	// Вы можете использовать собственную иконку:
	return ResourceLoader.Load<Texture2D>("res://addons/my_plugin/my_plugin_icon.svg");
	// Или воспользуйтесь встроенной иконкой:
	return EditorInterface.Singleton.GetEditorTheme().GetIcon("Node", "EditorIcons");
}
```

<a id="entry-0261e42fa1375a"></a>

### `_get_plugin_name() → String`

Модификаторы `virtual const`

Переопределите этот метод в своем плагине, чтобы указать имя плагина при отображении в редакторе Godot.
Для плагинов, отображаемых на главном экране, это имя появляется вверху экрана, справа от кнопок «2D», «3D», «Script», «Game» и «Asset Store».

<a id="entry-b09a5560c092ac"></a>

### `_get_state() → Dictionary`

Модификаторы `virtual const`

Переопределите этот метод, чтобы предоставить данные о состоянии, которые необходимо сохранить, например, положение вида, настройки сетки, сворачивание и т. д. Это используется при сохранении сцены (чтобы состояние сохранялось при её повторном открытии) и для переключения вкладок (чтобы состояние можно было восстановить при возврате вкладки). Эти данные автоматически сохраняются для каждой сцены в файле `editstate` в папке метаданных редактора. Если вы хотите сохранить глобальные (независимые от сцены) данные редактора для своего плагина, вы можете использовать `_get_window_layout`.
Используйте `_set_state` для восстановления сохранённого состояния.
**Примечание:** Этот метод не следует использовать для сохранения важных настроек, которые должны сохраняться в проекте.
**Примечание:** Для корректного сохранения и восстановления состояния необходимо реализовать `_get_plugin_name`.


```
func _get_state():
	var state = { "zoom": zoom, "preferred_color": my_color }
	return state
```

<a id="entry-6b691fac0da5ae"></a>

### `_get_unsaved_status(for_scene: String) → String`

Модификаторы `virtual const`

Переопределите этот метод, чтобы предоставить пользовательское сообщение, в котором перечислены несохраненные изменения. Редактор вызовет этот метод при выходе или закрытии сцены и отобразит возвращенную строку в диалоговом окне подтверждения. Возвращает пустую строку, если у плагина нет несохраненных изменений.
При закрытии сцены `for_scene` — это путь к закрываемой сцене. Вы можете использовать его для обработки встроенных ресурсов в этой сцене.
Если пользователь подтверждает сохранение, перед закрытием редактора будет вызван `_save_external_data`.


```
func _get_unsaved_status(for_scene):
	if not unsaved:
		return ""

	if for_scene.is_empty():
		return "Save changes in MyCustomPlugin before closing?"
	else:
		return "Scene %s has changes from MyCustomPlugin. Save before closing?" % for_scene.get_file()

func _save_external_data():
	unsaved = false
```


Если плагин не имеет изменений, специфичных для сцены, вы можете игнорировать вызовы при закрытии сцен:


```
func _get_unsaved_status(for_scene):
	if not for_scene.is_empty():
		return ""
```

<a id="entry-a79f2ce1cc2a98"></a>

### `_get_window_layout(configuration: ConfigFile) → void`

Модификаторы `virtual`

Переопределите этот метод, чтобы предоставить макет GUI плагина или любые другие данные, которые вы хотите сохранить. Это используется для сохранения макета редактора проекта при вызове `queue_save_layout` или изменении макета редактора (например, при изменении положения дока). Данные сохраняются в файле `editor_layout.cfg` в каталоге метаданных редактора.
Используйте `_set_window_layout`, чтобы восстановить сохраненный макет.


```
func _get_window_layout(configuration):
	configuration.set_value("MyPlugin", "window_position", $Window.position)
	configuration.set_value("MyPlugin", "icon_color", $Icon.modulate)
```

<a id="entry-a7e41ed10248df"></a>

### `_handles(object: Object) → bool`

Модификаторы `virtual const`

Реализуйте эту функцию, если ваш плагин редактирует определенный тип объекта (Ресурс или Узел). Если вы вернете `true`, то вы получите функции `_edit` и `_make_visible`, вызванные, когда редактор их запросит. Если вы объявили методы `_forward_canvas_gui_input` и `_forward_3d_gui_input`, они также будут вызваны.
**Примечание:** Каждый плагин должен обрабатывать только один тип объектов одновременно. Если плагин обрабатывает больше типов объектов и они редактируются одновременно, это приведет к ошибкам.

<a id="entry-adab62888de5d5"></a>

### `_has_main_screen() → bool`

Модификаторы `virtual const`

Возвращает `true`, если это плагин редактора главного экрана (он добавляется в селектор рабочей области вместе с **2D**, **3D**, **Script**, **Game** и **Asset Store**).
Когда выбрана рабочая область плагина, другие плагины главного экрана будут скрыты, но ваш плагин не появится автоматически. Его необходимо добавить как дочерний элемент `EditorInterface.get_editor_main_screen` и сделать видимым внутри `_make_visible`.
Используйте `_get_plugin_name` и `_get_plugin_icon` для настройки внешнего вида кнопки плагина.


```
var plugin_control

func _enter_tree():
	plugin_control = preload("my_plugin_control.tscn").instantiate()
	EditorInterface.get_editor_main_screen().add_child(plugin_control)
	plugin_control.hide()

func _has_main_screen():
	return true

func _make_visible(visible):
	plugin_control.visible = visible

func _get_plugin_name():
	return "My Super Cool Plugin 3000"

func _get_plugin_icon():
	return EditorInterface.get_editor_theme().get_icon("Node", "EditorIcons")
```

<a id="entry-ada214e420d45a"></a>

### `_make_visible(visible: bool) → void`

Модификаторы `virtual`

Эта функция будет вызвана, когда редактору будет предложено стать видимым. Она используется для плагинов, которые редактируют определенный тип объекта.
Помните, что вам придется вручную управлять видимостью всех элементов управления редактора.

<a id="entry-b3eb154d973147"></a>

### `_run_scene(scene: String, args: PackedStringArray) → PackedStringArray`

Модификаторы `virtual const`

Эта функция вызывается, когда в редакторе собирается воспроизвестись отдельная сцена. `args` — это список аргументов командной строки, которые будут переданы новому экземпляру Godot; этот список будет заменен списком, возвращаемым этой функцией.


```
func _run_scene(scene, args):
	args.append("--an-extra-argument")
	return args
```


**Примечание:** Текст, выводимый этим методом, не будет виден на панели вывода редактора, если параметр `EditorSettings.run/output/always_clear_output_on_play` не имеет значения `false`.

<a id="entry-bc1ee1e47ee37f"></a>

### `_save_external_data() → void`

Модификаторы `virtual`

Этот метод вызывается после того, как редактор сохраняет проект или когда он закрыт. Он просит плагин сохранить отредактированные внешние сцены/ресурсы.

<a id="entry-100363592562f7"></a>

### `_set_state(state: Dictionary) → void`

Модификаторы `virtual`

Восстановите состояние, сохраненное `_get_state`. Этот метод вызывается при изменении текущей вкладки сцены в редакторе.
**Примечание:** Ваш плагин должен реализовывать `_get_plugin_name`, иначе он не будет распознан и этот метод не будет вызван.


```
func _set_state(data):
	zoom = data.get("zoom", 1.0)
	preferred_color = data.get("my_color", Color.WHITE)
```

<a id="entry-7ddf50f5d5f8e1"></a>

### `_set_window_layout(configuration: ConfigFile) → void`

Модификаторы `virtual`

Восстановите макет GUI плагина и данные, сохраненные `_get_window_layout`. Этот метод вызывается для каждого плагина при запуске редактора. Используйте предоставленный файл `configuration` для чтения сохраненных данных.


```
func _set_window_layout(configuration):
	$Window.position = configuration.get_value("MyPlugin", "window_position", Vector2())
	$Icon.modulate = configuration.get_value("MyPlugin", "icon_color", Color.WHITE)
```

<a id="entry-4930a2d3f76862"></a>

### `add_autoload_singleton(name: String, path: String) → void`

[editor_plugin.cpp, строка 72](../source/editor/d3e70226a126fe.html#f2)

Добавляет скрипт по адресу `path` в список автозагрузки как `name`.

<a id="entry-bc3b0acbfb6aaa"></a>

### `add_context_menu_plugin(slot: int, plugin: EditorContextMenuPlugin) → void`

[editor_plugin.cpp, строка 521](../source/editor/d3e70226a126fe.html#f66)

Аргумент `slot` · Перечисление `EditorContextMenuPlugin.ContextMenuSlot`

Добавляет плагин в контекстное меню. `slot` — контекстное меню, в которое будет добавлен плагин.
**Примечание:** Экземпляр плагина может принадлежать только одному слоту контекстного меню.

<a id="entry-dd26251849af07"></a>

### `add_control_to_bottom_panel(control: Control, title: String, shortcut: Shortcut = null) → Button`

[editor_plugin.cpp, строка 88](../source/editor/d3e70226a126fe.html#f4)

Добавляет элемент управления на нижнюю панель (вместе с Вывод, Отладчик, Анимация и т. д.). Возвращает ссылку на кнопку, которая находится вне дерева сцены. Вы можете скрывать/показывать кнопку по мере необходимости. Когда ваш плагин деактивирован, обязательно удалите свой пользовательский элемент управления с помощью `remove_control_from_bottom_panel` и освободите его с помощью `Node.queue_free`.
`shortcut` — это сочетание клавиш, которое при активации будет переключать видимость нижней панели. Объект сочетания клавиш устанавливается только тогда, когда этот элемент управления добавлен на нижнюю панель.
**Примечание** Для вдохновения см. стандартные сочетания клавиш нижней панели редактора в настройках редактора. По соглашению, все они используют модификатор `Alt`.

**deprecated** Вместо этого используйте `add_dock`, установив `EditorDock.default_slot` равным `DOCK_SLOT_BOTTOM`.

<a id="entry-f7591a20132059"></a>

### `add_control_to_container(container: int, control: Control) → void`

[editor_plugin.cpp, строка 140](../source/editor/d3e70226a126fe.html#f11)

Аргумент `container` · Перечисление `EditorPlugin.CustomControlContainer`

Добавляет пользовательский элемент управления в контейнер в пользовательском интерфейсе редактора.
Помните, что вам придется самостоятельно управлять видимостью ваших пользовательских элементов управления (и, скорее всего, скрывать их после добавления).
Когда ваш плагин деактивирован, обязательно удалите пользовательский элемент управления с помощью `remove_control_from_container` и освободите его с помощью `Node.queue_free`.

<a id="entry-02a26b88d30aa0"></a>

### `add_control_to_dock(slot: int, control: Control, shortcut: Shortcut = null) → void`

[editor_plugin.cpp, строка 93](../source/editor/d3e70226a126fe.html#f5)

Аргумент `slot` · Перечисление `EditorPlugin.DockSlot`

Добавляет элемент управления в определенный слот дока.
Если док перемещен и пока плагин активен, редактор сохранит позицию дока в последующих сеансах.
Когда ваш плагин деактивирован, обязательно удалите свой пользовательский элемент управления с помощью `remove_control_from_docks` и освободите его с помощью `Node.queue_free`.
При желании вы можете указать параметр сочетания клавиш. При нажатии сочетания клавиш откроет и сфокусирует док.

**deprecated** Вместо этого используйте `add_dock`.

<a id="entry-33b62d9869f751"></a>

### `add_custom_type(type: String, base: String, script: Script, icon: Texture2D) → void`

[editor_plugin.cpp, строка 64](../source/editor/d3e70226a126fe.html#f0)

Добавляет пользовательский тип, который появится в списке узлов или ресурсов.
Когда выбран заданный узел или ресурс, будет создан экземпляр базового типа (например, "Node3D", "Control", "Resource"), затем скрипт будет загружен и установлен для этого объекта.
**Примечание:** Базовый тип — это базовый класс движка, который наследует иерархия классов этого типа, а не родительские классы пользовательских типов.
Вы можете использовать виртуальный метод `_handles`, чтобы проверить, редактируется ли ваш пользовательский объект, проверив скрипт или используя ключевое слово `is`.
Во время выполнения это будет простой объект со скриптом, поэтому эту функцию не нужно вызывать.
**Примечание:** Пользовательские типы, добавленные таким образом, не являются настоящими классами. Они являются просто вспомогательными для создания узла с определенным скриптом.

<a id="entry-0417d84ffa3d16"></a>

### `add_debugger_plugin(script: EditorDebuggerPlugin) → void`

[editor_plugin.cpp, строка 592](../source/editor/d3e70226a126fe.html#f80)

Добавляет [Script](type-Script.md) как плагин отладчика к Debugger. Скрипт должен расширять [EditorDebuggerPlugin](type-EditorDebuggerPlugin.md).

<a id="entry-47feb0d5e5b2ca"></a>

### `add_dock(dock: EditorDock) → void`

[editor_plugin.cpp, строка 132](../source/editor/d3e70226a126fe.html#f9)

Добавляет новую панель Dock.
Когда ваш плагин деактивирован, обязательно удалите свою пользовательскую панель Dock с помощью метода `remove_dock` и освободите её с помощью метода `Node.queue_free`.

<a id="entry-3640b6515e6282"></a>

### `add_export_platform(platform: EditorExportPlatform) → void`

[editor_plugin.cpp, строка 473](../source/editor/d3e70226a126fe.html#f56)

Регистрирует новый [EditorExportPlatform](type-EditorExportPlatform.md). Экспорт платформ обеспечивает функциональность экспорта на определенную платформу.

<a id="entry-ddb28894eb5445"></a>

### `add_export_plugin(plugin: EditorExportPlugin) → void`

[editor_plugin.cpp, строка 463](../source/editor/d3e70226a126fe.html#f54)

Регистрирует новый [EditorExportPlugin](type-EditorExportPlugin.md). Плагины экспорта используются для выполнения задач при экспорте проекта.
См. `add_inspector_plugin` для примера регистрации плагина.

<a id="entry-4edae88518854b"></a>

### `add_import_plugin(importer: EditorImportPlugin, first_priority: bool = false) → void`

[editor_plugin.cpp, строка 443](../source/editor/d3e70226a126fe.html#f52)

Регистрирует новый [EditorImportPlugin](type-EditorImportPlugin.md). Импортные плагины используются для импорта пользовательских и неподдерживаемых ресурсов в качестве пользовательского типа [Resource](type-Resource.md).
Если `first_priority` равен `true`, новый импортный плагин вставляется первым в списке и имеет приоритет над уже существующими плагинами.
**Примечание:** Если вы хотите импортировать пользовательские форматы 3D-ресурсов, используйте вместо этого `add_scene_format_importer_plugin`.
См. `add_inspector_plugin` для примера регистрации плагина.

<a id="entry-3461d2fb4f0680"></a>

### `add_inspector_plugin(plugin: EditorInspectorPlugin) → void`

[editor_plugin.cpp, строка 493](../source/editor/d3e70226a126fe.html#f60)

Регистрирует новый [EditorInspectorPlugin](type-EditorInspectorPlugin.md). Плагины инспектора используются для расширения [EditorInspector](type-EditorInspector.md) и предоставления пользовательских инструментов настройки для свойств вашего объекта.
**Примечание:** Всегда используйте `remove_inspector_plugin` для удаления зарегистрированного [EditorInspectorPlugin](type-EditorInspectorPlugin.md), когда ваш [EditorPlugin](type-EditorPlugin.md) отключен, чтобы предотвратить утечки и непредвиденное поведение.



```gdscript
const MyInspectorPlugin = preload("res://addons/your_addon/path/to/your/script.gd")
var inspector_plugin = MyInspectorPlugin.new()

func _enter_tree():
	add_inspector_plugin(inspector_plugin)

func _exit_tree():
	remove_inspector_plugin(inspector_plugin)
```

<a id="entry-14478623895f48"></a>

### `add_node_3d_gizmo_plugin(plugin: EditorNode3DGizmoPlugin) → void`

[editor_plugin.cpp, строка 483](../source/editor/d3e70226a126fe.html#f58)

Регистрирует новый [EditorNode3DGizmoPlugin](type-EditorNode3DGizmoPlugin.md). Плагины Gizmo используются для добавления пользовательских гизмо в область предварительного просмотра 3D для [Node3D](type-Node3D.md).
См. `add_inspector_plugin` для примера регистрации плагина.

<a id="entry-fb991821f82b20"></a>

### `add_resource_conversion_plugin(plugin: EditorResourceConversionPlugin) → void`

[editor_plugin.cpp, строка 600](../source/editor/d3e70226a126fe.html#f82)

Регистрирует новый [EditorResourceConversionPlugin](type-EditorResourceConversionPlugin.md). Плагины преобразования ресурсов используются для добавления пользовательских преобразователей ресурсов в инспектор редактора.
См. [EditorResourceConversionPlugin](type-EditorResourceConversionPlugin.md) для примера создания плагина преобразования ресурсов.

<a id="entry-19564762af55b7"></a>

### `add_scene_format_importer_plugin(scene_format_importer: EditorSceneFormatImporter, first_priority: bool = false) → void`

[editor_plugin.cpp, строка 503](../source/editor/d3e70226a126fe.html#f62)

Регистрирует новый [EditorSceneFormatImporter](type-EditorSceneFormatImporter.md). Импортеры сцен используются для импорта пользовательских форматов 3D-ресурсов в качестве сцен.
Если `first_priority` равен `true`, новый плагин импорта вставляется первым в списке и имеет приоритет над уже существующими плагинами.

<a id="entry-80ec92d4cb88d8"></a>

### `add_scene_post_import_plugin(scene_import_plugin: EditorScenePostImportPlugin, first_priority: bool = false) → void`

[editor_plugin.cpp, строка 513](../source/editor/d3e70226a126fe.html#f64)

Добавьте [EditorScenePostImportPlugin](type-EditorScenePostImportPlugin.md). Эти плагины позволяют настраивать процесс импорта 3D-ресурсов, добавляя новые параметры в диалоговые окна импорта.
Если `first_priority` равен `true`, новый плагин импорта вставляется первым в списке и имеет приоритет над уже существующими плагинами.

<a id="entry-ffb525b5f243bc"></a>

### `add_tool_menu_item(name: String, callable: Callable) → void`

[editor_plugin.cpp, строка 240](../source/editor/d3e70226a126fe.html#f13)

Добавляет пользовательский элемент меню в **Проект > Инструменты** с именем `name`]. При щелчке будет вызван предоставленный `callable`.

<a id="entry-759a8e088c9a03"></a>

### `add_tool_submenu_item(name: String, submenu: PopupMenu) → void`

[editor_plugin.cpp, строка 244](../source/editor/d3e70226a126fe.html#f14)

Добавляет пользовательское подменю [PopupMenu](type-PopupMenu.md) в **Проект > Инструменты >** `name`. Используйте `remove_tool_menu_item` при очистке плагина, чтобы удалить меню.

<a id="entry-2e8f4cd88c6727"></a>

### `add_translation_parser_plugin(parser: EditorTranslationParserPlugin) → void`

[editor_plugin.cpp, строка 433](../source/editor/d3e70226a126fe.html#f50)

Регистрирует пользовательский плагин анализатора перевода для извлечения переводимых строк из пользовательских файлов.

<a id="entry-6315577a58dae2"></a>

### `add_undo_redo_inspector_hook_callback(callable: Callable) → void`

[editor_plugin.cpp, строка 425](../source/editor/d3e70226a126fe.html#f48)

Подключает обратный вызов к созданию действия отмены/повтора при изменении свойства в инспекторе. Это позволяет, например, сохранять другие свойства, которые могут быть потеряны при изменении данного свойства.
Обратный вызов должен иметь 4 аргумента: [Object](type-Object.md) `undo_redo`, [Object](type-Object.md) `modified_object`, [String](type-String.md) `property` и [Variant](type-Variant.md) `new_value`. Это, соответственно, объект [UndoRedo](type-UndoRedo.md), используемый инспектором, текущий измененный объект, имя измененного свойства и новое значение, которое свойство собирается принять.

<a id="entry-3e7193562f32cd"></a>

### `get_editor_interface() → EditorInterface`

[editor_plugin.cpp, строка 584](../source/editor/d3e70226a126fe.html#f78)

Возвращает экземпляр синглтона [EditorInterface](type-EditorInterface.md).

**deprecated** [EditorInterface](type-EditorInterface.md) — это глобальный синглтон, доступ к которому можно получить напрямую по его имени.

<a id="entry-d6560a09ecd75a"></a>

### `get_export_as_menu() → PopupMenu`

[editor_plugin.cpp, строка 253](../source/editor/d3e70226a126fe.html#f16)

Возвращает [PopupMenu](type-PopupMenu.md) в разделе **Сцена > Экспортировать как...**.

<a id="entry-e05d378221e48f"></a>

### `get_plugin_version() → String`

[editor_plugin.cpp, строка 351](../source/editor/d3e70226a126fe.html#f33)

Модификаторы `const`

Укажите версию плагина, объявленную в файле конфигурации `plugin.cfg`.

<a id="entry-a316f8c7fd265f"></a>

### `get_script_create_dialog() → ScriptCreateDialog`

[editor_plugin.cpp, строка 588](../source/editor/d3e70226a126fe.html#f79)

Получает диалог редактора, используемый для создания скриптов.
**Примечание:** Пользователи могут настроить его перед использованием.
**Предупреждение:** Удаление и освобождение этого узла сделает часть редактора бесполезной и может привести к сбою.

<a id="entry-0f81bab2019638"></a>

### `get_undo_redo() → EditorUndoRedoManager`

[editor_plugin.cpp, строка 754](../source/editor/d3e70226a126fe.html#f87)

Получает объект отмены/повтора. Большинство действий в редакторе можно отменить, поэтому используйте этот объект, чтобы убедиться, что это произойдет, когда это того стоит.

<a id="entry-307d96008c9f75"></a>

### `hide_bottom_panel() → void`

[editor_plugin.cpp, строка 580](../source/editor/d3e70226a126fe.html#f77)

Сворачивает нижнюю панель.

<a id="entry-c045690e8f1865"></a>

### `make_bottom_panel_item_visible(item: Control) → void`

[editor_plugin.cpp, строка 576](../source/editor/d3e70226a126fe.html#f76)

Делает видимым определенный элемент на нижней панели.

<a id="entry-270088039cd28e"></a>

### `queue_save_layout() → void`

[editor_plugin.cpp, строка 572](../source/editor/d3e70226a126fe.html#f75)

Очередь сохранения макета редактора проекта.

<a id="entry-79693f0dc5ebe4"></a>

### `remove_autoload_singleton(name: String) → void`

[editor_plugin.cpp, строка 83](../source/editor/d3e70226a126fe.html#f3)

Удаляет автозагрузку `name` из списка.

<a id="entry-cf901cadff15ba"></a>

### `remove_context_menu_plugin(plugin: EditorContextMenuPlugin) → void`

[editor_plugin.cpp, строка 525](../source/editor/d3e70226a126fe.html#f67)

Удаляет указанный плагин контекстного меню.

<a id="entry-4602bdd9bf337e"></a>

### `remove_control_from_bottom_panel(control: Control) → void`

[editor_plugin.cpp, строка 126](../source/editor/d3e70226a126fe.html#f8)

Удаляет элемент управления с нижней панели. Вам придется вручную `Node.queue_free` элемент управления.

**deprecated** Вместо этого используйте `remove_dock`.

<a id="entry-8dc19eda2a0ed4"></a>

### `remove_control_from_container(container: int, control: Control) → void`

[editor_plugin.cpp, строка 192](../source/editor/d3e70226a126fe.html#f12)

Аргумент `container` · Перечисление `EditorPlugin.CustomControlContainer`

Удаляет элемент управления из указанного контейнера. Вам необходимо вручную `Node.queue_free` элемент управления.

<a id="entry-d817b9a5a18cd0"></a>

### `remove_control_from_docks(control: Control) → void`

[editor_plugin.cpp, строка 108](../source/editor/d3e70226a126fe.html#f6)

Удаляет элемент управления из дока. Вам придется вручную `Node.queue_free` элемент управления.

**deprecated** Вместо этого используйте `remove_dock`.

<a id="entry-6efe12179daa88"></a>

### `remove_custom_type(type: String) → void`

[editor_plugin.cpp, строка 68](../source/editor/d3e70226a126fe.html#f1)

Удаляет пользовательский тип, добавленный `add_custom_type`.

<a id="entry-3e2805feca0256"></a>

### `remove_debugger_plugin(script: EditorDebuggerPlugin) → void`

[editor_plugin.cpp, строка 596](../source/editor/d3e70226a126fe.html#f81)

Удаляет плагин отладчика с указанным скриптом из отладчика.

<a id="entry-8cbb50eca5caee"></a>

### `remove_dock(dock: EditorDock) → void`

[editor_plugin.cpp, строка 136](../source/editor/d3e70226a126fe.html#f10)

Удаляет `dock` из списка доступных доков. Для его освобождения необходимо вручную вызвать `Node.queue_free`.

<a id="entry-c6ddf59edafcdc"></a>

### `remove_export_platform(platform: EditorExportPlatform) → void`

[editor_plugin.cpp, строка 478](../source/editor/d3e70226a126fe.html#f57)

Удаляет экспортную платформу, зарегистрированную `add_export_platform`.

<a id="entry-db172e300304b8"></a>

### `remove_export_plugin(plugin: EditorExportPlugin) → void`

[editor_plugin.cpp, строка 468](../source/editor/d3e70226a126fe.html#f55)

Удаляет плагин экспорта, зарегистрированный `add_export_plugin`.

<a id="entry-0a3ceb0018783f"></a>

### `remove_import_plugin(importer: EditorImportPlugin) → void`

[editor_plugin.cpp, строка 453](../source/editor/d3e70226a126fe.html#f53)

Удаляет плагин импорта, зарегистрированный `add_import_plugin`.

<a id="entry-60cac0b4c69e94"></a>

### `remove_inspector_plugin(plugin: EditorInspectorPlugin) → void`

[editor_plugin.cpp, строка 498](../source/editor/d3e70226a126fe.html#f61)

Удаляет плагин инспектора, зарегистрированный `add_inspector_plugin`.

<a id="entry-2f94704a49913e"></a>

### `remove_node_3d_gizmo_plugin(plugin: EditorNode3DGizmoPlugin) → void`

[editor_plugin.cpp, строка 488](../source/editor/d3e70226a126fe.html#f59)

Удаляет плагин gizmo, зарегистрированный `add_node_3d_gizmo_plugin`.

<a id="entry-3b6a9b78eb13fb"></a>

### `remove_resource_conversion_plugin(plugin: EditorResourceConversionPlugin) → void`

[editor_plugin.cpp, строка 604](../source/editor/d3e70226a126fe.html#f83)

Удаляет плагин преобразования ресурсов, зарегистрированный `add_resource_conversion_plugin`.

<a id="entry-4f13c6658afe14"></a>

### `remove_scene_format_importer_plugin(scene_format_importer: EditorSceneFormatImporter) → void`

[editor_plugin.cpp, строка 508](../source/editor/d3e70226a126fe.html#f63)

Удаляет импортер формата сцены, зарегистрированный `add_scene_format_importer_plugin`.

<a id="entry-ec828a759ab15b"></a>

### `remove_scene_post_import_plugin(scene_import_plugin: EditorScenePostImportPlugin) → void`

[editor_plugin.cpp, строка 517](../source/editor/d3e70226a126fe.html#f65)

Удалите [EditorScenePostImportPlugin](type-EditorScenePostImportPlugin.md), добавленный с помощью `add_scene_post_import_plugin`.

<a id="entry-883e59b1cc1a61"></a>

### `remove_tool_menu_item(name: String) → void`

[editor_plugin.cpp, строка 249](../source/editor/d3e70226a126fe.html#f15)

Удаляет меню `name` из **Проект > Инструменты**.

<a id="entry-83c4f01de47745"></a>

### `remove_translation_parser_plugin(parser: EditorTranslationParserPlugin) → void`

[editor_plugin.cpp, строка 438](../source/editor/d3e70226a126fe.html#f51)

Удаляет пользовательский плагин парсера перевода, зарегистрированный `add_translation_parser_plugin`.

<a id="entry-363f8d091dcc23"></a>

### `remove_undo_redo_inspector_hook_callback(callable: Callable) → void`

[editor_plugin.cpp, строка 429](../source/editor/d3e70226a126fe.html#f49)

Удаляет обратный вызов, ранее добавленный `add_undo_redo_inspector_hook_callback`.

<a id="entry-5de96df0b728c6"></a>

### `set_dock_tab_icon(control: Control, icon: Texture2D) → void`

[editor_plugin.cpp, строка 120](../source/editor/d3e70226a126fe.html#f7)

Устанавливает значок вкладки для указанного элемента управления в слоте дока. Установка `null` удаляет значок.

**deprecated** Используйте `EditorDock.dock_icon` вместо этого.

<a id="entry-585d6e2aa33eed"></a>

### `set_force_draw_over_forwarding_enabled() → void`

[editor_plugin.cpp, строка 262](../source/editor/d3e70226a126fe.html#f18)

Позволяет вызывать `_forward_canvas_force_draw_over_viewport` для 2D-редактора и `_forward_3d_force_draw_over_viewport` для 3D-редактора при обновлении их вьюпортов. Вам нужно вызвать этот метод только один раз, и он будет работать постоянно для этого плагина.

<a id="entry-b7004e78278352"></a>

### `set_input_event_forwarding_always_enabled() → void`

[editor_plugin.cpp, строка 257](../source/editor/d3e70226a126fe.html#f17)

Используйте этот метод, если вы всегда хотите получать входные данные с экрана 3D-вида внутри `_forward_3d_gui_input`. Он может быть особенно полезен, если ваш плагин захочет использовать raycast в сцене.

<a id="entry-d0f6808a445bb4"></a>

### `update_overlays() → int`

[editor_plugin.cpp, строка 307](../source/editor/d3e70226a126fe.html#f27)

Модификаторы `const`

Обновляет наложения вьюпорта 2D- и 3D-редактора. Вызывает вызов методов `_forward_canvas_draw_over_viewport`, `_forward_canvas_force_draw_over_viewport`, `_forward_3d_draw_over_viewport` и `_forward_3d_force_draw_over_viewport`.

## Сигналы

<a id="entry-747aa7ef0c2aab"></a>

### `main_screen_changed(screen_name: String)`

Генерируется при изменении пользователем рабочего пространства (**2D**, **3D**, **Script**, **Game**, **Asset Store**). Также работает с пользовательскими экранами, определенными плагинами.

<a id="entry-fa74ca33313d2b"></a>

### `project_settings_changed()`

Генерируется при изменении каких-либо настроек проекта.

**deprecated** Вместо этого используйте `ProjectSettings.settings_changed`.

<a id="entry-fbdc9573c96c5e"></a>

### `resource_saved(resource: Resource)`

Выдается, когда заданный `resource` был сохранен на диске. См. также `scene_saved`.

<a id="entry-d6eede1ec58e4e"></a>

### `scene_changed(scene_root: Node)`

Выдается при изменении сцены в редакторе. Аргумент вернет корневой узел сцены, которая только что стала активной. Если эта сцена новая и пустая, аргумент будет `null`.

<a id="entry-0b31f973dac9ca"></a>

### `scene_closed(filepath: String)`

Вызывается, когда пользователь закрывает сцену. Аргумент — путь к файлу закрытой сцены.

<a id="entry-7da091b0d5fbc4"></a>

### `scene_saved(filepath: String)`

Выдается при сохранении сцены на диске. Аргумент — путь к файлу сохраненной сцены. См. также `resource_saved`.

## Константы и перечисления

<a id="entry-b57166e4194ddc"></a>

### `CONTAINER_TOOLBAR`

Значение `0` · Перечисление `CustomControlContainer`

Основная панель инструментов редактора, рядом с кнопками воспроизведения.

<a id="entry-71fa38a5417bff"></a>

### `CONTAINER_SPATIAL_EDITOR_MENU`

Значение `1` · Перечисление `CustomControlContainer`

Панель инструментов, которая появляется при активном 3D-редакторе.

<a id="entry-fbbd211c2644c9"></a>

### `CONTAINER_SPATIAL_EDITOR_SIDE_LEFT`

Значение `2` · Перечисление `CustomControlContainer`

Левая боковая панель 3D-редактора.

<a id="entry-a86b77572d3e3d"></a>

### `CONTAINER_SPATIAL_EDITOR_SIDE_RIGHT`

Значение `3` · Перечисление `CustomControlContainer`

Правая боковая панель 3D-редактора.

<a id="entry-c557609192ae3a"></a>

### `CONTAINER_SPATIAL_EDITOR_BOTTOM`

Значение `4` · Перечисление `CustomControlContainer`

Нижняя панель 3D-редактора.

<a id="entry-9e502f89df9d7f"></a>

### `CONTAINER_CANVAS_EDITOR_MENU`

Значение `5` · Перечисление `CustomControlContainer`

Панель инструментов, которая появляется при активном 2D-редакторе.

<a id="entry-b725b337d40d4d"></a>

### `CONTAINER_CANVAS_EDITOR_SIDE_LEFT`

Значение `6` · Перечисление `CustomControlContainer`

Левая боковая панель 2D-редактора.

<a id="entry-928544933e3749"></a>

### `CONTAINER_CANVAS_EDITOR_SIDE_RIGHT`

Значение `7` · Перечисление `CustomControlContainer`

Правая боковая панель 2D-редактора.

<a id="entry-6f6319fb98cb85"></a>

### `CONTAINER_CANVAS_EDITOR_BOTTOM`

Значение `8` · Перечисление `CustomControlContainer`

Нижняя панель 2D-редактора.

<a id="entry-30bd8edb7059c7"></a>

### `CONTAINER_INSPECTOR_BOTTOM`

Значение `9` · Перечисление `CustomControlContainer`

Нижняя часть инспектора.

<a id="entry-0088f97a40009e"></a>

### `CONTAINER_PROJECT_SETTING_TAB_LEFT`

Значение `10` · Перечисление `CustomControlContainer`

Вкладка диалогового окна «Параметры проекта», слева от других вкладок.

<a id="entry-ca56171e0edd86"></a>

### `CONTAINER_PROJECT_SETTING_TAB_RIGHT`

Значение `11` · Перечисление `CustomControlContainer`

Вкладка диалогового окна «Параметры проекта», справа от других вкладок.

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

Слот для док-станции, слева, снизу справа (в макете по умолчанию включен док-станция для файловой системы).

<a id="entry-e3f0167192bae0"></a>

### `DOCK_SLOT_RIGHT_UL`

Значение `4` · Перечисление `DockSlot`

Слот для док-станции, правая сторона, верхний левый угол (в макете по умолчанию включены доки «Инспектор», «Узлы» и «История»).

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

<a id="entry-e85960a7f2461a"></a>

### `DOCK_SLOT_MAX`

Значение `9` · Перечисление `DockSlot`

Представляет размер перечисления `DockSlot`.

<a id="entry-fc68aa74c0975b"></a>

### `AFTER_GUI_INPUT_PASS`

Значение `0` · Перечисление `AfterGUIInput`

Пересылает [InputEvent](type-InputEvent.md) другим EditorPlugins.

<a id="entry-fbbfbafdb4ade7"></a>

### `AFTER_GUI_INPUT_STOP`

Значение `1` · Перечисление `AfterGUIInput`

Предотвращает доступ [InputEvent](type-InputEvent.md) к другим классам редактора.

<a id="entry-0dc9a92e810b1b"></a>

### `AFTER_GUI_INPUT_CUSTOM`

Значение `2` · Перечисление `AfterGUIInput`

Передайте [InputEvent](type-InputEvent.md) другим плагинам редактора, кроме основного [Node3D](type-Node3D.md). Это можно использовать для предотвращения изменений выбора узлов и работы с под-gizmos.

## Реализация в исходниках

- [editor/plugins/editor_plugin.compat.inc](../source/editor/5233a0dcdd4da0.html)
- [editor/plugins/editor_plugin.cpp](../source/editor/d3e70226a126fe.html)
- [editor/plugins/editor_plugin.h](../source/editor/2a03ae5c1ee92d.html)
