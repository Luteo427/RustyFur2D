# Viewport

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Viewport.xml)

Абстрактный базовый класс для вьюпортов (viewports). Инкапсулирует рисование и взаимодействие с игровым миром.

[Viewport](type-Viewport.md) создает другой вид на экране или подвид внутри другого viewport. Дочерние 2D-узлы будут отображаться на нем, и дочерние 3D-узлы Camera3D также будут визуализироваться на нем.
При желании viewport может иметь свой собственный 2D- или 3D-мир, поэтому он не делится тем, что он рисует, с другими viewport.
Viewports также могут быть выбраны в качестве аудиослушателей, поэтому они генерируют позиционный звук в зависимости от дочерней 2D- или 3D-камеры.
Кроме того, viewports можно назначать разным экранам, если у устройств несколько экранов.
Наконец, viewports также могут вести себя как цели рендеринга, в этом случае они не будут видны, если для рисования не используется связанная текстура.

core · Создание экземпляра через ClassDB отключено

## Руководства

- [Using Viewports](../manual/tutorials/rendering/viewports.html)
- [Viewport and canvas transforms](../manual/tutorials/2d/2d_transforms.html)
- [GUI in 3D Viewport Demo](https://godotengine.org/asset-library/asset/2807)
- [3D in 2D Viewport Demo](https://godotengine.org/asset-library/asset/2804)
- [2D in 3D Viewport Demo](https://godotengine.org/asset-library/asset/2803)
- [Screen Capture Demo](https://godotengine.org/asset-library/asset/2808)
- [Dynamic Split Screen Demo](https://godotengine.org/asset-library/asset/2806)
- [3D Resolution Scaling Demo](https://godotengine.org/asset-library/asset/2805)

## Методы

<a id="entry-e63fc666383c45"></a>

### `find_world_2d() → World2D`

[viewport.cpp, строка 1358](../source/scene/7d37141bff1285.html#f55)

Модификаторы `const`

Возвращает первый допустимый [World2D](type-World2D.md) для данного окна просмотра, выполняя поиск по свойству `world_2d` самого себя и любого предка окна просмотра.

<a id="entry-6bf35b9ed559e5"></a>

### `find_world_3d() → World3D`

[viewport.cpp, строка 4855](../source/scene/7d37141bff1285.html#f252)

Модификаторы `const`

Возвращает первый допустимый [World3D](type-World3D.md) для данного окна просмотра, выполняя поиск по свойству `world_3d` самого себя и любого предка окна просмотра.

<a id="entry-a08295bc526599"></a>

### `get_audio_listener_2d() → AudioListener2D`

[viewport.cpp, строка 4561](../source/scene/7d37141bff1285.html#f220)

Модификаторы `const`

Возвращает текущий активный прослушиватель 2D-аудио. Возвращает `null`, если нет активных прослушивателей 2D-аудио, в этом случае активная 2D-камера будет рассматриваться как прослушиватель.

<a id="entry-1e02e348b8396f"></a>

### `get_audio_listener_3d() → AudioListener3D`

[viewport.cpp, строка 4639](../source/scene/7d37141bff1285.html#f229)

Модификаторы `const`

Возвращает текущий активный прослушиватель 3D-аудио. Возвращает `null`, если нет активных прослушивателей 3D-аудио, в этом случае активная 3D-камера будет рассматриваться как прослушиватель.

<a id="entry-ccdb6ad807a575"></a>

### `get_camera_2d() → Camera2D`

[viewport.cpp, строка 4581](../source/scene/7d37141bff1285.html#f223)

Модификаторы `const`

Возвращает текущую активную 2D-камеру. Возвращает `null`, если активных камер нет.
**Примечание:** Если этот метод вызывается, когда в редакторе активна система *Переопределения камеры*, он вернет внутренне управляемую камеру переопределения. Поэтому рекомендуется избегать кэширования возвращаемого значения или перед использованием убедиться, что кэшированное значение по-прежнему является допустимым экземпляром и текущей камерой. См. `@GlobalScope.is_instance_valid` и `Camera2D.is_current`.

<a id="entry-bb35e4c8ae9d11"></a>

### `get_camera_3d() → Camera3D`

[viewport.cpp, строка 4742](../source/scene/7d37141bff1285.html#f239)

Модификаторы `const`

Возвращает текущую активную 3D-камеру. Возвращает `null`, если активных камер нет.
**Примечание:** Если этот метод вызывается, когда в редакторе активна система *Переопределения камеры*, он вернет внутренне управляемую камеру переопределения. Поэтому рекомендуется избегать кэширования возвращаемого значения или перед использованием проверять, является ли кэшированное значение допустимым экземпляром и текущей камерой. См. `@GlobalScope.is_instance_valid` и `Camera3D.current`.

<a id="entry-1cce9c2ed4a416"></a>

### `get_canvas_cull_mask_bit(layer: int) → bool`

[viewport.cpp, строка 4441](../source/scene/7d37141bff1285.html#f213)

Модификаторы `const`

Возвращает отдельный бит в маске слоя рендеринга.

<a id="entry-b551ab927c7e8f"></a>

### `get_embedded_subwindows() → Window[]`

[viewport.cpp, строка 4340](../source/scene/7d37141bff1285.html#f198)

Модификаторы `const`

Возвращает список видимых встроенных [Window](type-Window.md) внутри области просмотра.
**Примечание:** [Window](type-Window.md) внутри других областей просмотра не будут перечислены.

<a id="entry-d0d454ab8f3a93"></a>

### `get_final_transform() → Transform2D`

[viewport.cpp, строка 1391](../source/scene/7d37141bff1285.html#f59)

Модификаторы `const`

Возвращает преобразование из системы координат области просмотра в систему координат средства внедрения.

<a id="entry-9435b7839ed3f7"></a>

### `get_mouse_position() → Vector2`

[viewport.cpp, строка 1483](../source/scene/7d37141bff1285.html#f69)

Модификаторы `const`

Возвращает положение мыши в этом [Viewport](type-Viewport.md), используя систему координат этого [Viewport](type-Viewport.md).

<a id="entry-3f3639c70e2bf1"></a>

### `get_oversampling() → float`

[viewport.h, строка 602](../source/scene/bb1ece4037c243.html#f2)

Модификаторы `const`

Возвращает коэффициент передискретизации области просмотра.

<a id="entry-8b058c013fb9bb"></a>

### `get_positional_shadow_atlas_quadrant_subdiv(quadrant: int) → int`

[viewport.cpp, строка 1461](../source/scene/7d37141bff1285.html#f67)

Модификаторы `const`

Перечисление результата `Viewport.PositionalShadowAtlasQuadrantSubdiv`

Возвращает позиционное подразделение квадранта теневого атласа указанного квадранта.

<a id="entry-43b4ebc5918aa6"></a>

### `get_render_info(type: int, info: int) → int`

[viewport.cpp, строка 3917](../source/scene/7d37141bff1285.html#f162)

Аргумент `type` · Перечисление `Viewport.RenderInfoType`

Аргумент `info` · Перечисление `Viewport.RenderInfo`

Возвращает статистику рендеринга указанного типа.

<a id="entry-91a3141513a5a3"></a>

### `get_screen_transform() → Transform2D`

[viewport.cpp, строка 4402](../source/scene/7d37141bff1285.html#f207)

Модификаторы `const`

Возвращает преобразование из координат области просмотра в экранные координаты содержащего ее окна оконного менеджера.

<a id="entry-f1060e1ecbf34a"></a>

### `get_stretch_transform() → Transform2D`

[viewport.cpp, строка 1387](../source/scene/7d37141bff1285.html#f58)

Модификаторы `const`

Возвращает автоматически вычисленное 2D-преобразование растяжения, принимая во внимание настройки растяжения [Viewport](type-Viewport.md). Конечное значение умножается на `Window.content_scale_factor`, но только для корневого окна просмотра. Если этот метод вызывается для [SubViewport](type-SubViewport.md) (например, в дереве сцены с [SubViewportContainer](type-SubViewportContainer.md) и [SubViewport](type-SubViewport.md)), коэффициент масштабирования корневого окна не будет применен. Используя `Transform2D.get_scale` для возвращаемого значения, это можно использовать для компенсации масштабирования при масштабировании узла [Camera2D](type-Camera2D.md) или для уменьшения масштаба [TextureRect](type-TextureRect.md) до пиксельного совершенства независимо от автоматически вычисленного коэффициента масштабирования.
**Примечание:** Из-за того, как работает масштабирование пикселей, масштаб возвращаемого преобразования по осям X и Y может немного отличаться, даже если `Window.content_scale_aspect` установлен в режим, который сохраняет соотношение сторон пикселей. Если `Window.content_scale_aspect` равен `Window.CONTENT_SCALE_ASPECT_IGNORE`, масштабы X и Y могут отличаться *значительно*.

<a id="entry-9fdbf52f871dc0"></a>

### `get_texture() → ViewportTexture`

[viewport.cpp, строка 1416](../source/scene/7d37141bff1285.html#f61)

Модификаторы `const`

Возвращает текстуру области просмотра.
**Примечание:** При попытке сохранить текущую текстуру (например, в файл) она может оказаться полностью чёрной или устаревшей, если используется слишком рано, особенно если используется, например, в `Node._ready`. Чтобы убедиться в правильности полученной текстуры, можно дождаться сигнала `RenderingServer.frame_post_draw`.



```gdscript
func _ready():
    await RenderingServer.frame_post_draw
    $Viewport.get_texture().get_image().save_png("user://Screenshot.png")
```




```csharp
public async override void _Ready()
{
    await ToSignal(RenderingServer.Singleton, RenderingServer.SignalName.FramePostDraw);
    var viewport = GetNode<Viewport>("Viewport");
    viewport.GetTexture().GetImage().SavePng("user://Screenshot.png");
}
```



**Примечание:** Если `use_hdr_2d` имеет значение `true`, возвращаемая текстура будет представлять собой HDR-изображение, использующее линейное кодирование.

<a id="entry-77b92bad019570"></a>

### `get_viewport_rid() → RID`

[viewport.cpp, строка 1082](../source/scene/7d37141bff1285.html#f29)

Модификаторы `const`

Возвращает RID области просмотра из [RenderingServer](type-RenderingServer.md).

<a id="entry-59d1498cc5ca39"></a>

### `get_visible_rect() → Rect2`

[viewport.cpp, строка 1238](../source/scene/7d37141bff1285.html#f41)

Модификаторы `const`

Возвращает видимый прямоугольник в глобальных экранных координатах.

<a id="entry-48c6cab5134c9e"></a>

### `gui_cancel_drag() → void`

[viewport.cpp, строка 3964](../source/scene/7d37141bff1285.html#f171)

Отменяет операцию перетаскивания, которая была ранее запущена с помощью `Control._get_drag_data` или принудительно запущена с помощью `Control.force_drag`.

<a id="entry-b9b6ab0981d428"></a>

### `gui_get_drag_data() → Variant`

[viewport.cpp, строка 3760](../source/scene/7d37141bff1285.html#f139)

Модификаторы `const`

Возвращает данные перетаскивания из графического интерфейса пользователя, которые ранее возвращались `Control._get_drag_data`.

<a id="entry-e7b6c566bf77fb"></a>

### `gui_get_drag_description() → String`

[viewport.cpp, строка 3747](../source/scene/7d37141bff1285.html#f137)

Модификаторы `const`

Возвращает удобочитаемое описание данных перетаскивания, используемое в вспомогательных приложениях.

<a id="entry-128524a3cb4fef"></a>

### `gui_get_focus_owner() → Control`

[viewport.cpp, строка 3795](../source/scene/7d37141bff1285.html#f144)

Модификаторы `const`

Возвращает текущий сфокусированный [Control](type-Control.md) в этом окне просмотра. Если нет сфокусированного [Control](type-Control.md), возвращает `null`.

<a id="entry-e94c5a23188646"></a>

### `gui_get_hovered_control() → Control`

[viewport.cpp, строка 3800](../source/scene/7d37141bff1285.html#f145)

Модификаторы `const`

Возвращает [Control](type-Control.md), над которым в данный момент находится мышь в этом окне просмотра. Если ни один [Control](type-Control.md) не имеет курсора, возвращает `null`.
Обычно это листовой узел [Control](type-Control.md) или самый глубокий уровень поддерева, который заявляет наведение. Это очень полезно при использовании вместе с `Node.is_ancestor_of`, чтобы определить, находится ли мышь в дереве элементов управления.

<a id="entry-b6a34ab50fe136"></a>

### `gui_is_drag_successful() → bool`

[viewport.cpp, строка 3959](../source/scene/7d37141bff1285.html#f170)

Модификаторы `const`

Возвращает `true`, если операция перетаскивания прошла успешно.

<a id="entry-67eff551456b00"></a>

### `gui_is_dragging() → bool`

[viewport.cpp, строка 3954](../source/scene/7d37141bff1285.html#f169)

Модификаторы `const`

Возвращает `true`, если операция перетаскивания в данный момент выполняется и где действие сброса может произойти в этом окне просмотра.
Альтернатива `Node.NOTIFICATION_DRAG_BEGIN` и `Node.NOTIFICATION_DRAG_END`, когда вы предпочитаете опрос значения.

<a id="entry-b14e8dd9174eb2"></a>

### `gui_release_focus() → void`

[viewport.cpp, строка 3785](../source/scene/7d37141bff1285.html#f143)

Удаляет фокус с текущего сфокусированного [Control](type-Control.md) в этом окне просмотра. Если фокуса нет ни у одного [Control](type-Control.md), ничего не делает.

<a id="entry-389f0e59a92f16"></a>

### `gui_set_drag_description(description: String) → void`

[viewport.cpp, строка 3756](../source/scene/7d37141bff1285.html#f138)

Устанавливает удобочитаемое описание данных перетаскивания в значение `description`, используемое в вспомогательных приложениях.

<a id="entry-2b0a1e52bd5aef"></a>

### `is_input_handled() → bool`

[viewport.cpp, строка 3994](../source/scene/7d37141bff1285.html#f173)

Модификаторы `const`

Возвращает, был ли обработан текущий [InputEvent](type-InputEvent.md). События ввода не обрабатываются, пока не будет вызван `set_input_as_handled` в течение жизненного цикла [InputEvent](type-InputEvent.md).
Обычно это делается как часть методов обработки ввода, таких как `Node._input`, `Control._gui_input` или других, а также в соответствующих обработчиках сигналов.
Если `handle_input_locally` установлен в `false`, этот метод попытается найти первую родительскую область просмотра, которая настроена на локальную обработку ввода, и вместо этого вернет его значение для `is_input_handled`.

<a id="entry-ef233343a14b38"></a>

### `notify_mouse_entered() → void`

[viewport.cpp, строка 3651](../source/scene/7d37141bff1285.html#f124)

Сообщите Viewport, что мышь вошла в его область. Используйте эту функцию перед отправкой [InputEventMouseButton](type-InputEventMouseButton.md) или [InputEventMouseMotion](type-InputEventMouseMotion.md) в [Viewport](type-Viewport.md) с помощью `Viewport.push_input`. См. также `notify_mouse_exited`.
**Примечание:** В большинстве случаев нет необходимости вызывать эту функцию, поскольку узлы [SubViewport](type-SubViewport.md), которые являются дочерними элементами [SubViewportContainer](type-SubViewportContainer.md), уведомляются автоматически. Это необходимо только при взаимодействии с viewport нестандартными способами, например, как текстуры в [TextureRect](type-TextureRect.md) или с [Area3D](type-Area3D.md), который пересылает события ввода.

<a id="entry-031f25f302ac87"></a>

### `notify_mouse_exited() → void`

[viewport.cpp, строка 3659](../source/scene/7d37141bff1285.html#f125)

Сообщить Viewport, что мышь покинула его область. Используйте эту функцию, когда узел, отображающий viewport, замечает, что мышь покинула область отображаемого viewport. См. также `notify_mouse_entered`.
**Примечание:** В большинстве случаев нет необходимости вызывать эту функцию, поскольку узлы [SubViewport](type-SubViewport.md), которые являются дочерними элементами [SubViewportContainer](type-SubViewportContainer.md), уведомляются автоматически. Это необходимо только при взаимодействии с viewports нестандартными способами, например, как текстуры в [TextureRect](type-TextureRect.md) или с [Area3D](type-Area3D.md), который пересылает события ввода.

<a id="entry-6fbb03db64165e"></a>

### `push_input(event: InputEvent, in_local_coords: bool = false) → void`

[viewport.cpp, строка 3489](../source/scene/7d37141bff1285.html#f120)

Запускает заданное `event` в этом [Viewport](type-Viewport.md). Это можно использовать для передачи [InputEvent](type-InputEvent.md) между viewport или для локального применения входных данных, отправленных по сети или сохраненных в файле.
Если `in_local_coords` имеет значение `false`, позиция события находится в координатах встраиваемого устройства и будет преобразована в координаты viewport. Если `in_local_coords` имеет значение `true`, позиция события находится в координатах viewport.
Хотя этот метод служит той же цели, что и `Input.parse_input_event`, он не переназначает указанное `event` на основе настроек проекта, таких как `ProjectSettings.input_devices/pointing/emulate_touch_from_mouse`.
Вызов этого метода распространит вызовы на дочерние узлы для следующих методов в указанном порядке:
- `Node._input`
- `Control._gui_input` для узлов [Control](type-Control.md)
- `Node._shortcut_input`
- `Node._unhandled_key_input`
- `Node._unhandled_input`
Если более ранний метод помечает ввод как обработанный с помощью `set_input_as_handled`, любой более поздний метод в этом списке не будет вызван.
Если ни один из методов не обрабатывает событие и `physics_object_picking` равен `true`, событие используется для выбора физического объекта.

<a id="entry-6b5f52885a4ff4"></a>

### `push_text_input(text: String) → void`

[viewport.cpp, строка 2870](../source/scene/7d37141bff1285.html#f111)

Вспомогательный метод, который вызывает метод `set_text()` для текущего сфокусированного элемента управления [Control](type-Control.md), при условии, что он определен (например, если сфокусированный элемент управления — [Button](type-Button.md) или [LineEdit](type-LineEdit.md)).

<a id="entry-41361eac75382d"></a>

### `push_unhandled_input(event: InputEvent, in_local_coords: bool = false) → void`

[viewport.cpp, строка 3556](../source/scene/7d37141bff1285.html#f121)

Запускает заданное `event` в этом [Viewport](type-Viewport.md). Это можно использовать для передачи [InputEvent](type-InputEvent.md) между viewport или для локального применения входных данных, отправленных по сети или сохраненных в файле.
Если `in_local_coords` равно `false`, позиция события находится в координатах встраиваемого устройства и будет преобразована в координаты viewport. Если `in_local_coords` равно `true`, позиция события находится в координатах viewport.
Вызов этого метода распространит вызовы дочерних узлов для следующих методов в указанном порядке:
- `Node._shortcut_input`
- `Node._unhandled_key_input`
- `Node._unhandled_input`
Если более ранний метод помечает ввод как обработанный с помощью `set_input_as_handled`, любой более поздний метод в этом списке не будет вызван.
Если ни один из методов не обрабатывает событие и `physics_object_picking` равен `true`, событие используется для выбора физического объекта.
**Примечание:** Этот метод не распространяет события ввода на встроенные [Window](type-Window.md) или [SubViewport](type-SubViewport.md).

**deprecated** Вместо этого используйте `push_input`.

<a id="entry-cb4702c3f53dfb"></a>

### `set_canvas_cull_mask_bit(layer: int, enable: bool) → void`

[viewport.cpp, строка 4431](../source/scene/7d37141bff1285.html#f212)

Установить/снять отдельные биты на маске слоя рендеринга. Это упрощает редактирование слоев этого [Viewport](type-Viewport.md).

<a id="entry-d14867b4a312e7"></a>

### `set_input_as_handled() → void`

[viewport.cpp, строка 3971](../source/scene/7d37141bff1285.html#f172)

Предотвращает дальнейшее распространение входных данных вверх по [SceneTree](type-SceneTree.md).
**Примечание:** Это не влияет на методы в [Input](type-Input.md), только на способ распространения событий.

<a id="entry-1b1966c0ac15a9"></a>

### `set_positional_shadow_atlas_quadrant_subdiv(quadrant: int, subdiv: int) → void`

[viewport.cpp, строка 1446](../source/scene/7d37141bff1285.html#f66)

Аргумент `subdiv` · Перечисление `Viewport.PositionalShadowAtlasQuadrantSubdiv`

Устанавливает количество подразделов для использования в указанном квадранте. Большее количество подразделов позволяет иметь больше теней в сцене одновременно, но снижает качество теней. Хорошей практикой является наличие квадрантов с различным количеством подразделов и как можно меньшим количеством подразделов.

<a id="entry-71535de1e4d0d9"></a>

### `update_mouse_cursor_state() → void`

[viewport.cpp, строка 4412](../source/scene/7d37141bff1285.html#f209)

Принудительно мгновенно обновлять дисплей на основе текущего положения курсора мыши. Это включает обновление формы курсора мыши и отправку необходимых сигналов `Control.mouse_entered`, `CollisionObject2D.mouse_entered`, `CollisionObject3D.mouse_entered` и `Window.mouse_entered` и их соответствующих аналогов `mouse_exited`.

<a id="entry-08dd02fc676650"></a>

### `warp_mouse(position: Vector2) → void`

[viewport.cpp, строка 1502](../source/scene/7d37141bff1285.html#f70)

Перемещает указатель мыши в указанную позицию в этом [Viewport](type-Viewport.md), используя систему координат этого [Viewport](type-Viewport.md).
**Примечание:** `warp_mouse` поддерживается только в Windows, macOS и Linux. Он не действует на Android, iOS и Web.

## Свойства

<a id="entry-40e4e8073e01c7"></a>

### `anisotropic_filtering_level`

Тип `int` · Запись `set_anisotropic_filtering_level` · Чтение `get_anisotropic_filtering_level` · Перечисление `Viewport.AnisotropicFiltering` · По умолчанию `2`

Устанавливает максимальное количество выборок при использовании анизотропной фильтрации текстур (как степень двойки). Большее количество выборок приведет к более резким текстурам под косыми углами, но это более затратно для вычисления. Значение `0` принудительно отключает анизотропную фильтрацию, даже для материалов, где она включена.
Уровень анизотропной фильтрации также влияет на декали и проекторы света, если они настроены на использование анизотропной фильтрации. См. `ProjectSettings.rendering/textures/decals/filter` и `ProjectSettings.rendering/textures/light_projectors/filter`.
**Примечание:** В 3D, чтобы эта настройка имела эффект, установите `BaseMaterial3D.texture_filter` на `BaseMaterial3D.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS_ANISOTROPIC` или `BaseMaterial3D.TEXTURE_FILTER_NEAREST_WITH_MIPMAPS_ANISOTROPIC` для материалов.
**Примечание:** В 2D, чтобы эта настройка имела эффект, установите `CanvasItem.texture_filter` на `CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS_ANISOTROPIC` или `CanvasItem.TEXTURE_FILTER_NEAREST_WITH_MIPMAPS_ANISOTROPIC` на узле [CanvasItem](type-CanvasItem.md), отображающем текстуру (или в [CanvasTexture](type-CanvasTexture.md)). Однако анизотропная фильтрация редко бывает полезна в 2D, поэтому включайте ее для текстур в 2D только в том случае, если это создает значимую визуальную разницу.

<a id="entry-4f2bce4f25a7be"></a>

### `audio_listener_enable_2d`

Тип `bool` · Запись `set_as_audio_listener_2d` · Чтение `is_audio_listener_2d` · По умолчанию `false`

Если `true`, область просмотра будет обрабатывать 2D-аудиопотоки.

<a id="entry-0daf3d951915f6"></a>

### `audio_listener_enable_3d`

Тип `bool` · Запись `set_as_audio_listener_3d` · Чтение `is_audio_listener_3d` · По умолчанию `false`

Если `true`, область просмотра будет обрабатывать 3D-аудиопотоки.

<a id="entry-cb9b7b818797b2"></a>

### `canvas_cull_mask`

Тип `int` · Запись `set_canvas_cull_mask` · Чтение `get_canvas_cull_mask` · По умолчанию `4294967295`

Слои рендеринга, в которых этот [Viewport](type-Viewport.md) отображает узлы [CanvasItem](type-CanvasItem.md).
**Примечание:** [CanvasItem](type-CanvasItem.md) не наследует слои видимости своих родительских элементов. Подробности см. в описании `CanvasItem.visibility_layer`.

<a id="entry-17784d30d367f6"></a>

### `canvas_item_default_texture_filter`

Тип `int` · Запись `set_default_canvas_item_texture_filter` · Чтение `get_default_canvas_item_texture_filter` · Перечисление `Viewport.DefaultCanvasItemTextureFilter` · По умолчанию `1`

Режим фильтрации по умолчанию, используемый узлами [CanvasItem](type-CanvasItem.md) в этом окне просмотра.

<a id="entry-6844791f741f72"></a>

### `canvas_item_default_texture_repeat`

Тип `int` · Запись `set_default_canvas_item_texture_repeat` · Чтение `get_default_canvas_item_texture_repeat` · Перечисление `Viewport.DefaultCanvasItemTextureRepeat` · По умолчанию `0`

Режим повтора по умолчанию, используемый узлами [CanvasItem](type-CanvasItem.md) в этом окне просмотра.

<a id="entry-cbe10abbed7e96"></a>

### `canvas_transform`

Тип `Transform2D` · Запись `set_canvas_transform` · Чтение `get_canvas_transform`

Преобразование холста вьюпорта, полезное для изменения положения на экране всех дочерних [CanvasItem](type-CanvasItem.md). Это относительно глобального преобразования холста вьюпорта.

<a id="entry-d1d74bef22a75f"></a>

### `debug_draw`

Тип `int` · Запись `set_debug_draw` · Чтение `get_debug_draw` · Перечисление `Viewport.DebugDraw` · По умолчанию `0`

Режим наложения для тестирования визуализированной геометрии в целях отладки.

<a id="entry-cec3ce1ad412b1"></a>

### `disable_3d`

Тип `bool` · Запись `set_disable_3d` · Чтение `is_3d_disabled` · По умолчанию `false`

Отключить 3D-рендеринг (но сохранить 2D-рендеринг).

<a id="entry-96f138ecb35f0f"></a>

### `fsr_sharpness`

Тип `float` · Запись `set_fsr_sharpness` · Чтение `get_fsr_sharpness` · По умолчанию `0.2`

Определяет, насколько резким будет увеличенное изображение при использовании режима увеличения FSR. Резкость уменьшается вдвое с каждым целым числом. Значения варьируются от 0,0 (максимальная резкость) до 2,0. Значения выше 2,0 не будут иметь видимого значения.
Чтобы управлять этим свойством в корневом окне просмотра, задайте настройку проекта `ProjectSettings.rendering/scaling_3d/fsr_sharpness`.

<a id="entry-dc240bd8cb7d9f"></a>

### `global_canvas_transform`

Тип `Transform2D` · Запись `set_global_canvas_transform` · Чтение `get_global_canvas_transform`

Глобальное преобразование холста вьюпорта. Преобразование холста относительно этого.

<a id="entry-6529db7e27b277"></a>

### `gui_disable_input`

Тип `bool` · Запись `set_disable_input` · Чтение `is_input_disabled` · По умолчанию `false`

Если `true`, область просмотра не будет получать входные (Input) события.

<a id="entry-214e3a9a34ded9"></a>

### `gui_drag_threshold`

Тип `int` · Запись `set_drag_threshold` · Чтение `get_drag_threshold` · По умолчанию `10`

Минимальное расстояние, на которое должен переместиться курсор мыши при нажатии, прежде чем начнется операция перетаскивания.

<a id="entry-9e8a2b6d1ce180"></a>

### `gui_embed_subwindows`

Тип `bool` · Запись `set_embedding_subwindows` · Чтение `is_embedding_subwindows` · По умолчанию `false`

Если `true`, подокна (всплывающие окна и диалоги) будут встроены в окно приложения как узлы, подобные элементам управления. Если `false`, они будут отображаться как отдельные окна, управляемые операционной системой.

<a id="entry-24b604f66e0f23"></a>

### `gui_snap_controls_to_pixels`

Тип `bool` · Запись `set_snap_controls_to_pixels` · Чтение `is_snap_controls_to_pixels_enabled` · По умолчанию `true`

Если `true`, элементы управления графическим интерфейсом в области просмотра будут располагаться идеально по пикселям.

<a id="entry-1cfc45acceaa8c"></a>

### `handle_input_locally`

Тип `bool` · Запись `set_handle_input_locally` · Чтение `is_handling_input_locally` · По умолчанию `true`

Если `true`, эта область просмотра будет отмечать входящие события ввода как обработанные ею самой. Если `false`, это будет сделано первой родительской областью просмотра, которая настроена на локальную обработку ввода.
[SubViewportContainer](type-SubViewportContainer.md) автоматически установит это свойство в `false` для [Viewport](type-Viewport.md), содержащегося внутри него.
См. также `set_input_as_handled` и `is_input_handled`.

<a id="entry-8725318afc2d1b"></a>

### `mesh_lod_threshold`

Тип `float` · Запись `set_mesh_lod_threshold` · Чтение `get_mesh_lod_threshold` · По умолчанию `1.0`

Автоматическое смещение LOD для использования сеток, визуализируемых в [Viewport](type-Viewport.md) (аналогично `ReflectionProbe.mesh_lod_threshold`). Более высокие значения будут использовать менее подробные версии сеток, которые имеют сгенерированные вариации LOD. Если установлено значение `0.0`, автоматический LOD отключен. Увеличьте `mesh_lod_threshold`, чтобы повысить производительность за счет детализации геометрии.
Чтобы управлять этим свойством в корневом viewport, задайте настройку проекта `ProjectSettings.rendering/mesh_lod/lod_change/threshold_pixels`.
**Примечание:** В зависимости от атрибутов сетки (цвета вершин, формы смешивания и т. д.) для сетки может быть сгенерировано меньше уровней LOD, чтобы избежать видимых искажений сетки после применения цветов вершин или форм смешивания. Сетки с очень малым количеством вершин также не будут иметь сгенерированных LOD, что означает, что этот параметр не повлияет на них. В целом этот параметр оказывает наибольшее влияние на статические сетки с большим количеством вершин.
**Примечание:** `mesh_lod_threshold` не влияет на диапазоны видимости [GeometryInstance3D](type-GeometryInstance3D.md) (также известные как «ручной» LOD или иерархический LOD).

<a id="entry-a9f4f814bc60e1"></a>

### `msaa_2d`

Тип `int` · Запись `set_msaa_2d` · Чтение `get_msaa_2d` · Перечисление `Viewport.MSAA` · По умолчанию `0`

Режим сглаживания с несколькими выборками для рендеринга 2D/Canvas. Более высокое число приводит к более гладким краям за счет значительного ухудшения производительности. Значение `Viewport.MSAA_2X` или `Viewport.MSAA_4X` является наилучшим, если только вы не нацелены на очень высокопроизводительные системы. Это не влияет на сглаживание, вызванное шейдером, или сглаживание текстур.
См. также `ProjectSettings.rendering/anti_aliasing/quality/msaa_2d` и `RenderingServer.viewport_set_msaa_2d`.

<a id="entry-8fab3049566115"></a>

### `msaa_3d`

Тип `int` · Запись `set_msaa_3d` · Чтение `get_msaa_3d` · Перечисление `Viewport.MSAA` · По умолчанию `0`

Режим сглаживания мультисэмпла для 3D-рендеринга. Более высокое число приводит к более гладким краям за счет значительного ухудшения производительности. Значение `Viewport.MSAA_2X` или `Viewport.MSAA_4X` является лучшим, если только вы не нацелены на очень высокопроизводительные системы. См. также билинейное масштабирование 3D `scaling_3d_mode` для суперсэмплинга, которое обеспечивает более высокое качество, но гораздо более затратно. Это не влияет на сглаживание, вызванное шейдером, или сглаживание текстур.
См. также `ProjectSettings.rendering/anti_aliasing/quality/msaa_3d` и `RenderingServer.viewport_set_msaa_3d`.

<a id="entry-1ffc54de9713fd"></a>

### `oversampling`

Тип `bool` · Запись `set_use_oversampling` · Чтение `is_using_oversampling` · По умолчанию `true`

Если `true` и выполняется одно из следующих условий: установлены `SubViewport.size_2d_override_stretch` и `SubViewport.size_2d_override`, установлен `Window.content_scale_factor` и включено масштабирование, установлен `oversampling_override`, включены передискретизация шрифта и [DPITexture](type-DPITexture.md).

<a id="entry-3732a9fa171a64"></a>

### `oversampling_override`

Тип `float` · Запись `set_oversampling_override` · Чтение `get_oversampling_override` · По умолчанию `0.0`

Если значение больше нуля, это значение используется как коэффициент передискретизации шрифта, в противном случае передискретизация равна масштабу области просмотра.

<a id="entry-126565e426e926"></a>

### `own_world_3d`

Тип `bool` · Запись `set_use_own_world_3d` · Чтение `is_using_own_world_3d` · По умолчанию `false`

Если `true`, область просмотра будет использовать уникальную копию [World3D](type-World3D.md), определенную в `world_3d`.

<a id="entry-f3b676bf673813"></a>

### `physics_interpolation_mode`

Тип `int` · Запись `set_physics_interpolation_mode` · Чтение `get_physics_interpolation_mode` · Переопределяет `Node` · Перечисление `Node.PhysicsInterpolationMode` · По умолчанию `1`

Свойство унаследовано от [Node](type-Node.md). Здесь приведено значение для Viewport.

Режим интерполяции физики для данного узла. Действует только в том случае, если `ProjectSettings.physics/common/physics_interpolation` или `SceneTree.physics_interpolation` имеет значение `true`.
По умолчанию узлы наследуют режим интерполяции физики от своего родителя. Это свойство может включать или отключать интерполяцию физики индивидуально для каждого узла, независимо от режима интерполяции физики их родителей.
**Примечание:** В некоторых типах узлов, таких как [VehicleWheel3D](type-VehicleWheel3D.md), интерполяция физики отключена по умолчанию, поскольку они используют собственное решение.
**Примечание:** При телепортации узла в удалённое положение рекомендуется временно отключить интерполяцию с помощью `Node.reset_physics_interpolation` *после* перемещения узла. Это позволит избежать визуального перехода между старым и новым положением.

<a id="entry-62d4c814de8c5d"></a>

### `physics_object_picking`

Тип `bool` · Запись `set_physics_object_picking` · Чтение `get_physics_object_picking` · По умолчанию `false`

Если `true`, объекты, отображаемые областью просмотра, становятся предметами процесса выбора мышью.
**Примечание:** Количество одновременно выбираемых объектов ограничено 64, и они выбираются в неопределенном порядке, который может быть разным в каждом процессе выбора.

<a id="entry-1a955bb8dd9aee"></a>

### `physics_object_picking_first_only`

Тип `bool` · Запись `set_physics_object_picking_first_only` · Чтение `get_physics_object_picking_first_only` · По умолчанию `false`

Если `true`, сигнал input_event будет отправлен только одному физическому объекту в процессе выбора мыши. Если вы хотите получить только верхний объект, вы также должны включить `physics_object_picking_sort`.
Если `false`, сигнал input_event будет отправлен всем физическим объектам в процессе выбора мыши.
Это применимо только к выбору объекта 2D CanvasItem.

<a id="entry-5c260401738bc4"></a>

### `physics_object_picking_sort`

Тип `bool` · Запись `set_physics_object_picking_sort` · Чтение `get_physics_object_picking_sort` · По умолчанию `false`

Если `true`, объекты получают события выбора мыши, отсортированные в первую очередь по их `CanvasItem.z_index` и во вторую очередь по их положению в дереве сцены. Если `false`, порядок не определен.
**Примечание:** Этот параметр отключен по умолчанию из-за его потенциально дорогостоящих вычислительных затрат.
**Примечание:** Сортировка происходит после выбора выбираемых объектов. Из-за ограничения в 64 одновременно выбираемых объекта не гарантируется, что объект с наивысшим `CanvasItem.z_index` получит событие выбора.

<a id="entry-db30933ae02001"></a>

### `positional_shadow_atlas_16_bits`

Тип `bool` · Запись `set_positional_shadow_atlas_16_bits` · Чтение `get_positional_shadow_atlas_16_bits` · По умолчанию `true`

Используйте 16 бит для карты глубины тени omni/spot. Включение этого параметра приводит к снижению точности теней и может привести к появлению акне в тенях, но может привести к повышению производительности на некоторых устройствах.

<a id="entry-de619543cd6c62"></a>

### `positional_shadow_atlas_quad_0`

Тип `int` · Запись `set_positional_shadow_atlas_quadrant_subdiv` · Чтение `get_positional_shadow_atlas_quadrant_subdiv` · Перечисление `Viewport.PositionalShadowAtlasQuadrantSubdiv` · По умолчанию `2`

Величина подразделения первого квадранта на теневом атласе.

<a id="entry-05320a16f297b0"></a>

### `positional_shadow_atlas_quad_1`

Тип `int` · Запись `set_positional_shadow_atlas_quadrant_subdiv` · Чтение `get_positional_shadow_atlas_quadrant_subdiv` · Перечисление `Viewport.PositionalShadowAtlasQuadrantSubdiv` · По умолчанию `2`

Величина подразделения второго квадранта на теневом атласе.

<a id="entry-8242df554a3ebf"></a>

### `positional_shadow_atlas_quad_2`

Тип `int` · Запись `set_positional_shadow_atlas_quadrant_subdiv` · Чтение `get_positional_shadow_atlas_quadrant_subdiv` · Перечисление `Viewport.PositionalShadowAtlasQuadrantSubdiv` · По умолчанию `3`

Величина подразделения третьего квадранта на теневом атласе.

<a id="entry-0a8ba51adcab0f"></a>

### `positional_shadow_atlas_quad_3`

Тип `int` · Запись `set_positional_shadow_atlas_quadrant_subdiv` · Чтение `get_positional_shadow_atlas_quadrant_subdiv` · Перечисление `Viewport.PositionalShadowAtlasQuadrantSubdiv` · По умолчанию `4`

Величина подразделения четвертого квадранта на теневом атласе.

<a id="entry-1426fc12df7037"></a>

### `positional_shadow_atlas_size`

Тип `int` · Запись `set_positional_shadow_atlas_size` · Чтение `get_positional_shadow_atlas_size` · По умолчанию `2048`

Разрешение теневого атласа (используется для всенаправленного и точечного освещения). Значение округляется до ближайшей степени 2.
**Примечание:** Если установлено значение `0`, позиционные тени вообще не будут видны. Это может значительно повысить производительность на слабых системах за счет снижения нагрузки как на ЦП, так и на ГП (поскольку для отрисовки сцены без теней требуется меньше вызовов отрисовки).

<a id="entry-27ad9a72cc31b0"></a>

### `scaling_3d_mode`

Тип `int` · Запись `set_scaling_3d_mode` · Чтение `get_scaling_3d_mode` · Перечисление `Viewport.Scaling3DMode` · По умолчанию `0`

Устанавливает режим масштабирования 3D. Билинейный масштаб рендерит с разным разрешением для либо недостаточной, либо избыточной выборки области просмотра. FidelityFX Super Resolution 1.0, сокращенно FSR, — это технология масштабирования, которая создает высококачественные изображения с высокой частотой кадров с помощью пространственно-ориентированного алгоритма масштабирования. FSR немного дороже билинейного, но обеспечивает значительно более высокое качество изображения. FSR следует использовать там, где это возможно.
Чтобы управлять этим свойством в корневой области просмотра, задайте настройку проекта `ProjectSettings.rendering/scaling_3d/mode`.

<a id="entry-9383154f2e4d84"></a>

### `scaling_3d_scale`

Тип `float` · Запись `set_scaling_3d_scale` · Чтение `get_scaling_3d_scale` · По умолчанию `1.0`

Масштабирует буфер 3D-рендеринга на основе размера области просмотра, использует фильтр изображения, указанный в `ProjectSettings.rendering/scaling_3d/mode`, для масштабирования выходного изображения до полного размера области просмотра. Значения ниже `1.0` можно использовать для ускорения 3D-рендеринга за счет качества (недостаточная выборка). Значения выше `1.0` допустимы только для билинейного режима и могут использоваться для улучшения качества 3D-рендеринга за счет высокой производительности (суперсэмплинг). См. также `ProjectSettings.rendering/anti_aliasing/quality/msaa_3d` для сглаживания с несколькими выборками, которое значительно дешевле, но сглаживает только края полигонов.
При использовании масштабирования FSR AMD рекомендует предоставлять пользователям следующие значения в качестве предустановленных параметров «Ультра качество: 0,77», «Качество: 0,67», «Сбалансированное: 0,59», «Производительность: 0,5» вместо предоставления всего масштаба.
Чтобы управлять этим свойством в корневом окне просмотра, задайте настройку проекта `ProjectSettings.rendering/scaling_3d/scale`.

<a id="entry-cc71f560c3f67f"></a>

### `screen_space_aa`

Тип `int` · Запись `set_screen_space_aa` · Чтение `get_screen_space_aa` · Перечисление `Viewport.ScreenSpaceAA` · По умолчанию `0`

Устанавливает используемый метод сглаживания экранного пространства. Сглаживание экранного пространства работает путем выборочного размывания краев в шейдере постобработки. Оно отличается от MSAA, который берет несколько образцов покрытия при рендеринге объектов. Методы сглаживания экранного пространства обычно быстрее, чем MSAA, и сглаживают зеркальное сглаживание, но, как правило, делают сцены размытыми.
См. также `ProjectSettings.rendering/anti_aliasing/quality/screen_space_aa` и `RenderingServer.viewport_set_screen_space_aa`.

<a id="entry-6e0c7b48eae6ce"></a>

### `sdf_oversize`

Тип `int` · Запись `set_sdf_oversize` · Чтение `get_sdf_oversize` · Перечисление `Viewport.SDFOversize` · По умолчанию `1`

Управляет тем, какая часть исходного размера области просмотра должна быть покрыта 2D-полем расстояния со знаком. Этот SDF может быть выбран в шейдерах [CanvasItem](type-CanvasItem.md) и также используется для столкновения [GPUParticles2D](type-GPUParticles2D.md). Более высокие значения позволяют учитывать части окклюдеров, расположенных за пределами области просмотра, в сгенерированном поле расстояния со знаком, за счет производительности. Если вы заметили, что частицы падают через [LightOccluder2D](type-LightOccluder2D.md), когда окклюдеры покидают область просмотра, увеличьте этот параметр.
Процент добавляется на каждой оси и с обеих сторон. Например, при значении по умолчанию `SDF_OVERSIZE_120_PERCENT` поле расстояния со знаком будет покрывать 20% размера области просмотра за пределами области просмотра с каждой стороны (сверху, справа, снизу, слева).

<a id="entry-389ba6ac252060"></a>

### `sdf_scale`

Тип `int` · Запись `set_sdf_scale` · Чтение `get_sdf_scale` · Перечисление `Viewport.SDFScale` · По умолчанию `1`

Масштаб разрешения для использования в 2D-поле расстояний со знаком. Более высокие значения приводят к более точному и стабильному полю расстояний со знаком при движении камеры, за счет производительности.

<a id="entry-e22352739f5eef"></a>

### `snap_2d_transforms_to_pixel`

Тип `bool` · Запись `set_snap_2d_transforms_to_pixel` · Чтение `is_snap_2d_transforms_to_pixel_enabled` · По умолчанию `false`

Если `true`, узлы [CanvasItem](type-CanvasItem.md) будут внутренне привязаны к полным пикселям. Их положение все еще может быть субпиксельным, но десятичные знаки не будут иметь эффекта. Это может привести к более четкому виду за счет менее плавного движения, особенно если включено сглаживание [Camera2D](type-Camera2D.md).

<a id="entry-cd25d09aa1c441"></a>

### `snap_2d_vertices_to_pixel`

Тип `bool` · Запись `set_snap_2d_vertices_to_pixel` · Чтение `is_snap_2d_vertices_to_pixel_enabled` · По умолчанию `false`

Если `true`, вершины узлов [CanvasItem](type-CanvasItem.md) будут привязаны к полным пикселям. Влияет только на конечные положения вершин, а не на преобразования. Это может привести к более четкому виду за счет менее плавного движения, особенно если включено сглаживание [Camera2D](type-Camera2D.md).

<a id="entry-1ea506851ba75c"></a>

### `texture_mipmap_bias`

Тип `float` · Запись `set_texture_mipmap_bias` · Чтение `get_texture_mipmap_bias` · По умолчанию `0.0`

Влияет на окончательную резкость текстуры, считывая с более низкой или более высокой mip-карты (также называется «смещением уровня детализации текстуры»). Отрицательные значения делают текстуры с mip-картой более резкими, но более зернистыми при просмотре на расстоянии, в то время как положительные значения делают текстуры с mip-картой более размытыми (даже при просмотре вблизи).
Включение временного сглаживания (`use_taa`) автоматически применит смещение `-0.5` к этому значению, а включение FXAA (`screen_space_aa`) автоматически применит смещение `-0.25` к этому значению. Если TAA и FXAA включены одновременно, к этому значению применяется смещение `-0.75`.
Чтобы управлять этим свойством в корневом окне просмотра, задайте настройку проекта `ProjectSettings.rendering/textures/default_filters/texture_mipmap_bias`.
**Примечание:** Если `scaling_3d_scale` меньше `1.0` (исключительно), `texture_mipmap_bias` используется для настройки автоматического смещения mipmap, которое вычисляется внутренне на основе коэффициента масштабирования. Формула для этого: `log2(scaling_3d_scale) + mipmap_bias`.
**Примечание:** Это свойство поддерживается только в рендерерах Forward+ и Mobile, но не в Compatibility. В Compatibility это свойство всегда обрабатывается так, как если бы оно было установлено в `0.0`.

<a id="entry-e9be177b2c655f"></a>

### `transparent_bg`

Тип `bool` · Запись `set_transparent_background` · Чтение `has_transparent_background` · По умолчанию `false`

Если `true`, то фон окна просмотра должен быть прозрачным.
**Примечание:** Из-за технических ограничений некоторые функции рендеринга отключаются, когда окно просмотра имеет прозрачный фон. В настоящее время это относится к отражениям в экранном пространстве, рассеиванию под поверхностью и глубине резкости (DOF).

<a id="entry-262e031d45f999"></a>

### `use_debanding`

Тип `bool` · Запись `set_use_debanding` · Чтение `is_using_debanding` · По умолчанию `false`

При использовании рендереров Mobile или Forward+ установите параметр `use_debanding`, чтобы включить или отключить функцию устранения полос в этом [Viewport](type-Viewport.md). Если `use_hdr_2d` имеет значение `false`, 2D-рендеринг *не* затрагивается устранением полос, если только `Environment.background_mode` не имеет значения `Environment.BG_CANVAS`. Если `use_hdr_2d` имеет значение `true`, устранение полос будет применяться только в том случае, если это корневой [Viewport](type-Viewport.md), и повлияет на весь 2D и 3D рендеринг, включая элементы холста.
Параметр `use_debanding` не оказывает никакого эффекта при использовании метода рендеринга Compatibility. Мобильный рендерер также может использовать сглаживание материалов, которое можно установить с помощью `RenderingServer.material_set_use_debanding` или настроить с помощью `ProjectSettings.rendering/anti_aliasing/quality/use_debanding`.
См. также `ProjectSettings.rendering/anti_aliasing/quality/use_debanding`, `RenderingServer.material_set_use_debanding` и `RenderingServer.viewport_set_use_debanding`.

<a id="entry-ad19c083de1e56"></a>

### `use_hdr_2d`

Тип `bool` · Запись `set_use_hdr_2d` · Чтение `is_using_hdr_2d` · По умолчанию `false`

Если `true`, 2D-рендеринг будет использовать буфер кадров в формате RGBA16 с высоким динамическим диапазоном (HDR). Кроме того, 2D-рендеринг будет выполняться на линейных значениях и будет преобразован с использованием соответствующей функции преобразования непосредственно перед выводом на экран (если область просмотра подключена к экрану).
На практике это означает, что конечный результат области просмотра не будет ограничен диапазоном `0-1` и может использоваться в 3D-рендеринге без корректировки цветового кодирования. Это позволяет 2D-рендерингу использовать преимущества эффектов, требующих высокого динамического диапазона (например, 2D-свечение), а также существенно улучшает внешний вид эффектов, требующих высокодетализированных градиентов.

<a id="entry-752ae066e1f682"></a>

### `use_occlusion_culling`

Тип `bool` · Запись `set_use_occlusion_culling` · Чтение `is_using_occlusion_culling` · По умолчанию `false`

Если `true`, узлы [OccluderInstance3D](type-OccluderInstance3D.md) будут использоваться для отсечения окклюзии в 3D для этого окна просмотра. Для корневого окна просмотра `ProjectSettings.rendering/occlusion_culling/use_occlusion_culling` вместо этого должно быть установлено на `true`.
**Примечание:** Включение отсечения окклюзии имеет затраты на ЦП. Включайте отсечение окклюзии только в том случае, если вы действительно планируете его использовать, и подумайте, может ли ваша сцена действительно выиграть от отсечения окклюзии. Большие открытые сцены с небольшим количеством или без объектов, блокирующих вид, как правило, не получат большой выгоды от отсечения окклюзии. Большие открытые сцены, как правило, больше выигрывают от LOD сетки и диапазонов видимости (`GeometryInstance3D.visibility_range_begin` и `GeometryInstance3D.visibility_range_end`) по сравнению с отсечением окклюзии.
**Примечание:** Из-за ограничений памяти occlusion culling не поддерживается по умолчанию в шаблонах веб-экспорта. Его можно включить, скомпилировав пользовательские шаблоны веб-экспорта с `module_raycast_enabled=yes`.

<a id="entry-c8a8ca62692556"></a>

### `use_taa`

Тип `bool` · Запись `set_use_taa` · Чтение `is_using_taa` · По умолчанию `false`

Включает временное сглаживание для этого окна просмотра. TAA работает путем дрожания камеры и накопления изображений последних отрисованных кадров, рендеринг вектора движения используется для учета движения камеры и объекта.
**Примечание:** Реализация еще не завершена, некоторые визуальные экземпляры, такие как частицы и сетки со скинами, могут показывать артефакты.
См. также `ProjectSettings.rendering/anti_aliasing/quality/use_taa` и `RenderingServer.viewport_set_use_taa`.

<a id="entry-e99ea901df282c"></a>

### `use_xr`

Тип `bool` · Запись `set_use_xr` · Чтение `is_using_xr` · По умолчанию `false`

Если `true`, область просмотра будет использовать основной интерфейс XR для рендеринга вывода XR. Когда это применимо, это может привести к стереоскопическому изображению и полученному рендеру, выводимому на гарнитуру.

<a id="entry-f84dfcec2fe1b0"></a>

### `vrs_mode`

Тип `int` · Запись `set_vrs_mode` · Чтение `get_vrs_mode` · Перечисление `Viewport.VRSMode` · По умолчанию `0`

Режим Variable Rate Shading (VRS), используемый для этого окна просмотра. Обратите внимание, если оборудование не поддерживает VRS, это свойство игнорируется.

<a id="entry-6fae8bc0f858a5"></a>

### `vrs_texture`

Тип `Texture2D` · Запись `set_vrs_texture` · Чтение `get_vrs_texture`

Текстура, используемая, когда `vrs_mode` установлен на `Viewport.VRS_TEXTURE`.
Текстура *должна* использовать формат сжатия без потерь, чтобы цвета можно было точно сопоставить. Следующие плотности VRS сопоставляются с различными цветами, причем более яркие цвета представляют более низкий уровень точности затенения:


```
- 1×1 = rgb(0, 0, 0) - #000000
- 1×2 = rgb(0, 85, 0) - #005500
- 2×1 = rgb(85, 0, 0) - #550000
- 2×2 = rgb(85, 85, 0) - #555500
- 2×4 = rgb(85, 170, 0) - #55aa00
- 4×2 = rgb(170, 85, 0) - #aa5500
- 4×4 = rgb(170, 170, 0) - #aaaa00
- 4×8 = rgb(170, 255, 0) - #aaff00 - Не поддерживается на большинстве оборудования
- 8×4 = rgb(255, 170, 0) - #ffaa00 - Не поддерживается на большинстве оборудования
- 8×8 = rgb(255, 255, 0) - #ffff00 - Не поддерживается на большинстве оборудования
```

<a id="entry-ffe2f43bdc3b5c"></a>

### `vrs_update_mode`

Тип `int` · Запись `set_vrs_update_mode` · Чтение `get_vrs_update_mode` · Перечисление `Viewport.VRSUpdateMode` · По умолчанию `1`

Устанавливает режим обновления для Variable Rate Shading (VRS) для области просмотра. VRS требует, чтобы входная текстура была преобразована в формат, используемый методом VRS, поддерживаемым оборудованием. Режим обновления определяет, как часто это происходит. Если графический процессор не поддерживает VRS или VRS не включен, это свойство игнорируется.

<a id="entry-5f3223495f5696"></a>

### `world_2d`

Тип `World2D` · Запись `set_world_2d` · Чтение `get_world_2d`

Пользовательский [World2D](type-World2D.md), который можно использовать в качестве источника 2D-среды.

<a id="entry-d243c83212e486"></a>

### `world_3d`

Тип `World3D` · Запись `set_world_3d` · Чтение `get_world_3d`

Пользовательский [World3D](type-World3D.md), который можно использовать в качестве источника 3D-среды.

## Сигналы

<a id="entry-d03a61a23966a4"></a>

### `gui_focus_changed(node: Control)`

Выдается, когда узел управления захватывает фокус клавиатуры.
**Примечание:** Потеря фокуса узлом управления не приводит к выдаче этого сигнала.

<a id="entry-b3117f4a2b7b6e"></a>

### `size_changed()`

Выдается при изменении размера области просмотра, будь то изменение размера окна или каким-либо другим способом.

## Константы и перечисления

<a id="entry-b11bc7f515d831"></a>

### `SHADOW_ATLAS_QUADRANT_SUBDIV_DISABLED`

Значение `0` · Перечисление `PositionalShadowAtlasQuadrantSubdiv`

Этот квадрант не будет использоваться.

<a id="entry-e1ecb2f48d4280"></a>

### `SHADOW_ATLAS_QUADRANT_SUBDIV_1`

Значение `1` · Перечисление `PositionalShadowAtlasQuadrantSubdiv`

Этот квадрант будет использоваться только одной картой теней.

<a id="entry-25f101da743d41"></a>

### `SHADOW_ATLAS_QUADRANT_SUBDIV_4`

Значение `2` · Перечисление `PositionalShadowAtlasQuadrantSubdiv`

Этот квадрант будет разделен на 4 части и использован для 4 карт теней.

<a id="entry-74ac834a5e4904"></a>

### `SHADOW_ATLAS_QUADRANT_SUBDIV_16`

Значение `3` · Перечисление `PositionalShadowAtlasQuadrantSubdiv`

Этот квадрант будет разделен на 16 частей и будет использоваться для 16 карт теней.

<a id="entry-e72a4b56ca0a51"></a>

### `SHADOW_ATLAS_QUADRANT_SUBDIV_64`

Значение `4` · Перечисление `PositionalShadowAtlasQuadrantSubdiv`

Этот квадрант будет разделен на 64 части и будет использоваться для 64 карт теней.

<a id="entry-3d35fbea702d0c"></a>

### `SHADOW_ATLAS_QUADRANT_SUBDIV_256`

Значение `5` · Перечисление `PositionalShadowAtlasQuadrantSubdiv`

Этот квадрант будет разделен на 256 частей и использован до 256 карт теней. Если `positional_shadow_atlas_size` не очень высок, тени в этом квадранте будут иметь очень низкое разрешение.

<a id="entry-a3def8d5a16227"></a>

### `SHADOW_ATLAS_QUADRANT_SUBDIV_1024`

Значение `6` · Перечисление `PositionalShadowAtlasQuadrantSubdiv`

Этот квадрант будет разделен на 1024 части и использован до 1024 карт теней. Если `positional_shadow_atlas_size` не очень высок, тени в этом квадранте будут иметь очень низкое разрешение.

<a id="entry-a9c9a211107835"></a>

### `SHADOW_ATLAS_QUADRANT_SUBDIV_MAX`

Значение `7` · Перечисление `PositionalShadowAtlasQuadrantSubdiv`

Представляет размер перечисления `PositionalShadowAtlasQuadrantSubdiv`.

<a id="entry-53baeee30e8ddc"></a>

### `SCALING_3D_MODE_BILINEAR`

Значение `0` · Перечисление `Scaling3DMode`

Использовать билинейное масштабирование для 3D-буфера области просмотра. Величину масштабирования можно задать с помощью `scaling_3d_scale`. Значения меньше `1.0` приведут к недостаточной выборке, а значения больше `1.0` приведут к избыточной выборке. Значение `1.0` отключает масштабирование.

<a id="entry-89bce2982f86ff"></a>

### `SCALING_3D_MODE_FSR`

Значение `1` · Перечисление `Scaling3DMode`

Используйте масштабирование AMD FidelityFX Super Resolution 1.0 для 3D-буфера области просмотра. Величину масштабирования можно задать с помощью `scaling_3d_scale`. Значения меньше `1.0` приведут к масштабированию области просмотра с помощью FSR. Значения больше `1.0` не поддерживаются, и вместо этого будет использоваться билинейная понижающая дискретизация. Значение `1.0` отключает масштабирование.

<a id="entry-575eb61fc6f657"></a>

### `SCALING_3D_MODE_FSR2`

Значение `2` · Перечисление `Scaling3DMode`

Используйте масштабирование AMD FidelityFX Super Resolution 2.2 для 3D-буфера области просмотра. Величину масштабирования можно задать с помощью `Viewport.scaling_3d_scale`. Значения меньше `1.0` приведут к масштабированию области просмотра с использованием FSR2. Значения больше `1.0` не поддерживаются, и вместо этого будет использоваться билинейная понижающая дискретизация. Значение `1.0` будет использовать FSR2 при собственном разрешении в качестве решения TAA.

<a id="entry-c1cd1b9c9a90ad"></a>

### `SCALING_3D_MODE_METALFX_SPATIAL`

Значение `3` · Перечисление `Scaling3DMode`

Используйте [MetalFX spatial upscaler](https://developer.apple.com/documentation/metalfx/mtlfxspatialscaler#overview) для 3D-буфера области просмотра.
Величину масштабирования можно задать с помощью `scaling_3d_scale`.
Значения меньше `1.0` приведут к масштабированию области просмотра с помощью MetalFX. Значения больше `1.0` не поддерживаются, и вместо них будет использоваться билинейная понижающая дискретизация. Значение `1.0` отключает масштабирование.
Дополнительная информация: [MetalFX](https://developer.apple.com/documentation/metalfx).
**Примечание:** Поддерживается только при использовании драйвера рендеринга Metal, что ограничивает этот режим масштабирования macOS и iOS.

<a id="entry-67a40391e2ba9d"></a>

### `SCALING_3D_MODE_METALFX_TEMPORAL`

Значение `4` · Перечисление `Scaling3DMode`

Используйте [MetalFX temporal upscaler](https://developer.apple.com/documentation/metalfx/mtlfxtemporalscaler#overview) для 3D-буфера области просмотра.
Величину масштабирования можно задать с помощью `scaling_3d_scale`. Чтобы определить минимальный масштаб ввода, используйте метод `RenderingDevice.limit_get` с `RenderingDevice.LIMIT_METALFX_TEMPORAL_SCALER_MIN_SCALE`.
Значения меньше `1.0` приведут к масштабированию области просмотра с помощью MetalFX. Значения больше `1.0` не поддерживаются, и вместо этого будет использоваться билинейная понижающая дискретизация. Значение `1.0` будет использовать MetalFX в собственном разрешении в качестве решения TAA.
Дополнительная информация: [MetalFX](https://developer.apple.com/documentation/metalfx).
**Примечание:** Поддерживается только при использовании драйвера рендеринга Metal, что ограничивает этот режим масштабирования macOS и iOS.

<a id="entry-b9515fae619d6b"></a>

### `SCALING_3D_MODE_NEAREST`

Значение `5` · Перечисление `Scaling3DMode`

Использует фильтрацию по ближайшему соседу для 3D-буфера окна просмотра. Это выглядит более чётко, чем `SCALING_3D_MODE_BILINEAR`, и не требует дополнительных затрат на рендеринг. Величина масштабирования может быть установлена с помощью `scaling_3d_scale`. Значения больше `1.0` не поддерживаются, вместо этого будет использоваться билинейное уменьшение. Значение `1.0` отключает масштабирование.
**Примечание:** При использовании режима масштабирования **Nearest** для избежания неравномерного масштабирования пикселей настоятельно рекомендуется использовать значение, равное целочисленному делителю с делимым `1`. Например, лучше всего использовать масштаб `0.5` (1/2), `0.3333` (1/3), `0.25` (1/4), `0.2` (1/5) и так далее.

<a id="entry-65a41de2d4d5d8"></a>

### `SCALING_3D_MODE_MAX`

Значение `6` · Перечисление `Scaling3DMode`

Представляет размер перечисления `Scaling3DMode`.

<a id="entry-e3ec3cbf062bd2"></a>

### `MSAA_DISABLED`

Значение `0` · Перечисление `MSAA`

Режим сглаживания Multisample отключен. Это значение по умолчанию, а также самая быстрая настройка.

<a id="entry-d7a809f3355fcc"></a>

### `MSAA_2X`

Значение `1` · Перечисление `MSAA`

Используйте 2× Multisample Antialiasing. Это имеет умеренные затраты производительности. Это помогает заметно уменьшить алиасинг, но 4× MSAA все равно выглядит значительно лучше.

<a id="entry-61d9b8ab2e2b19"></a>

### `MSAA_4X`

Значение `2` · Перечисление `MSAA`

Использовать 4× Multisample Antialiasing. Это значительно снижает производительность и, как правило, является хорошим компромиссом между производительностью и качеством.

<a id="entry-af4cc05a00d80e"></a>

### `MSAA_8X`

Значение `3` · Перечисление `MSAA`

Используйте 8× Multisample Antialiasing. Это очень дорого обходится производительности. Разница между 4× и 8× MSAA не всегда может быть видна в реальных игровых условиях. Вероятно, не поддерживается на слабом и старом оборудовании.

<a id="entry-d63c566c31cf50"></a>

### `MSAA_MAX`

Значение `4` · Перечисление `MSAA`

Представляет размер перечисления `MSAA`.

<a id="entry-633998fb087942"></a>

### `ANISOTROPY_DISABLED`

Значение `0` · Перечисление `AnisotropicFiltering`

Анизотропная фильтрация отключена.

<a id="entry-cbb33ec84fcb10"></a>

### `ANISOTROPY_2X`

Значение `1` · Перечисление `AnisotropicFiltering`

Используйте 2-кратную анизотропную фильтрацию.

<a id="entry-9b66260327c9df"></a>

### `ANISOTROPY_4X`

Значение `2` · Перечисление `AnisotropicFiltering`

Использовать 4× анизотропную фильтрацию. Это значение по умолчанию.

<a id="entry-15b2a0afdf4dde"></a>

### `ANISOTROPY_8X`

Значение `3` · Перечисление `AnisotropicFiltering`

Используйте 8-кратную анизотропную фильтрацию.

<a id="entry-d12597090d3a64"></a>

### `ANISOTROPY_16X`

Значение `4` · Перечисление `AnisotropicFiltering`

Используйте 16-кратную анизотропную фильтрацию.

<a id="entry-db1eab52fd293d"></a>

### `ANISOTROPY_MAX`

Значение `5` · Перечисление `AnisotropicFiltering`

Представляет размер перечисления `AnisotropicFiltering`.

<a id="entry-e90cc39044e29e"></a>

### `SCREEN_SPACE_AA_DISABLED`

Значение `0` · Перечисление `ScreenSpaceAA`

Не выполняйте сглаживание при полноэкранной постобработке.

<a id="entry-7b4ff02c3b9d7d"></a>

### `SCREEN_SPACE_AA_FXAA`

Значение `1` · Перечисление `ScreenSpaceAA`

Использует быстрое приблизительное сглаживание. FXAA — популярный метод сглаживания в экранном пространстве, который быстр, но делает изображение размытым, особенно при низком разрешении. Он может работать относительно хорошо при больших разрешениях, таких как 1440p и 4K.

<a id="entry-a16dc6cb27cf36"></a>

### `SCREEN_SPACE_AA_SMAA`

Значение `2` · Перечисление `ScreenSpaceAA`

Использовать субпиксельное морфологическое сглаживание (SMAA). SMAA может давать более чёткие результаты, чем FXAA, но требует несколько больших затрат производительности.

<a id="entry-6500d54ba64949"></a>

### `SCREEN_SPACE_AA_MAX`

Значение `3` · Перечисление `ScreenSpaceAA`

Представляет размер перечисления `ScreenSpaceAA`.

<a id="entry-459db983ba2e5e"></a>

### `RENDER_INFO_OBJECTS_IN_FRAME`

Значение `0` · Перечисление `RenderInfo`

Количество объектов в кадре.

<a id="entry-fa6522318e754e"></a>

### `RENDER_INFO_PRIMITIVES_IN_FRAME`

Значение `1` · Перечисление `RenderInfo`

Количество вершин в кадре.

<a id="entry-1f7ff573f2f98a"></a>

### `RENDER_INFO_DRAW_CALLS_IN_FRAME`

Значение `2` · Перечисление `RenderInfo`

Количество вызовов отрисовки в кадре.

<a id="entry-cbfc20281c9d12"></a>

### `RENDER_INFO_MAX`

Значение `3` · Перечисление `RenderInfo`

Представляет размер перечисления `RenderInfo`.

<a id="entry-6d97ba1604676e"></a>

### `RENDER_INFO_TYPE_VISIBLE`

Значение `0` · Перечисление `RenderInfoType`

Видимый проход рендеринга (без теней).

<a id="entry-5ae49834c263f2"></a>

### `RENDER_INFO_TYPE_SHADOW`

Значение `1` · Перечисление `RenderInfoType`

Проход рендеринга теней. Объекты будут рендериться несколько раз в зависимости от количества источников света с тенями и количества направленных теневых разделений.

<a id="entry-0218ec9d9e9c25"></a>

### `RENDER_INFO_TYPE_CANVAS`

Значение `2` · Перечисление `RenderInfoType`

Рендеринг элемента Canvas (холст). Сюда входит весь 2D-рендеринг.

<a id="entry-5bf63407ddc9bd"></a>

### `RENDER_INFO_TYPE_MAX`

Значение `3` · Перечисление `RenderInfoType`

Представляет размер перечисления `RenderInfoType`.

<a id="entry-8428083f1cf497"></a>

### `DEBUG_DRAW_DISABLED`

Значение `0` · Перечисление `DebugDraw`

Объекты отображаются нормально.

<a id="entry-b379aa3d1fd650"></a>

### `DEBUG_DRAW_UNSHADED`

Значение `1` · Перечисление `DebugDraw`

Объекты отображаются без световой информации.

<a id="entry-7171202f9a1d70"></a>

### `DEBUG_DRAW_LIGHTING`

Значение `2` · Перечисление `DebugDraw`

Объекты отображаются без текстур и только с информацией об освещении.
**Примечание:** При использовании этого режима отладки рисования, пользовательские шейдеры игнорируются, поскольку все материалы в сцене временно используют отладочный материал. Это означает, что результат функций пользовательских шейдеров (например, смещение вершин) больше не будет виден при использовании этого режима отладки рисования.

<a id="entry-f1b8aaf7ca248f"></a>

### `DEBUG_DRAW_OVERDRAW`

Значение `3` · Перечисление `DebugDraw`

Объекты отображаются полупрозрачными с аддитивным смешиванием, так что вы можете видеть, где они рисуются друг над другом. Более высокая перерисовка означает, что вы тратите производительность на рисование пикселей, которые скрыты за другими.
**Примечание:** При использовании этого режима отладки отрисовки, пользовательские шейдеры игнорируются, поскольку все материалы в сцене временно используют отладочный материал. Это означает, что результат функций пользовательских шейдеров (например, смещение вершин) больше не будет виден при использовании этого режима отладки отрисовки.

<a id="entry-ff3dfafa5dc586"></a>

### `DEBUG_DRAW_WIREFRAME`

Значение `4` · Перечисление `DebugDraw`

Объекты отображаются как каркасные модели.
**Примечание:** `RenderingServer.set_debug_generate_wireframes` необходимо вызывать перед загрузкой любых сеток, чтобы каркасы были видны при использовании рендерера Compatibility.
**Примечание:** В рендерере Compatibility обратные стороны всегда видны при использовании каркасного рендеринга. В рендерерах Forward+ и Mobile каркасы следуют свойствам отбраковки обратных сторон материала.

<a id="entry-f9edbdef276371"></a>

### `DEBUG_DRAW_NORMAL_BUFFER`

Значение `5` · Перечисление `DebugDraw`

Объекты отображаются без информации об освещении, а их текстуры заменяются обычным отображением.
**Примечание:** Поддерживается только при использовании метода рендеринга Forward+.

<a id="entry-29ec786184c010"></a>

### `DEBUG_DRAW_VOXEL_GI_ALBEDO`

Значение `6` · Перечисление `DebugDraw`

Объекты отображаются только со значением альбедо из [VoxelGI](type-VoxelGI.md). Требуется как минимум один видимый узел [VoxelGI](type-VoxelGI.md), который был запечен для получения видимого эффекта.
**Примечание:** Поддерживается только при использовании метода рендеринга Forward+.

<a id="entry-baf861c07f5679"></a>

### `DEBUG_DRAW_VOXEL_GI_LIGHTING`

Значение `7` · Перечисление `DebugDraw`

Объекты отображаются только со значением освещения из [VoxelGI](type-VoxelGI.md). Требуется как минимум один видимый узел [VoxelGI](type-VoxelGI.md), который был запечен для получения видимого эффекта.
**Примечание:** Поддерживается только при использовании метода рендеринга Forward+.

<a id="entry-fb3b704e9b0728"></a>

### `DEBUG_DRAW_VOXEL_GI_EMISSION`

Значение `8` · Перечисление `DebugDraw`

Объекты отображаются только с цветом излучения (emission) от [VoxelGI](type-VoxelGI.md). Требуется как минимум один видимый узел [VoxelGI](type-VoxelGI.md), который был запечен для получения видимого эффекта.
**Примечание:** Поддерживается только при использовании метода рендеринга Forward+.

<a id="entry-6c7c71112178b9"></a>

### `DEBUG_DRAW_SHADOW_ATLAS`

Значение `9` · Перечисление `DebugDraw`

Рисует атлас теней, в котором хранятся тени от [OmniLight3D](type-OmniLight3D.md)-ов и [SpotLight3D](type-SpotLight3D.md)-ов в верхнем левом квадранте [Viewport](type-Viewport.md).

<a id="entry-f076a07c2a0af0"></a>

### `DEBUG_DRAW_DIRECTIONAL_SHADOW_ATLAS`

Значение `10` · Перечисление `DebugDraw`

Рисует атлас теней, в котором хранятся тени от [DirectionalLight3D](type-DirectionalLight3D.md) в верхнем левом квадранте [Viewport](type-Viewport.md).

<a id="entry-97376347c23cfd"></a>

### `DEBUG_DRAW_SCENE_LUMINANCE`

Значение `11` · Перечисление `DebugDraw`

Рисует буфер яркости сцены (если доступен) в верхнем левом квадранте [Viewport](type-Viewport.md).
**Примечание:** Поддерживается только при использовании методов рендеринга Forward+ или Mobile.

<a id="entry-50f4c89ed812d7"></a>

### `DEBUG_DRAW_SSAO`

Значение `12` · Перечисление `DebugDraw`

Рисует текстуру экранного пространства Ambient Occlusion вместо сцены, чтобы вы могли четко видеть, как она влияет на объекты. Чтобы этот режим отображения работал, необходимо установить `Environment.ssao_enabled` в вашем [WorldEnvironment](type-WorldEnvironment.md).
**Примечание:** Поддерживается только при использовании метода рендеринга Forward+.

<a id="entry-36db1e6f13a775"></a>

### `DEBUG_DRAW_SSIL`

Значение `13` · Перечисление `DebugDraw`

Рисует текстуру непрямого освещения экранного пространства вместо сцены, чтобы вы могли четко видеть, как она влияет на объекты. Чтобы этот режим отображения работал, необходимо установить `Environment.ssil_enabled` в [WorldEnvironment](type-WorldEnvironment.md).
**Примечание:** Поддерживается только при использовании метода рендеринга Forward+.

<a id="entry-83af226e2e58da"></a>

### `DEBUG_DRAW_PSSM_SPLITS`

Значение `14` · Перечисление `DebugDraw`

Окрашивает каждое разделение PSSM для [DirectionalLight3D](type-DirectionalLight3D.md) в сцене в другой цвет, чтобы вы могли видеть, где находятся разделения. По порядку (от самого близкого к самому дальнему от камеры) они окрашены в красный, зеленый, синий и желтый цвет.
**Примечание:** При использовании этого режима отладки отрисовки, пользовательские шейдеры игнорируются, поскольку все материалы в сцене временно используют отладочный материал. Это означает, что результат функций пользовательских шейдеров (например, смещение вершин) больше не будет виден при использовании этого режима отладки отрисовки.
**Примечание:** Поддерживается только при использовании методов рендеринга Forward+ или Mobile.

<a id="entry-4f9cb2f284619f"></a>

### `DEBUG_DRAW_DECAL_ATLAS`

Значение `15` · Перечисление `DebugDraw`

Рисует атлас декалей, используемый [Decal](type-Decal.md)-ями и текстурами проектора света в верхнем левом квадранте [Viewport](type-Viewport.md).
**Примечание:** Поддерживается только при использовании методов рендеринга Forward+ или Mobile.

<a id="entry-1e0f6fbf72ef8d"></a>

### `DEBUG_DRAW_SDFGI`

Значение `16` · Перечисление `DebugDraw`

Рисует каскады, используемые для визуализации глобального освещения поля расстояний со знаком (SDFGI).
Ничего не делает, если `Environment.sdfgi_enabled` текущей среды имеет значение `false`.
**Примечание:** Поддерживается только при использовании метода визуализации Forward+.

<a id="entry-d8c25d824a2b01"></a>

### `DEBUG_DRAW_SDFGI_PROBES`

Значение `17` · Перечисление `DebugDraw`

Отображает зонды, используемые для глобального освещения с учетом знаковых расстояний (SDFGI).
В редакторе щелчок левой кнопкой мыши по зонду отобразит дополнительные яркие точки, показывающие информацию о его перекрытии. Белая точка означает, что свет в точке вообще не перекрыт, а красная точка означает, что свет полностью перекрыт. Возможны промежуточные значения.
Ничего не делает, если параметр `Environment.sdfgi_enabled` текущей среды имеет значение `false`.
**Примечание:** Поддерживается только при использовании метода рендеринга Forward+.

<a id="entry-2c4e987c774cb3"></a>

### `DEBUG_DRAW_GI_BUFFER`

Значение `18` · Перечисление `DebugDraw`

Рисует буфер, используемый для глобального освещения из [VoxelGI](type-VoxelGI.md) или SDFGI. Требует включения [VoxelGI](type-VoxelGI.md) (по крайней мере одного видимого запеченного узла VoxelGI) или SDFGI (`Environment.sdfgi_enabled`) для видимого эффекта.
**Примечание:** Поддерживается только при использовании метода рендеринга Forward+.

<a id="entry-85dab274adeab2"></a>

### `DEBUG_DRAW_DISABLE_LOD`

Значение `19` · Перечисление `DebugDraw`

Рисует все объекты с наивысшим полигоном независимо от их расстояния от камеры. Низкий уровень детализации (LOD) не применяется.

<a id="entry-42201c01210bc0"></a>

### `DEBUG_DRAW_CLUSTER_OMNI_LIGHTS`

Значение `20` · Перечисление `DebugDraw`

Рисует кластер, используемый узлами [OmniLight3D](type-OmniLight3D.md) для оптимизации рендеринга света.
**Примечание:** Поддерживается только при использовании метода рендеринга Forward+.

<a id="entry-c559e79b0a7028"></a>

### `DEBUG_DRAW_CLUSTER_SPOT_LIGHTS`

Значение `21` · Перечисление `DebugDraw`

Рисует кластер, используемый узлами [SpotLight3D](type-SpotLight3D.md) для оптимизации рендеринга света.
**Примечание:** Поддерживается только при использовании метода рендеринга Forward+.

<a id="entry-dbf41ad75a1838"></a>

### `DEBUG_DRAW_CLUSTER_DECALS`

Значение `22` · Перечисление `DebugDraw`

Рисует кластер, используемый узлами [Decal](type-Decal.md) для оптимизации рендеринга декалей.
**Примечание:** Поддерживается только при использовании метода рендеринга Forward+.

<a id="entry-e6fc3c80e891ad"></a>

### `DEBUG_DRAW_CLUSTER_REFLECTION_PROBES`

Значение `23` · Перечисление `DebugDraw`

Рисует кластер, используемый узлами [ReflectionProbe](type-ReflectionProbe.md) для оптимизации зондов отражения.
**Примечание:** Поддерживается только при использовании метода рендеринга Forward+.

<a id="entry-273e45b167040a"></a>

### `DEBUG_DRAW_OCCLUDERS`

Значение `24` · Перечисление `DebugDraw`

Рисует буфер, используемый для отбраковки окклюзии (occlusion culling).
**Примечание:** Поддерживается только при использовании методов рендеринга Forward+ или Mobile.

<a id="entry-9dfa58ce3eb809"></a>

### `DEBUG_DRAW_MOTION_VECTORS`

Значение `25` · Перечисление `DebugDraw`

Рисует векторные линии на области просмотра, чтобы обозначить движение пикселей между кадрами.
**Примечание:** Поддерживается только при использовании метода рендеринга Forward+.

<a id="entry-685d311ce56629"></a>

### `DEBUG_DRAW_INTERNAL_BUFFER`

Значение `26` · Перечисление `DebugDraw`

Рисует внутренний буфер разрешения сцены в линейном цветовом пространстве перед применением тональной компрессии или постобработки.
**Примечание:** Поддерживается только при использовании методов рендеринга Forward+ или Mobile.

<a id="entry-876b23a66fa6a9"></a>

### `DEBUG_DRAW_CLUSTER_AREA_LIGHTS`

Значение `27` · Перечисление `DebugDraw`

Рисует кластер, используемый узлами [AreaLight3D](type-AreaLight3D.md) для оптимизации рендеринга света.
**Примечание:** Поддерживается только при использовании метода рендеринга Forward+.

<a id="entry-d53006b1438347"></a>

### `DEBUG_DRAW_AREA_LIGHT_ATLAS`

Значение `28` · Перечисление `DebugDraw`

Рисует атлас, используемый узлами [AreaLight3D](type-AreaLight3D.md), в верхнем левом квадранте [Viewport](type-Viewport.md).
**Примечание:** Поддерживается только при использовании методов рендеринга Forward+ или Mobile.

<a id="entry-143f7c5c963fb7"></a>

### `DEFAULT_CANVAS_ITEM_TEXTURE_FILTER_NEAREST`

Значение `0` · Перечисление `DefaultCanvasItemTextureFilter`

Фильтр текстуры считывает только ближайший пиксель. Это делает текстуру пикселизированной вблизи и зернистой на расстоянии (из-за того, что mip-карты не сэмплируются).

<a id="entry-b8e1ad1fa8f151"></a>

### `DEFAULT_CANVAS_ITEM_TEXTURE_FILTER_LINEAR`

Значение `1` · Перечисление `DefaultCanvasItemTextureFilter`

Фильтр текстуры смешивает ближайшие 4 пикселя. Это делает текстуру гладкой вблизи и зернистой на расстоянии (из-за того, что mip-карты не сэмплируются).

<a id="entry-8b87fee6f8beb5"></a>

### `DEFAULT_CANVAS_ITEM_TEXTURE_FILTER_LINEAR_WITH_MIPMAPS`

Значение `2` · Перечисление `DefaultCanvasItemTextureFilter`

Фильтр текстуры смешивает ближайшие 4 пикселя и ближайшие 2 mip-карты (или использует ближайшую mip-карту, если `ProjectSettings.rendering/textures/default_filters/use_nearest_mipmap_filter` имеет значение `true`). Это делает текстуру гладкой вблизи и гладкой на расстоянии. 
Используйте это для текстур непиксельной графики, которые можно просматривать в низком масштабе (например, из-за масштабирования [Camera2D](type-Camera2D.md) или масштабирования спрайтов), поскольку mip-карты важны для сглаживания пикселей, которые меньше пикселей на экране.

<a id="entry-ca35fdcfeb845f"></a>

### `DEFAULT_CANVAS_ITEM_TEXTURE_FILTER_NEAREST_WITH_MIPMAPS`

Значение `3` · Перечисление `DefaultCanvasItemTextureFilter`

Фильтр текстуры считывает данные с ближайшего пикселя и смешивает данные между двумя ближайшими mip-картами (или использует ближайшую mip-карту, если `ProjectSettings.rendering/textures/default_filters/use_nearest_mipmap_filter` имеет значение `true`). Это делает текстуру пикселизированной вблизи и гладкой на расстоянии. 
Используйте это для текстур, не являющихся пиксельным искусством, которые можно просматривать в низком масштабе (например, из-за масштабирования [Camera2D](type-Camera2D.md) или масштабирования спрайтов), поскольку mip-карты важны для сглаживания пикселей, которые меньше пикселей на экране.

<a id="entry-7420e68ef336e1"></a>

### `DEFAULT_CANVAS_ITEM_TEXTURE_FILTER_PARENT_NODE`

Значение `4` · Перечисление `DefaultCanvasItemTextureFilter`

[Viewport](type-Viewport.md) унаследует фильтр от своего родительского [CanvasItem](type-CanvasItem.md) или [Viewport](type-Viewport.md).

<a id="entry-db78e96fba0db9"></a>

### `DEFAULT_CANVAS_ITEM_TEXTURE_FILTER_MAX`

Значение `5` · Перечисление `DefaultCanvasItemTextureFilter`

Представляет размер перечисления `DefaultCanvasItemTextureFilter`.

<a id="entry-bb4b3cb12ea737"></a>

### `DEFAULT_CANVAS_ITEM_TEXTURE_REPEAT_DISABLED`

Значение `0` · Перечисление `DefaultCanvasItemTextureRepeat`

Отключает повторение текстур. Вместо этого при считывании UV за пределами диапазона 0-1 значение будет прижато к краю текстуры, что приведет к растянутому виду границ текстуры.

<a id="entry-668d8423da3b2b"></a>

### `DEFAULT_CANVAS_ITEM_TEXTURE_REPEAT_ENABLED`

Значение `1` · Перечисление `DefaultCanvasItemTextureRepeat`

Позволяет текстуре повторяться, когда координаты UV выходят за пределы диапазона 0-1. При использовании одного из режимов линейной фильтрации это может привести к появлению артефактов на краях текстуры, когда сэмплер фильтрует края текстуры.

<a id="entry-16610ecc76ce65"></a>

### `DEFAULT_CANVAS_ITEM_TEXTURE_REPEAT_MIRROR`

Значение `2` · Перечисление `DefaultCanvasItemTextureRepeat`

При повторении переворачивайте текстуру так, чтобы края совпадали, а не резко менялись.

<a id="entry-d9c3fa19baafa3"></a>

### `DEFAULT_CANVAS_ITEM_TEXTURE_REPEAT_PARENT_NODE`

Значение `3` · Перечисление `DefaultCanvasItemTextureRepeat`

[Viewport](type-Viewport.md) унаследует режим повтора от своего родительского объекта [CanvasItem](type-CanvasItem.md) или [Viewport](type-Viewport.md).

<a id="entry-631b048eb32cdd"></a>

### `DEFAULT_CANVAS_ITEM_TEXTURE_REPEAT_MAX`

Значение `4` · Перечисление `DefaultCanvasItemTextureRepeat`

Представляет размер перечисления `DefaultCanvasItemTextureRepeat`.

<a id="entry-cdf3f3b2b6d1b6"></a>

### `SDF_OVERSIZE_100_PERCENT`

Значение `0` · Перечисление `SDFOversize`

Поле расстояния со знаком охватывает только собственный прямоугольник области просмотра.

<a id="entry-8e574ddd2b2bbb"></a>

### `SDF_OVERSIZE_120_PERCENT`

Значение `1` · Перечисление `SDFOversize`

Поле расстояния со знаком расширяется, охватывая 20% размера области просмотра вокруг границ.

<a id="entry-4d67384f884fb0"></a>

### `SDF_OVERSIZE_150_PERCENT`

Значение `2` · Перечисление `SDFOversize`

Поле расстояния со знаком расширяется, охватывая 50% размера области просмотра вокруг границ.

<a id="entry-22761687fe4e66"></a>

### `SDF_OVERSIZE_200_PERCENT`

Значение `3` · Перечисление `SDFOversize`

Поле расстояния со знаком расширяется, охватывая 100% (в два раза) размера области просмотра вокруг границ.

<a id="entry-8fdd39fe25a2f6"></a>

### `SDF_OVERSIZE_MAX`

Значение `4` · Перечисление `SDFOversize`

Представляет размер перечисления `SDFOversize`.

<a id="entry-ae727677928c79"></a>

### `SDF_SCALE_100_PERCENT`

Значение `0` · Перечисление `SDFScale`

Поле знакового расстояния отображается в полном разрешении.

<a id="entry-c1d6a97baafdcb"></a>

### `SDF_SCALE_50_PERCENT`

Значение `1` · Перечисление `SDFScale`

Поле знакового расстояния отображается с разрешением, равным половине разрешения этой области просмотра.

<a id="entry-5b1b109fe25277"></a>

### `SDF_SCALE_25_PERCENT`

Значение `2` · Перечисление `SDFScale`

Поле знакового расстояния отображается с разрешением, равным четверти разрешения этой области просмотра.

<a id="entry-e26c7d23087e00"></a>

### `SDF_SCALE_MAX`

Значение `3` · Перечисление `SDFScale`

Представляет размер перечисления `SDFScale`.

<a id="entry-82655e0b69186c"></a>

### `VRS_DISABLED`

Значение `0` · Перечисление `VRSMode`

Функция затенения с переменной скоростью (VRS) отключена.

<a id="entry-7b5335d87be771"></a>

### `VRS_TEXTURE`

Значение `1` · Перечисление `VRSMode`

Variable Rate Shading использует текстуру. Обратите внимание, для стереоскопического используйте атлас текстур с текстурой для каждого вида.

<a id="entry-203d3071496663"></a>

### `VRS_XR`

Значение `2` · Перечисление `VRSMode`

Текстура Variable Rate Shading предоставляется первичным [XRInterface](type-XRInterface.md).

<a id="entry-564fd81b599ec4"></a>

### `VRS_MAX`

Значение `3` · Перечисление `VRSMode`

Представляет размер перечисления `VRSMode`.

<a id="entry-9ccdb30d45bcf3"></a>

### `VRS_UPDATE_DISABLED`

Значение `0` · Перечисление `VRSUpdateMode`

Входная текстура для затенения с переменной скоростью не будет обработана.

<a id="entry-4492cb8940a20c"></a>

### `VRS_UPDATE_ONCE`

Значение `1` · Перечисление `VRSUpdateMode`

Входная текстура для затенения с переменной скоростью будет обработана один раз.

<a id="entry-4646cc928aaeaf"></a>

### `VRS_UPDATE_ALWAYS`

Значение `2` · Перечисление `VRSUpdateMode`

Входная текстура для затенения с переменной скоростью будет обрабатываться в каждом кадре.

<a id="entry-b6d508388fc2e6"></a>

### `VRS_UPDATE_MAX`

Значение `3` · Перечисление `VRSUpdateMode`

Представляет размер перечисления `VRSUpdateMode`.

## Дополнительные методы в дампе Windows

<a id="entry-11601c4d6cdfe0"></a>

### `set_world_2d(world_2d: World2D) → void`

[viewport.cpp, строка 1324](../source/scene/7d37141bff1285.html#f54)

Записывает значение свойства `world_2d`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a6c5a5ca9d1769"></a>

### `get_world_2d() → World2D`

[viewport.cpp, строка 1382](../source/scene/7d37141bff1285.html#f57)

Возвращает значение свойства `world_2d`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9f6e84c8e78954"></a>

### `set_canvas_transform(xform: Transform2D) → void`

[viewport.cpp, строка 1264](../source/scene/7d37141bff1285.html#f43)

Записывает значение свойства `canvas_transform`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cff8de0d79856d"></a>

### `get_canvas_transform() → Transform2D`

[viewport.cpp, строка 1271](../source/scene/7d37141bff1285.html#f44)

Возвращает значение свойства `canvas_transform`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-662bf25d140f00"></a>

### `set_global_canvas_transform(xform: Transform2D) → void`

[viewport.cpp, строка 1282](../source/scene/7d37141bff1285.html#f46)

Записывает значение свойства `global_canvas_transform`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e40cbc267b2321"></a>

### `get_global_canvas_transform() → Transform2D`

[viewport.cpp, строка 1289](../source/scene/7d37141bff1285.html#f47)

Возвращает значение свойства `global_canvas_transform`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-651400ee33db3d"></a>

### `set_transparent_background(enable: bool) → void`

[viewport.cpp, строка 1302](../source/scene/7d37141bff1285.html#f50)

Записывает значение свойства `transparent_bg`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f7b7e16fc9ba52"></a>

### `has_transparent_background() → bool`

[viewport.cpp, строка 1308](../source/scene/7d37141bff1285.html#f51)

Возвращает значение свойства `transparent_bg`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7ebbd021732c16"></a>

### `set_use_hdr_2d(enable: bool) → void`

[viewport.cpp, строка 1313](../source/scene/7d37141bff1285.html#f52)

Записывает значение свойства `use_hdr_2d`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f30f408d8f34d7"></a>

### `is_using_hdr_2d() → bool`

[viewport.cpp, строка 1319](../source/scene/7d37141bff1285.html#f53)

Возвращает значение свойства `use_hdr_2d`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2753da4bac6e6b"></a>

### `set_msaa_2d(msaa: enum::Viewport.MSAA) → void`

[viewport.cpp, строка 3805](../source/scene/7d37141bff1285.html#f146)

Записывает значение свойства `msaa_2d`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3f5072a43f15b8"></a>

### `get_msaa_2d() → enum::Viewport.MSAA`

[viewport.cpp, строка 3815](../source/scene/7d37141bff1285.html#f147)

Возвращает значение свойства `msaa_2d`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e00a23af06a38b"></a>

### `set_msaa_3d(msaa: enum::Viewport.MSAA) → void`

[viewport.cpp, строка 3820](../source/scene/7d37141bff1285.html#f148)

Записывает значение свойства `msaa_3d`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-75786db5b56e98"></a>

### `get_msaa_3d() → enum::Viewport.MSAA`

[viewport.cpp, строка 3830](../source/scene/7d37141bff1285.html#f149)

Возвращает значение свойства `msaa_3d`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-68a1faf730c36f"></a>

### `set_screen_space_aa(screen_space_aa: enum::Viewport.ScreenSpaceAA) → void`

[viewport.cpp, строка 3835](../source/scene/7d37141bff1285.html#f150)

Записывает значение свойства `screen_space_aa`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e325c5c2ce410f"></a>

### `get_screen_space_aa() → enum::Viewport.ScreenSpaceAA`

[viewport.cpp, строка 3845](../source/scene/7d37141bff1285.html#f151)

Возвращает значение свойства `screen_space_aa`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-00217c63d765ab"></a>

### `set_use_taa(enable: bool) → void`

[viewport.cpp, строка 3850](../source/scene/7d37141bff1285.html#f152)

Записывает значение свойства `use_taa`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dc790a3a78ecbb"></a>

### `is_using_taa() → bool`

[viewport.cpp, строка 3859](../source/scene/7d37141bff1285.html#f153)

Возвращает значение свойства `use_taa`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6037a83c809cb6"></a>

### `set_use_debanding(enable: bool) → void`

[viewport.cpp, строка 3864](../source/scene/7d37141bff1285.html#f154)

Записывает значение свойства `use_debanding`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-495aec22f8048c"></a>

### `is_using_debanding() → bool`

[viewport.cpp, строка 3873](../source/scene/7d37141bff1285.html#f155)

Возвращает значение свойства `use_debanding`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8aff5f10ba0768"></a>

### `set_use_occlusion_culling(enable: bool) → void`

[viewport.cpp, строка 3889](../source/scene/7d37141bff1285.html#f158)

Записывает значение свойства `use_occlusion_culling`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-358a128e9f3af5"></a>

### `is_using_occlusion_culling() → bool`

[viewport.cpp, строка 3901](../source/scene/7d37141bff1285.html#f159)

Возвращает значение свойства `use_occlusion_culling`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c689a43cc73122"></a>

### `set_debug_draw(debug_draw: enum::Viewport.DebugDraw) → void`

[viewport.cpp, строка 3906](../source/scene/7d37141bff1285.html#f160)

Записывает значение свойства `debug_draw`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-79f07a10279483"></a>

### `get_debug_draw() → enum::Viewport.DebugDraw`

[viewport.cpp, строка 3912](../source/scene/7d37141bff1285.html#f161)

Возвращает значение свойства `debug_draw`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8a74fc857473e4"></a>

### `set_use_oversampling(enable: bool) → void`

[viewport.cpp, строка 1105](../source/scene/7d37141bff1285.html#f31)

Записывает значение свойства `oversampling`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ce043fa79cf4c4"></a>

### `is_using_oversampling() → bool`

[viewport.cpp, строка 1114](../source/scene/7d37141bff1285.html#f32)

Возвращает значение свойства `oversampling`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-eca3d8442d1d91"></a>

### `set_oversampling_override(oversampling: float) → void`

[viewport.cpp, строка 1119](../source/scene/7d37141bff1285.html#f33)

Записывает значение свойства `oversampling_override`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ab49d9395111f8"></a>

### `get_oversampling_override() → float`

[viewport.cpp, строка 1128](../source/scene/7d37141bff1285.html#f34)

Возвращает значение свойства `oversampling_override`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a3284bbaae227f"></a>

### `set_physics_object_picking(enable: bool) → void`

[viewport.cpp, строка 3668](../source/scene/7d37141bff1285.html#f126)

Записывает значение свойства `physics_object_picking`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9622aaa75c8107"></a>

### `get_physics_object_picking() → bool`

[viewport.cpp, строка 3681](../source/scene/7d37141bff1285.html#f127)

Возвращает значение свойства `physics_object_picking`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d7da3984f388a8"></a>

### `set_physics_object_picking_sort(enable: bool) → void`

[viewport.cpp, строка 3686](../source/scene/7d37141bff1285.html#f128)

Записывает значение свойства `physics_object_picking_sort`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-01f4fe0ca8abae"></a>

### `get_physics_object_picking_sort() → bool`

[viewport.cpp, строка 3691](../source/scene/7d37141bff1285.html#f129)

Возвращает значение свойства `physics_object_picking_sort`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a95e3c7dac32a9"></a>

### `set_physics_object_picking_first_only(enable: bool) → void`

[viewport.cpp, строка 3696](../source/scene/7d37141bff1285.html#f130)

Записывает значение свойства `physics_object_picking_first_only`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-454f31f302d2eb"></a>

### `get_physics_object_picking_first_only() → bool`

[viewport.cpp, строка 3700](../source/scene/7d37141bff1285.html#f131)

Возвращает значение свойства `physics_object_picking_first_only`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c47ac7e52c2e17"></a>

### `set_disable_input(disable: bool) → void`

[viewport.cpp, строка 3716](../source/scene/7d37141bff1285.html#f134)

Записывает значение свойства `gui_disable_input`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9f4a501ac38cc8"></a>

### `is_input_disabled() → bool`

[viewport.cpp, строка 3729](../source/scene/7d37141bff1285.html#f135)

Возвращает значение свойства `gui_disable_input`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-139d4b58e1ebb4"></a>

### `set_positional_shadow_atlas_size(size: int) → void`

[viewport.cpp, строка 1421](../source/scene/7d37141bff1285.html#f62)

Записывает значение свойства `positional_shadow_atlas_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-be00c37fb91c0f"></a>

### `get_positional_shadow_atlas_size() → int`

[viewport.cpp, строка 1427](../source/scene/7d37141bff1285.html#f63)

Возвращает значение свойства `positional_shadow_atlas_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-eb35ed432060b4"></a>

### `set_positional_shadow_atlas_16_bits(enable: bool) → void`

[viewport.cpp, строка 1432](../source/scene/7d37141bff1285.html#f64)

Записывает значение свойства `positional_shadow_atlas_16_bits`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-024ad591fddd27"></a>

### `get_positional_shadow_atlas_16_bits() → bool`

[viewport.cpp, строка 1442](../source/scene/7d37141bff1285.html#f65)

Возвращает значение свойства `positional_shadow_atlas_16_bits`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-476b8ef84a30d4"></a>

### `set_snap_controls_to_pixels(enabled: bool) → void`

[viewport.cpp, строка 3922](../source/scene/7d37141bff1285.html#f163)

Записывает значение свойства `gui_snap_controls_to_pixels`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-38c50c19b810e8"></a>

### `is_snap_controls_to_pixels_enabled() → bool`

[viewport.cpp, строка 3927](../source/scene/7d37141bff1285.html#f164)

Возвращает значение свойства `gui_snap_controls_to_pixels`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c28e2162417b1b"></a>

### `set_snap_2d_transforms_to_pixel(enabled: bool) → void`

[viewport.cpp, строка 3932](../source/scene/7d37141bff1285.html#f165)

Записывает значение свойства `snap_2d_transforms_to_pixel`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-55fd69e449a670"></a>

### `is_snap_2d_transforms_to_pixel_enabled() → bool`

[viewport.cpp, строка 3938](../source/scene/7d37141bff1285.html#f166)

Возвращает значение свойства `snap_2d_transforms_to_pixel`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-dc53e557a39927"></a>

### `set_snap_2d_vertices_to_pixel(enabled: bool) → void`

[viewport.cpp, строка 3943](../source/scene/7d37141bff1285.html#f167)

Записывает значение свойства `snap_2d_vertices_to_pixel`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-aca4ed5e8c1e3b"></a>

### `is_snap_2d_vertices_to_pixel_enabled() → bool`

[viewport.cpp, строка 3949](../source/scene/7d37141bff1285.html#f168)

Возвращает значение свойства `snap_2d_vertices_to_pixel`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-399234a6960d35"></a>

### `set_handle_input_locally(enable: bool) → void`

[viewport.cpp, строка 4015](../source/scene/7d37141bff1285.html#f174)

Записывает значение свойства `handle_input_locally`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d16bce1021c658"></a>

### `is_handling_input_locally() → bool`

[viewport.cpp, строка 4020](../source/scene/7d37141bff1285.html#f175)

Возвращает значение свойства `handle_input_locally`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a9c790745e6d31"></a>

### `set_default_canvas_item_texture_filter(mode: enum::Viewport.DefaultCanvasItemTextureFilter) → void`

[viewport.cpp, строка 4099](../source/scene/7d37141bff1285.html#f180)

Записывает значение свойства `canvas_item_default_texture_filter`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a57a7cf37b7c53"></a>

### `get_default_canvas_item_texture_filter() → enum::Viewport.DefaultCanvasItemTextureFilter`

[viewport.cpp, строка 4110](../source/scene/7d37141bff1285.html#f181)

Возвращает значение свойства `canvas_item_default_texture_filter`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1a0bf060e5f6bd"></a>

### `set_embedding_subwindows(enable: bool) → void`

[viewport.cpp, строка 4281](../source/scene/7d37141bff1285.html#f196)

Записывает значение свойства `gui_embed_subwindows`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b0984aa10cf0e4"></a>

### `is_embedding_subwindows() → bool`

[viewport.cpp, строка 4335](../source/scene/7d37141bff1285.html#f197)

Возвращает значение свойства `gui_embed_subwindows`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-20e0292d61e8dd"></a>

### `set_drag_threshold(threshold: int) → void`

[viewport.cpp, строка 4349](../source/scene/7d37141bff1285.html#f199)

Записывает значение свойства `gui_drag_threshold`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-81b273f4109437"></a>

### `get_drag_threshold() → int`

[viewport.cpp, строка 4354](../source/scene/7d37141bff1285.html#f200)

Возвращает значение свойства `gui_drag_threshold`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a1f2e37e15d75d"></a>

### `set_canvas_cull_mask(mask: int) → void`

[viewport.cpp, строка 4420](../source/scene/7d37141bff1285.html#f210)

Записывает значение свойства `canvas_cull_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2172f18dceb0ae"></a>

### `get_canvas_cull_mask() → int`

[viewport.cpp, строка 4426](../source/scene/7d37141bff1285.html#f211)

Возвращает значение свойства `canvas_cull_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-344415d73b7863"></a>

### `set_default_canvas_item_texture_repeat(mode: enum::Viewport.DefaultCanvasItemTextureRepeat) → void`

[viewport.cpp, строка 4182](../source/scene/7d37141bff1285.html#f185)

Записывает значение свойства `canvas_item_default_texture_repeat`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d6a868ed68e106"></a>

### `get_default_canvas_item_texture_repeat() → enum::Viewport.DefaultCanvasItemTextureRepeat`

[viewport.cpp, строка 4194](../source/scene/7d37141bff1285.html#f186)

Возвращает значение свойства `canvas_item_default_texture_repeat`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-abffa009195d66"></a>

### `set_sdf_oversize(oversize: enum::Viewport.SDFOversize) → void`

[viewport.cpp, строка 4378](../source/scene/7d37141bff1285.html#f203)

Записывает значение свойства `sdf_oversize`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-28bfaba5a81a36"></a>

### `get_sdf_oversize() → enum::Viewport.SDFOversize`

[viewport.cpp, строка 4385](../source/scene/7d37141bff1285.html#f204)

Возвращает значение свойства `sdf_oversize`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-604f74cc5c5475"></a>

### `set_sdf_scale(scale: enum::Viewport.SDFScale) → void`

[viewport.cpp, строка 4390](../source/scene/7d37141bff1285.html#f205)

Записывает значение свойства `sdf_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2a5fc3fd1abd36"></a>

### `get_sdf_scale() → enum::Viewport.SDFScale`

[viewport.cpp, строка 4397](../source/scene/7d37141bff1285.html#f206)

Возвращает значение свойства `sdf_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-66ae3eccb099db"></a>

### `set_mesh_lod_threshold(pixels: float) → void`

[viewport.cpp, строка 3878](../source/scene/7d37141bff1285.html#f156)

Записывает значение свойства `mesh_lod_threshold`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8d47fe998b6acc"></a>

### `get_mesh_lod_threshold() → float`

[viewport.cpp, строка 3884](../source/scene/7d37141bff1285.html#f157)

Возвращает значение свойства `mesh_lod_threshold`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0a66e1cc474ecc"></a>

### `set_as_audio_listener_2d(enable: bool) → void`

[viewport.cpp, строка 4566](../source/scene/7d37141bff1285.html#f221)

Записывает значение свойства `audio_listener_enable_2d`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-571933f5d47349"></a>

### `is_audio_listener_2d() → bool`

[viewport.cpp, строка 4576](../source/scene/7d37141bff1285.html#f222)

Возвращает значение свойства `audio_listener_enable_2d`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-014e288fe4dd5a"></a>

### `set_world_3d(world_3d: World3D) → void`

[viewport.cpp, строка 4868](../source/scene/7d37141bff1285.html#f253)

Записывает значение свойства `world_3d`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-96c75fdb311186"></a>

### `get_world_3d() → World3D`

[viewport.cpp, строка 4850](../source/scene/7d37141bff1285.html#f251)

Возвращает значение свойства `world_3d`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f56c7ba9a81c59"></a>

### `set_use_own_world_3d(enable: bool) → void`

[viewport.cpp, строка 4925](../source/scene/7d37141bff1285.html#f255)

Записывает значение свойства `own_world_3d`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-969befe8fbea16"></a>

### `is_using_own_world_3d() → bool`

[viewport.cpp, строка 4960](../source/scene/7d37141bff1285.html#f256)

Возвращает значение свойства `own_world_3d`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-564730ce34dd54"></a>

### `set_as_audio_listener_3d(enable: bool) → void`

[viewport.cpp, строка 4644](../source/scene/7d37141bff1285.html#f230)

Записывает значение свойства `audio_listener_enable_3d`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f577b5e13841b6"></a>

### `is_audio_listener_3d() → bool`

[viewport.cpp, строка 4654](../source/scene/7d37141bff1285.html#f231)

Возвращает значение свойства `audio_listener_enable_3d`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f7812a33382bbc"></a>

### `set_disable_3d(disable: bool) → void`

[viewport.cpp, строка 4839](../source/scene/7d37141bff1285.html#f249)

Записывает значение свойства `disable_3d`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ce0ea68fec1835"></a>

### `is_3d_disabled() → bool`

[viewport.cpp, строка 4845](../source/scene/7d37141bff1285.html#f250)

Возвращает значение свойства `disable_3d`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-28a25abcba7b2d"></a>

### `set_use_xr(use: bool) → void`

[viewport.cpp, строка 5012](../source/scene/7d37141bff1285.html#f259)

Записывает значение свойства `use_xr`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cd440e8b2d02d5"></a>

### `is_using_xr() → bool`

[viewport.cpp, строка 5044](../source/scene/7d37141bff1285.html#f260)

Возвращает значение свойства `use_xr`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-94bc098482db6a"></a>

### `set_scaling_3d_mode(scaling_3d_mode: enum::Viewport.Scaling3DMode) → void`

[viewport.cpp, строка 5050](../source/scene/7d37141bff1285.html#f261)

Записывает значение свойства `scaling_3d_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b43ab91962f931"></a>

### `get_scaling_3d_mode() → enum::Viewport.Scaling3DMode`

[viewport.cpp, строка 5060](../source/scene/7d37141bff1285.html#f262)

Возвращает значение свойства `scaling_3d_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8bd8573598a9c4"></a>

### `set_scaling_3d_scale(scale: float) → void`

[viewport.cpp, строка 5065](../source/scene/7d37141bff1285.html#f263)

Записывает значение свойства `scaling_3d_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-acf336d74f347a"></a>

### `get_scaling_3d_scale() → float`

[viewport.cpp, строка 5075](../source/scene/7d37141bff1285.html#f264)

Возвращает значение свойства `scaling_3d_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a8d2d466c1cc64"></a>

### `set_fsr_sharpness(fsr_sharpness: float) → void`

[viewport.cpp, строка 5080](../source/scene/7d37141bff1285.html#f265)

Записывает значение свойства `fsr_sharpness`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-94bf138a7b5bb7"></a>

### `get_fsr_sharpness() → float`

[viewport.cpp, строка 5094](../source/scene/7d37141bff1285.html#f266)

Возвращает значение свойства `fsr_sharpness`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-94fcef1a114ab9"></a>

### `set_texture_mipmap_bias(texture_mipmap_bias: float) → void`

[viewport.cpp, строка 5099](../source/scene/7d37141bff1285.html#f267)

Записывает значение свойства `texture_mipmap_bias`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8367d1e9076d66"></a>

### `get_texture_mipmap_bias() → float`

[viewport.cpp, строка 5109](../source/scene/7d37141bff1285.html#f268)

Возвращает значение свойства `texture_mipmap_bias`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e729e7b2678e98"></a>

### `set_anisotropic_filtering_level(anisotropic_filtering_level: enum::Viewport.AnisotropicFiltering) → void`

[viewport.cpp, строка 5114](../source/scene/7d37141bff1285.html#f269)

Записывает значение свойства `anisotropic_filtering_level`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f044e28748b19e"></a>

### `get_anisotropic_filtering_level() → enum::Viewport.AnisotropicFiltering`

[viewport.cpp, строка 5124](../source/scene/7d37141bff1285.html#f270)

Возвращает значение свойства `anisotropic_filtering_level`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-17ccdd085df3de"></a>

### `set_vrs_mode(mode: enum::Viewport.VRSMode) → void`

[viewport.cpp, строка 4205](../source/scene/7d37141bff1285.html#f188)

Записывает значение свойства `vrs_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b6df16c4ef505b"></a>

### `get_vrs_mode() → enum::Viewport.VRSMode`

[viewport.cpp, строка 4225](../source/scene/7d37141bff1285.html#f189)

Возвращает значение свойства `vrs_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a59544d52e6ced"></a>

### `set_vrs_update_mode(mode: enum::Viewport.VRSUpdateMode) → void`

[viewport.cpp, строка 4230](../source/scene/7d37141bff1285.html#f190)

Записывает значение свойства `vrs_update_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4775804f956def"></a>

### `get_vrs_update_mode() → enum::Viewport.VRSUpdateMode`

[viewport.cpp, строка 4247](../source/scene/7d37141bff1285.html#f191)

Возвращает значение свойства `vrs_update_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4b90dda2b154df"></a>

### `set_vrs_texture(texture: Texture2D) → void`

[viewport.cpp, строка 4252](../source/scene/7d37141bff1285.html#f192)

Записывает значение свойства `vrs_texture`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d531d2665c7b18"></a>

### `get_vrs_texture() → Texture2D`

[viewport.cpp, строка 4261](../source/scene/7d37141bff1285.html#f193)

Возвращает значение свойства `vrs_texture`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/main/viewport.compat.inc](../source/scene/7f73f1aa50890c.html)
- [scene/main/viewport.cpp](../source/scene/7d37141bff1285.html)
- [scene/main/viewport.h](../source/scene/bb1ece4037c243.html)
