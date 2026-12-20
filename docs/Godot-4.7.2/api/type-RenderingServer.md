# RenderingServer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RenderingServer.xml)

Сервер для всего видимого.

Сервер рендеринга — это API backend для всего видимого. Вся система сцены монтируется на нем для отображения. Сервер рендеринга полностью непрозрачен: внутренности полностью зависят от реализации и не могут быть доступны.
Сервер рендеринга может быть использован для полного обхода системы сцены/[Node](type-Node.md). Это может улучшить производительность в случаях, когда система сцены является узким местом, но не улучшит производительность в противном случае (например, если GPU уже полностью загружен).
Ресурсы создаются с помощью функций `*_create`. Эти функции возвращают [RID](type-RID.md)-ы, которые не являются ссылками на сами объекты, а являются непрозрачными *указателями* на эти объекты..
Все объекты рисуются в области просмотра. Вы можете использовать [Viewport](type-Viewport.md), прикрепленный к [SceneTree](type-SceneTree.md), или создать его самостоятельно с помощью `viewport_create`. При использовании пользовательского сценария или холста сценарий или холст необходимо прикрепить к области просмотра с помощью `viewport_set_scenario` или `viewport_attach_canvas`.
**Сценарии:** В 3D все визуальные объекты должны быть связаны со сценарием. Сценарий — это визуальное представление мира. При доступе к серверу рендеринга из запущенной игры доступ к сценарию можно получить из дерева сцены из любого узла [Node3D](type-Node3D.md) с помощью `Node3D.get_world_3d`. В противном случае сценарий можно создать с помощью `scenario_create`.
Аналогично, в 2D для прорисовки всех элементов холста необходим холст.
**3D:** В 3D все видимые объекты состоят из ресурса и экземпляра. Ресурс может быть сеткой, системой частиц, источником света или любым другим 3D-объектом. Чтобы быть видимыми, ресурсы должны быть прикреплены к экземпляру с помощью `instance_set_base`. Экземпляр также должен быть прикреплен к сценарию с помощью `instance_set_scenario`, чтобы быть видимым. Методы RenderingServer, не имеющие префикса, обычно специфичны для 3D (но не всегда).
**2D:** В 2D все видимые объекты являются некоторой формой элемента холста. Чтобы быть видимым, элемент холста должен быть дочерним элементом холста, прикрепленного к окну просмотра, или он должен быть дочерним элементом другого элемента холста, который в конечном итоге прикреплен к холсту. Методы RenderingServer, специфичные для 2D, обычно начинаются с `canvas_*`.
**Режим Headless:** Запуск движка с `--headless` [аргументом командной строки](../manual/tutorials/editor/command_line_tutorial.html) отключает все функции рендеринга и управления окнами. Большинство функций из [RenderingServer](type-RenderingServer.md) в этом случае будут возвращать фиктивные значения.

core · Создание экземпляра через ClassDB отключено

## Руководства

- [Optimization using Servers](../manual/tutorials/performance/using_servers.html)

## Методы

<a id="entry-77d3954928fbc1"></a>

### `area_light_create() → RID`

Создает новый источник света (AreaLight) и добавляет его в RenderingServer. Доступ к нему осуществляется с помощью возвращаемого RID. Этот RID можно использовать в большинстве функций RenderingServer `light_*`.
После завершения работы с RID вам потребуется освободить его с помощью метода `free_rid` RenderingServer.
Чтобы разместить этот источник света в сцене, прикрепите его к экземпляру с помощью метода `instance_set_base`, используя возвращаемый RID.
**Примечание:** Эквивалентный узел — [AreaLight3D](type-AreaLight3D.md).

<a id="entry-fe519bf6cdfa46"></a>

### `bake_render_uv2(base: RID, material_overrides: RID[], image_size: Vector2i) → Image[]`

Запекает данные материала сетки, переданные в параметре `base` с необязательным `material_overrides`, в набор [Image](type-Image.md)-ов размером `image_size`. Возвращает массив [Image](type-Image.md), содержащий свойства материала, указанные в `BakeChannels`.

<a id="entry-63a56da9533b77"></a>

### `call_on_render_thread(callable: Callable) → void`

Поскольку реальная логика RenderingServer может выполняться в отдельном потоке, доступ к его внутренним функциям из основного (или любого другого) потока приведёт к ошибкам. Чтобы упростить запуск кода, который может безопасно обращаться к внутренним функциям рендеринга (например, [RenderingDevice](type-RenderingDevice.md) и аналогичным классам RD), передайте вызываемый объект через эту функцию, чтобы он выполнялся в потоке рендеринга.

<a id="entry-bffbeb30d50f44"></a>

### `camera_attributes_create() → RID`

Создает объект атрибутов камеры и добавляет его в RenderingServer. К нему можно получить доступ с помощью возвращаемого RID. Этот RID будет использоваться во всех функциях `camera_attributes_` RenderingServer.
После завершения работы с RID вам нужно будет освободить RID с помощью метода `free_rid` RenderingServer.
**Примечание:** Эквивалентный ресурс — [CameraAttributes](type-CameraAttributes.md).

<a id="entry-d121f5de9e5c3a"></a>

### `camera_attributes_set_auto_exposure(camera_attributes: RID, enable: bool, min_sensitivity: float, max_sensitivity: float, speed: float, scale: float) → void`

Устанавливает параметры для использования с эффектом автоэкспозиции. Эти параметры имеют то же значение, что и их аналоги в [CameraAttributes](type-CameraAttributes.md) и [CameraAttributesPractical](type-CameraAttributesPractical.md).

<a id="entry-2c415cf28c9560"></a>

### `camera_attributes_set_dof_blur(camera_attributes: RID, far_enable: bool, far_distance: float, far_transition: float, near_enable: bool, near_distance: float, near_transition: float, amount: float) → void`

Устанавливает параметры, которые будут использоваться с эффектом размытия глубины резкости (DOF). Эти параметры имеют то же значение, что и их аналоги в [CameraAttributesPractical](type-CameraAttributesPractical.md).

<a id="entry-c4fc7bc93a07cc"></a>

### `camera_attributes_set_dof_blur_bokeh_shape(shape: int) → void`

Аргумент `shape` · Перечисление `RenderingServer.DOFBokehShape`

Устанавливает форму узора боке DOF на `shape`. Различные формы могут использоваться для достижения художественного эффекта или для достижения целевых показателей производительности.

<a id="entry-8a5e9ecfcafab5"></a>

### `camera_attributes_set_dof_blur_quality(quality: int, use_jitter: bool) → void`

Аргумент `quality` · Перечисление `RenderingServer.DOFBlurQuality`

Устанавливает уровень качества эффекта размытия DOF на `quality`. `use_jitter` можно использовать для дрожания образцов, взятых во время прохода размытия, чтобы скрыть артефакты за счет большей размытости.

<a id="entry-f8a2754685b89c"></a>

### `camera_attributes_set_exposure(camera_attributes: RID, multiplier: float, normalization: float) → void`

Устанавливает значения экспозиции, которые будут использоваться рендерерами. Величина нормализации используется для включения заданного значения экспозиции (EV) в расчеты рендеринга для уменьшения динамического диапазона сцены. 
Коэффициент нормализации можно рассчитать из значения экспозиции (EV100) следующим образом:


```
func get_exposure_normalization(ev100: float):
	return 1.0 / (pow(2.0, ev100) * 1.2)
```


Значение экспозиции можно рассчитать на основе диафрагмы (в ступенях), выдержки (в секундах) и чувствительности (в ISO) следующим образом:


```
func get_exposure(aperture: float, shutter_speed: float, sensitivity: float):
	return log((aperture * aperture) / shutter_speed * (100.0 / sensitivity)) / log(2)
```

<a id="entry-38b8009e43479e"></a>

### `camera_create() → RID`

Создает 3D-камеру и добавляет ее в RenderingServer. Доступ к ней можно получить с помощью возвращаемого RID. Этот RID будет использоваться во всех функциях `camera_*` RenderingServer.
После завершения работы с RID вам нужно будет освободить RID с помощью метода `free_rid` RenderingServer.
**Примечание:** Эквивалентный узел — [Camera3D](type-Camera3D.md).

<a id="entry-608f06640b2477"></a>

### `camera_set_camera_attributes(camera: RID, effects: RID) → void`

Устанавливает camera_attributes, созданные с помощью `camera_attributes_create`, для указанной камеры.

<a id="entry-029299bc3c1eeb"></a>

### `camera_set_compositor(camera: RID, compositor: RID) → void`

Устанавливает композитор, используемый этой камерой. Эквивалентно `Camera3D.compositor`.

<a id="entry-8f7551434c63d2"></a>

### `camera_set_cull_mask(camera: RID, layers: int) → void`

Устанавливает маску отбраковки, связанную с этой камерой. Маска отбраковки описывает, какие 3D-слои визуализируются этой камерой. Эквивалентно `Camera3D.cull_mask`.

<a id="entry-5484556c8d7de4"></a>

### `camera_set_environment(camera: RID, env: RID) → void`

Устанавливает среду, используемую этой камерой. Эквивалентно `Camera3D.environment`.

<a id="entry-6369160f239e63"></a>

### `camera_set_frustum(camera: RID, size: float, offset: Vector2, z_near: float, z_far: float) → void`

Устанавливает камеру для использования проекции усеченной пирамиды. Этот режим позволяет настраивать аргумент `offset` для создания эффектов "наклонной пирамиды".

<a id="entry-01f3aa988b951f"></a>

### `camera_set_orthogonal(camera: RID, size: float, z_near: float, z_far: float) → void`

Устанавливает камеру на использование ортогональной проекции, также известной как ортографическая проекция. Объекты остаются того же размера на экране, независимо от того, как далеко они находятся.

<a id="entry-e1cca929518ed3"></a>

### `camera_set_perspective(camera: RID, fovy_degrees: float, z_near: float, z_far: float) → void`

Устанавливает камеру на использование перспективной проекции. Объекты на экране становятся меньше, когда они находятся далеко.

<a id="entry-176ca44b5daf37"></a>

### `camera_set_transform(camera: RID, transform: Transform3D) → void`

Устанавливает [Transform3D](type-Transform3D.md) камеры.

<a id="entry-76b87ba777f183"></a>

### `camera_set_use_vertical_aspect(camera: RID, enable: bool) → void`

Если `true`, сохраняет горизонтальное соотношение сторон, которое эквивалентно `Camera3D.KEEP_WIDTH`. Если `false`, сохраняет вертикальное соотношение сторон, которое эквивалентно `Camera3D.KEEP_HEIGHT`.

<a id="entry-a05069fd74f4dd"></a>

### `canvas_create() → RID`

Создает холст и возвращает назначенный [RID](type-RID.md). К нему можно получить доступ с помощью возвращаемого RID. Этот RID будет использоваться во всех функциях `canvas_*` RenderingServer.
После завершения работы с RID вам нужно будет освободить RID с помощью метода `free_rid` RenderingServer.
У холста нет эквивалента [Resource](type-Resource.md) или [Node](type-Node.md).

<a id="entry-6db3e62a53698f"></a>

### `canvas_item_add_animation_slice(item: RID, animation_length: float, slice_begin: float, slice_end: float, offset: float = 0.0) → void`

Последующие команды рисования будут игнорироваться, если они не попадают в указанный фрагмент анимации. Это более быстрый способ реализовать анимацию, которая зацикливается на фоне, а не перерисовывается постоянно.

<a id="entry-8e8ae225afc8a3"></a>

### `canvas_item_add_circle(item: RID, pos: Vector2, radius: float, color: Color, antialiased: bool = false) → void`

Рисует круг на [CanvasItem](type-CanvasItem.md), на который указывает `item` [RID](type-RID.md). См. также `CanvasItem.draw_circle`.

<a id="entry-8626635b041e37"></a>

### `canvas_item_add_clip_ignore(item: RID, ignore: bool) → void`

Если `ignore` имеет значение `true`, игнорировать обрезку элементов, нарисованных с помощью этого элемента холста, пока это не будет вызвано снова с `ignore`, установленным на `false`.

<a id="entry-12624bc8fba2bf"></a>

### `canvas_item_add_ellipse(item: RID, pos: Vector2, major: float, minor: float, color: Color, antialiased: bool = false) → void`

Рисует эллипс с большой полуосью `major` и малой полуосью `minor` на объекте [CanvasItem](type-CanvasItem.md), на который указывает `item` [RID](type-RID.md). См. также `CanvasItem.draw_ellipse`.

<a id="entry-f8c2ef8bb2d79f"></a>

### `canvas_item_add_lcd_texture_rect_region(item: RID, rect: Rect2, texture: RID, src_rect: Rect2, modulate: Color) → void`

См. также `CanvasItem.draw_lcd_texture_rect_region`.

<a id="entry-f56ff055df65d4"></a>

### `canvas_item_add_line(item: RID, from: Vector2, to: Vector2, color: Color, width: float = -1.0, antialiased: bool = false) → void`

Рисует линию на [CanvasItem](type-CanvasItem.md), на которую указывает `item` [RID](type-RID.md). См. также `CanvasItem.draw_line`.

<a id="entry-91cb837a4b7474"></a>

### `canvas_item_add_mesh(item: RID, mesh: RID, transform: Transform2D = Transform2D(1, 0, 0, 1, 0, 0), modulate: Color = Color(1, 1, 1, 1), texture: RID = RID()) → void`

Рисует сетку, созданную с помощью `mesh_create` с заданными `transform`, `modulate` color и `texture`. Используется внутренне [MeshInstance2D](type-MeshInstance2D.md).

<a id="entry-6b16188e893e8d"></a>

### `canvas_item_add_msdf_texture_rect_region(item: RID, rect: Rect2, texture: RID, src_rect: Rect2, modulate: Color = Color(1, 1, 1, 1), outline_size: int = 0, px_range: float = 1.0, scale: float = 1.0) → void`

См. также `CanvasItem.draw_msdf_texture_rect_region`.

<a id="entry-25434db6a1e180"></a>

### `canvas_item_add_multiline(item: RID, points: PackedVector2Array, colors: PackedColorArray, width: float = -1.0, antialiased: bool = false) → void`

Рисует 2D-мультилинию на [CanvasItem](type-CanvasItem.md), на которую указывает `item` [RID](type-RID.md). См. также `CanvasItem.draw_multiline` и `CanvasItem.draw_multiline_colors`.

<a id="entry-120f1157227fd5"></a>

### `canvas_item_add_multimesh(item: RID, mesh: RID, texture: RID = RID()) → void`

Рисует 2D [MultiMesh](type-MultiMesh.md) на [CanvasItem](type-CanvasItem.md), на который указывает `item` [RID](type-RID.md). См. также `CanvasItem.draw_multimesh`.

<a id="entry-e0608499b11ecc"></a>

### `canvas_item_add_nine_patch(item: RID, rect: Rect2, source: Rect2, texture: RID, topleft: Vector2, bottomright: Vector2, x_axis_mode: int = 0, y_axis_mode: int = 0, draw_center: bool = true, modulate: Color = Color(1, 1, 1, 1)) → void`

Аргумент `x_axis_mode` · Перечисление `RenderingServer.NinePatchAxisMode`

Аргумент `y_axis_mode` · Перечисление `RenderingServer.NinePatchAxisMode`

Рисует прямоугольник из девяти частей на [CanvasItem](type-CanvasItem.md), на который указывает `item` [RID](type-RID.md).

<a id="entry-bf4bdfd9b83b64"></a>

### `canvas_item_add_particles(item: RID, particles: RID, texture: RID) → void`

Рисует частицы на [CanvasItem](type-CanvasItem.md), на который указывает `item` [RID](type-RID.md).

<a id="entry-b0066a25dca9e5"></a>

### `canvas_item_add_polygon(item: RID, points: PackedVector2Array, colors: PackedColorArray, uvs: PackedVector2Array = PackedVector2Array(), texture: RID = RID()) → void`

Рисует 2D-полигон на [CanvasItem](type-CanvasItem.md), на который указывает `item` [RID](type-RID.md). Если вам нужна большая гибкость (например, возможность использовать кости), используйте `canvas_item_add_triangle_array`. См. также `CanvasItem.draw_polygon`.
**Примечание:** Если вы часто перерисовываете один и тот же полигон с большим количеством вершин, рассмотрите возможность предварительного расчета триангуляции с помощью `Geometry2D.triangulate_polygon` и использования `CanvasItem.draw_mesh`, `CanvasItem.draw_multimesh` или `canvas_item_add_triangle_array`.

<a id="entry-ac6f8bb84c90c5"></a>

### `canvas_item_add_polyline(item: RID, points: PackedVector2Array, colors: PackedColorArray, width: float = -1.0, antialiased: bool = false) → void`

Рисует 2D-полилинию на [CanvasItem](type-CanvasItem.md), на который указывает `item` [RID](type-RID.md). См. также `CanvasItem.draw_polyline` и `CanvasItem.draw_polyline_colors`.

<a id="entry-8827b47da8b6e3"></a>

### `canvas_item_add_primitive(item: RID, points: PackedVector2Array, colors: PackedColorArray, uvs: PackedVector2Array, texture: RID) → void`

Рисует 2D-примитив на [CanvasItem](type-CanvasItem.md), на который указывает `item` [RID](type-RID.md). См. также `CanvasItem.draw_primitive`.

<a id="entry-eb1c393487e4ee"></a>

### `canvas_item_add_rect(item: RID, rect: Rect2, color: Color, antialiased: bool = false) → void`

Рисует прямоугольник на [CanvasItem](type-CanvasItem.md), на который указывает `item` [RID](type-RID.md). См. также `CanvasItem.draw_rect`.

<a id="entry-67967e2c345cba"></a>

### `canvas_item_add_set_transform(item: RID, transform: Transform2D) → void`

Устанавливает [Transform2D](type-Transform2D.md), который будет использоваться для преобразования последующих команд элемента холста.

<a id="entry-4cd5142c6d180d"></a>

### `canvas_item_add_texture_rect(item: RID, rect: Rect2, texture: RID, tile: bool = false, modulate: Color = Color(1, 1, 1, 1), transpose: bool = false) → void`

Рисует 2D-текстурированный прямоугольник на [CanvasItem](type-CanvasItem.md), на который указывает `item` [RID](type-RID.md). См. также `CanvasItem.draw_texture_rect` и `Texture2D.draw_rect`.

<a id="entry-db3931edaf6751"></a>

### `canvas_item_add_texture_rect_region(item: RID, rect: Rect2, texture: RID, src_rect: Rect2, modulate: Color = Color(1, 1, 1, 1), transpose: bool = false, clip_uv: bool = true) → void`

Рисует указанную область 2D-текстурированного прямоугольника на [CanvasItem](type-CanvasItem.md), на который указывает `item` [RID](type-RID.md). См. также `CanvasItem.draw_texture_rect_region` и `Texture2D.draw_rect_region`.

<a id="entry-9c925cdfdfab24"></a>

### `canvas_item_add_triangle_array(item: RID, indices: PackedInt32Array, points: PackedVector2Array, colors: PackedColorArray, uvs: PackedVector2Array = PackedVector2Array(), bones: PackedInt32Array = PackedInt32Array(), weights: PackedFloat32Array = PackedFloat32Array(), texture: RID = RID(), count: int = -1) → void`

Рисует массив треугольников на [CanvasItem](type-CanvasItem.md), на который указывает `item` [RID](type-RID.md). Он используется внутренне [Line2D](type-Line2D.md) и [StyleBoxFlat](type-StyleBoxFlat.md) для рендеринга. `canvas_item_add_triangle_array` очень гибкий, но более сложный в использовании, чем `canvas_item_add_polygon`.
**Примечание:** Если `count` установлен на неотрицательное значение, будут нарисованы только первые `count * 3` индексы (соответствующие `count` треугольников). В противном случае нарисованы все индексы.

<a id="entry-79e7cccf6e7242"></a>

### `canvas_item_attach_skeleton(item: RID, skeleton: RID) → void`

Прикрепляет скелет к [CanvasItem](type-CanvasItem.md). Удаляет предыдущий скелет.

<a id="entry-d3faef7ebba8e7"></a>

### `canvas_item_clear(item: RID) → void`

Очищает [CanvasItem](type-CanvasItem.md) и удаляет все команды в нем.

<a id="entry-acba4815e8e2d5"></a>

### `canvas_item_create() → RID`

Создает новый экземпляр CanvasItem и возвращает его [RID](type-RID.md). К нему можно получить доступ с помощью возвращаемого RID. Этот RID будет использоваться во всех функциях `canvas_item_*` RenderingServer.
После завершения работы с RID вам нужно будет освободить RID с помощью метода `free_rid` RenderingServer.
**Примечание:** Эквивалентный узел — [CanvasItem](type-CanvasItem.md).

<a id="entry-b113619d3d0694"></a>

### `canvas_item_get_instance_shader_parameter(instance: RID, parameter: StringName) → Variant`

Модификаторы `const`

Возвращает значение униформы шейдера для каждого экземпляра из указанного экземпляра элемента холста. Эквивалентно `CanvasItem.get_instance_shader_parameter`.

<a id="entry-0cd9227c90ebee"></a>

### `canvas_item_get_instance_shader_parameter_default_value(instance: RID, parameter: StringName) → Variant`

Модификаторы `const`

Возвращает значение по умолчанию для шейдера-единообразного экземпляра из указанного экземпляра элемента холста. Эквивалентно `CanvasItem.get_instance_shader_parameter`.

<a id="entry-9968ee1db48a28"></a>

### `canvas_item_get_instance_shader_parameter_list(instance: RID) → Dictionary[]`

Модификаторы `const`

Возвращает словарь имен униформ шейдера для каждого экземпляра униформ шейдера для каждого экземпляра из указанного экземпляра элемента холста.
Возвращаемый словарь находится в формате PropertyInfo с ключами `name`, `class_name`, `type`, `hint`, `hint_string` и `usage`.

<a id="entry-1b94e801080c6f"></a>

### `canvas_item_reset_physics_interpolation(item: RID) → void`

Предотвращает интерполяцию физики для текущего физического тика. 
Это полезно при перемещении элемента холста в новое место, чтобы обеспечить мгновенное изменение, а не интерполяцию из предыдущего места.

<a id="entry-fcbfe702c8d3aa"></a>

### `canvas_item_set_canvas_group_mode(item: RID, mode: int, clear_margin: float = 5.0, fit_empty: bool = false, fit_margin: float = 0.0, blur_mipmaps: bool = false) → void`

Аргумент `mode` · Перечисление `RenderingServer.CanvasGroupMode`

Устанавливает режим группы холста, используемый во время 2D-рендеринга для элемента холста, указанного в `item` RID. Для более быстрой, но более ограниченной обрезки используйте `canvas_item_set_clip`.
**Примечание:** Эквивалентная функциональность узла находится в [CanvasGroup](type-CanvasGroup.md) и `CanvasItem.clip_children`.

<a id="entry-ff54da00efb11b"></a>

### `canvas_item_set_clip(item: RID, clip: bool) → void`

Если `clip` равен `true`, элемент холста, указанный RID `item`, не будет рисовать ничего за пределами координат его прямоугольника. Это отсечение быстрое, но работает только с прямоугольниками, выровненными по осям. Это означает, что вращение игнорируется прямоугольником отсечения. Для более сложных форм отсечения используйте вместо этого `canvas_item_set_canvas_group_mode`.
**Примечание:** Эквивалентная функциональность узла находится в `Label.clip_text`, [RichTextLabel](type-RichTextLabel.md) (всегда включен) и других.

<a id="entry-51dab2986aa9be"></a>

### `canvas_item_set_copy_to_backbuffer(item: RID, enabled: bool, rect: Rect2) → void`

Устанавливает [CanvasItem](type-CanvasItem.md) для копирования прямоугольника в фоновый буфер.

<a id="entry-f40a8595631452"></a>

### `canvas_item_set_custom_rect(item: RID, use_custom_rect: bool, rect: Rect2 = Rect2(0, 0, 0, 0)) → void`

Если `use_custom_rect` равен `true`, устанавливает пользовательский прямоугольник видимости (используемый для отбраковки) на `rect` для элемента холста, указанного `item`. Установка пользовательского прямоугольника видимости может снизить нагрузку на ЦП при рисовании большого количества 2D-экземпляров. Если `use_custom_rect` равен `false`, автоматически вычисляет прямоугольник видимости на основе команд рисования элемента холста.

<a id="entry-85eda907370888"></a>

### `canvas_item_set_default_texture_filter(item: RID, filter: int) → void`

Аргумент `filter` · Перечисление `RenderingServer.CanvasItemTextureFilter`

Устанавливает режим фильтра текстуры по умолчанию для элемента холста, указанного в `item` RID. Эквивалентно `CanvasItem.texture_filter`.

<a id="entry-9d5163f4bc6179"></a>

### `canvas_item_set_default_texture_repeat(item: RID, repeat: int) → void`

Аргумент `repeat` · Перечисление `RenderingServer.CanvasItemTextureRepeat`

Устанавливает режим повторения текстуры по умолчанию для элемента холста, указанного в `item` RID. Эквивалентно `CanvasItem.texture_repeat`.

<a id="entry-1256a28ae19d2e"></a>

### `canvas_item_set_distance_field_mode(item: RID, enabled: bool) → void`

Если `enabled` равно `true`, включает режим многоканальной визуализации поля расстояний со знаком для элемента холста, указанного в `item` RID. Это предназначено для использования при визуализации шрифтов или специально сгенерированных изображений с помощью [msdfgen](https://github.com/Chlumsky/msdfgen).

<a id="entry-13fab45c2a4856"></a>

### `canvas_item_set_draw_behind_parent(item: RID, enabled: bool) → void`

Если `enabled` равно `true`, рисует элемент холста, указанный RID `item`, позади его родителя. Эквивалентно `CanvasItem.show_behind_parent`.

<a id="entry-f20870cfec39bf"></a>

### `canvas_item_set_draw_index(item: RID, index: int) → void`

Устанавливает индекс для [CanvasItem](type-CanvasItem.md).

<a id="entry-a5ad60833981d8"></a>

### `canvas_item_set_instance_shader_parameter(instance: RID, parameter: StringName, value: Variant) → void`

Устанавливает униформу шейдера для каждого экземпляра на указанном экземпляре элемента холста. Эквивалентно `CanvasItem.set_instance_shader_parameter`.

<a id="entry-e4660838a5c821"></a>

### `canvas_item_set_interpolated(item: RID, interpolated: bool) → void`

Если `interpolated` равен `true`, включается интерполяция физики для элемента холста.

<a id="entry-a21cabd2613048"></a>

### `canvas_item_set_light_mask(item: RID, mask: int) → void`

Устанавливает свет `mask` для элемента холста, указанного в `item` RID. Эквивалентно `CanvasItem.light_mask`.

<a id="entry-ae3b1b29163f53"></a>

### `canvas_item_set_material(item: RID, material: RID) → void`

Устанавливает новый `material` для элемента холста, указанного в `item` RID. Эквивалентно `CanvasItem.material`.

<a id="entry-2546b68f1ce23c"></a>

### `canvas_item_set_modulate(item: RID, color: Color) → void`

Умножает цвет элемента холста, указанного RID `item`, влияя на его дочерние элементы. См. также `canvas_item_set_self_modulate`. Эквивалентно `CanvasItem.modulate`.

<a id="entry-5af93e9b71522a"></a>

### `canvas_item_set_parent(item: RID, parent: RID) → void`

Устанавливает родительский [CanvasItem](type-CanvasItem.md) для [CanvasItem](type-CanvasItem.md). Элемент унаследует преобразование, модуляцию и видимость от своего родителя, как узлы [CanvasItem](type-CanvasItem.md) в дереве сцены.

<a id="entry-2225a75201f843"></a>

### `canvas_item_set_self_modulate(item: RID, color: Color) → void`

Умножает цвет элемента холста, указанного RID `item`, не влияя на его дочерние элементы. См. также `canvas_item_set_modulate`. Эквивалентно `CanvasItem.self_modulate`.

<a id="entry-28eaf0795a84c4"></a>

### `canvas_item_set_sort_children_by_y(item: RID, enabled: bool) → void`

Если `enabled` равно `true`, дочерние узлы с самой низкой позицией Y рисуются перед узлами с более высокой позицией Y. Сортировка по Y влияет только на дочерние элементы, которые наследуются от элемента холста, указанного в `item` RID, а не на сам элемент холста. Эквивалентно `CanvasItem.y_sort_enabled`.

<a id="entry-7821e22ecedccf"></a>

### `canvas_item_set_transform(item: RID, transform: Transform2D) → void`

Устанавливает `transform` элемента холста, указанного RID `item`. Это влияет на то, где и как будет нарисован элемент. Преобразования дочерних элементов холста умножаются на преобразование их родительского элемента. Эквивалентно `Node2D.transform`.

<a id="entry-048b1f5209e295"></a>

### `canvas_item_set_use_parent_material(item: RID, enabled: bool) → void`

Устанавливает, использует ли [CanvasItem](type-CanvasItem.md) материал своего родителя.

<a id="entry-a482625eeb231c"></a>

### `canvas_item_set_visibility_layer(item: RID, visibility_layer: int) → void`

Устанавливает слой видимости рендеринга, связанный с этим [CanvasItem](type-CanvasItem.md). Только узлы [Viewport](type-Viewport.md) с соответствующей маской рендеринга будут рендерить этот [CanvasItem](type-CanvasItem.md).

<a id="entry-e5e1fe41a5a60d"></a>

### `canvas_item_set_visibility_notifier(item: RID, enable: bool, area: Rect2, enter_callable: Callable, exit_callable: Callable) → void`

Устанавливает заданный [CanvasItem](type-CanvasItem.md) как уведомитель видимости. `area` определяет область обнаружения видимости. `enter_callable` вызывается, когда [CanvasItem](type-CanvasItem.md) попадает на экран, `exit_callable` вызывается, когда [CanvasItem](type-CanvasItem.md) покидает экран. Если `enable` равен `false`, элемент больше не будет функционировать как уведомитель.
Этот метод можно использовать для ручной имитации [VisibleOnScreenNotifier2D](type-VisibleOnScreenNotifier2D.md).

<a id="entry-73a61bd09463c8"></a>

### `canvas_item_set_visible(item: RID, visible: bool) → void`

Устанавливает видимость [CanvasItem](type-CanvasItem.md).

<a id="entry-eec9074ca532fc"></a>

### `canvas_item_set_z_as_relative_to_parent(item: RID, enabled: bool) → void`

Если эта опция включена, Z-индекс родителя будет добавлен к Z-индексу дочернего элемента.

<a id="entry-b060a4760007a4"></a>

### `canvas_item_set_z_index(item: RID, z_index: int) → void`

Устанавливает индекс Z [CanvasItem](type-CanvasItem.md), т. е. порядок его отрисовки (меньшие индексы отрисовываются первыми).

<a id="entry-7229399858737b"></a>

### `canvas_item_transform_physics_interpolation(item: RID, transform: Transform2D) → void`

Преобразует как текущее, так и предыдущее сохраненное преобразование для элемента холста. 
Это позволяет преобразовывать элемент холста, не создавая «сбоев» в интерполяции, что особенно полезно для больших миров, использующих смещающееся начало координат.

<a id="entry-097a82743fbaf2"></a>

### `canvas_light_attach_to_canvas(light: RID, canvas: RID) → void`

Прикрепляет подсветку холста к холсту. Удаляет ее с предыдущего холста.

<a id="entry-d2b96862b0c14f"></a>

### `canvas_light_create() → RID`

Создает источник света на холсте и добавляет его в RenderingServer. Доступ к нему можно получить с помощью возвращаемого RID. Этот RID будет использоваться во всех функциях RenderingServer `canvas_light_*`.
После завершения работы с RID вам нужно будет освободить RID с помощью метода RenderingServer `free_rid`.
**Примечание:** Эквивалентный узел — [Light2D](type-Light2D.md).

<a id="entry-f4e94abe409d7c"></a>

### `canvas_light_occluder_attach_to_canvas(occluder: RID, canvas: RID) → void`

Прикрепляет к холсту светозащитный элемент. Удаляет его с предыдущего холста.

<a id="entry-009b365ffaa6be"></a>

### `canvas_light_occluder_create() → RID`

Создает световой окклюдер и добавляет его в RenderingServer. Доступ к нему можно получить с помощью возвращаемого RID. Этот RID будет использоваться во всех функциях RenderingServer `canvas_light_occluder_*`.
После завершения работы с RID вам нужно будет освободить RID с помощью метода RenderingServer `free_rid`.
**Примечание:** Эквивалентный узел — [LightOccluder2D](type-LightOccluder2D.md).

<a id="entry-4fa8ba69d680b0"></a>

### `canvas_light_occluder_reset_physics_interpolation(occluder: RID) → void`

Предотвращает интерполяцию физики для текущего физического тика. 
Это полезно при перемещении окклюдера в новое место, чтобы обеспечить мгновенное изменение, а не интерполяцию из предыдущего места.

<a id="entry-365862437a4886"></a>

### `canvas_light_occluder_set_as_sdf_collision(occluder: RID, enable: bool) → void`

Включает или отключает использование световой окклюдер элемента в качестве поля знакового расстояния для столкновений 2D частиц.

<a id="entry-067af57cf2f249"></a>

### `canvas_light_occluder_set_enabled(occluder: RID, enabled: bool) → void`

Включает или выключает светозащитный экран.

<a id="entry-8f16af78503466"></a>

### `canvas_light_occluder_set_interpolated(occluder: RID, interpolated: bool) → void`

Если `interpolated` равен `true`, включается физическая интерполяция для светового окклюдера.

<a id="entry-c365776e4af3dd"></a>

### `canvas_light_occluder_set_light_mask(occluder: RID, mask: int) → void`

Световая маска. Более подробную информацию о световых масках см. в [LightOccluder2D](type-LightOccluder2D.md).

<a id="entry-57540f3f700985"></a>

### `canvas_light_occluder_set_polygon(occluder: RID, polygon: RID) → void`

Устанавливает полигон окклюдера света.

<a id="entry-f65d969e2bbc46"></a>

### `canvas_light_occluder_set_transform(occluder: RID, transform: Transform2D) → void`

Устанавливает [Transform2D](type-Transform2D.md) светового окклюдера.

<a id="entry-aa7ac1d584c4b5"></a>

### `canvas_light_occluder_transform_physics_interpolation(occluder: RID, transform: Transform2D) → void`

Преобразует как текущее, так и предыдущее сохраненное преобразование для светового окклюдера. 
Это позволяет преобразовывать окклюдер, не создавая «сбоев» в интерполяции, что особенно полезно для больших миров, использующих смещающееся начало координат.

<a id="entry-170f6d62e9a453"></a>

### `canvas_light_reset_physics_interpolation(light: RID) → void`

Предотвращает интерполяцию физики для текущего физического тика. 
Это полезно при перемещении элемента холста в новое место, чтобы обеспечить мгновенное изменение, а не интерполяцию из предыдущего места.

<a id="entry-1df89e6e511145"></a>

### `canvas_light_set_blend_mode(light: RID, mode: int) → void`

Аргумент `mode` · Перечисление `RenderingServer.CanvasLightBlendMode`

Устанавливает режим смешивания для данного источника света на холсте на `mode`. Эквивалентно `Light2D.blend_mode`.

<a id="entry-d0a79afc401e19"></a>

### `canvas_light_set_color(light: RID, color: Color) → void`

Устанавливает цвет света.

<a id="entry-a84fbaead7dc3c"></a>

### `canvas_light_set_enabled(light: RID, enabled: bool) → void`

Включает или выключает подсветку холста.

<a id="entry-1be543cf5195c9"></a>

### `canvas_light_set_energy(light: RID, energy: float) → void`

Устанавливает энергию полотняного светильника.

<a id="entry-9f76431cca90e5"></a>

### `canvas_light_set_height(light: RID, height: float) → void`

Устанавливает высоту холста-светильника.

<a id="entry-48abfb56e34978"></a>

### `canvas_light_set_interpolated(light: RID, interpolated: bool) → void`

Если `interpolated` равен `true`, включается физическая интерполяция для источника света на холсте.

<a id="entry-e8a2df46a3e780"></a>

### `canvas_light_set_item_cull_mask(light: RID, mask: int) → void`

Световая маска. Более подробную информацию о световых масках см. в [LightOccluder2D](type-LightOccluder2D.md).

<a id="entry-f4e30eda196f8e"></a>

### `canvas_light_set_item_shadow_cull_mask(light: RID, mask: int) → void`

Двоичная маска, используемая для определения того, на какие слои влияют тени этого источника света. См. [LightOccluder2D](type-LightOccluder2D.md) для получения дополнительной информации о масках света.

<a id="entry-b947923eb3aa8e"></a>

### `canvas_light_set_layer_range(light: RID, min_layer: int, max_layer: int) → void`

Диапазон слоев, который визуализируется с помощью этого источника света.

<a id="entry-26f77136bd03e7"></a>

### `canvas_light_set_mode(light: RID, mode: int) → void`

Аргумент `mode` · Перечисление `RenderingServer.CanvasLightMode`

Устанавливает режим light холста.

<a id="entry-a235d3e1e03c40"></a>

### `canvas_light_set_shadow_color(light: RID, color: Color) → void`

Устанавливает цвет тени источника света на холсте.

<a id="entry-8ec6fbe01c2df9"></a>

### `canvas_light_set_shadow_enabled(light: RID, enabled: bool) → void`

Включает или отключает тень от источника света на холсте.

<a id="entry-46ab7448910fe6"></a>

### `canvas_light_set_shadow_filter(light: RID, filter: int) → void`

Аргумент `filter` · Перечисление `RenderingServer.CanvasLightShadowFilter`

Устанавливает фильтр тени света холста.

<a id="entry-8273c20f2c6c95"></a>

### `canvas_light_set_shadow_smooth(light: RID, smooth: float) → void`

Сглаживает тень. Чем ниже, тем глаже.

<a id="entry-19165c561cfd59"></a>

### `canvas_light_set_texture(light: RID, texture: RID) → void`

Устанавливает текстуру, используемую [PointLight2D](type-PointLight2D.md). Эквивалентно `PointLight2D.texture`.

<a id="entry-5cc2424ce9f40f"></a>

### `canvas_light_set_texture_offset(light: RID, offset: Vector2) → void`

Устанавливает смещение текстуры [PointLight2D](type-PointLight2D.md). Эквивалентно `PointLight2D.offset`.

<a id="entry-052f1f74f4dc5a"></a>

### `canvas_light_set_texture_scale(light: RID, scale: float) → void`

Устанавливает масштабный коэффициент текстуры [PointLight2D](type-PointLight2D.md). Эквивалентно `PointLight2D.texture_scale`.

<a id="entry-30a208230a6517"></a>

### `canvas_light_set_transform(light: RID, transform: Transform2D) → void`

Устанавливает [Transform2D](type-Transform2D.md) источника света на холсте.

<a id="entry-dc8a262adbc8b6"></a>

### `canvas_light_set_z_range(light: RID, min_z: int, max_z: int) → void`

Устанавливает диапазон Z объектов, на которые будет воздействовать этот свет. Эквивалентно `Light2D.range_z_min` и `Light2D.range_z_max`.

<a id="entry-a0e3ceb032f7b2"></a>

### `canvas_light_transform_physics_interpolation(light: RID, transform: Transform2D) → void`

Преобразует как текущее, так и предыдущее сохраненное преобразование для источника света на холсте. 
Это позволяет преобразовывать источник света, не создавая «сбоев» в интерполяции, что особенно полезно для больших миров, использующих смещающееся начало координат.

<a id="entry-e4e0329e8478fe"></a>

### `canvas_occluder_polygon_create() → RID`

Создает новый многоугольник окклюдера света и добавляет его в RenderingServer. К нему можно получить доступ с помощью возвращаемого RID. Этот RID будет использоваться во всех функциях RenderingServer `canvas_occluder_polygon_*`.
После завершения работы с RID вам нужно будет освободить RID с помощью метода RenderingServer `free_rid`.
**Примечание:** Эквивалентный ресурс — [OccluderPolygon2D](type-OccluderPolygon2D.md).

<a id="entry-73e99be763dc20"></a>

### `canvas_occluder_polygon_set_cull_mode(occluder_polygon: RID, mode: int) → void`

Аргумент `mode` · Перечисление `RenderingServer.CanvasOccluderPolygonCullMode`

Устанавливает режим отбраковки полигона окклюдера.

<a id="entry-e195e8993cb887"></a>

### `canvas_occluder_polygon_set_shape(occluder_polygon: RID, shape: PackedVector2Array, closed: bool) → void`

Задает форму многоугольника окклюдера.

<a id="entry-a94fa3c03b8343"></a>

### `canvas_set_disable_scale(disable: bool) → void`

Если `disable` имеет значение `true`, 2D-рендеринг игнорирует масштаб холста, определенный для каждого слоя холста. Это влияет на [CanvasLayer](type-CanvasLayer.md) со свойством `CanvasLayer.follow_viewport_enabled`, установленным в `true`.
В редакторе по умолчанию это значение установлено в `true`, а при включении **Вид > Предварительный просмотр масштаба холста** в верхней части окна просмотра 2D-редактора устанавливается в `false`.
**Примечание:** Установка этого значения в `true` не влияет на поведение `CanvasLayer.scale`, `Node2D.scale` или `Control.scale`.

<a id="entry-0368a1b7e395cc"></a>

### `canvas_set_item_mirroring(canvas: RID, item: RID, mirroring: Vector2) → void`

Копия элемента холста будет нарисована с локальным смещением `mirroring`.
**Примечание:** Это эквивалентно вызову `canvas_set_item_repeat` как `canvas_set_item_repeat(item, mirroring, 1)`, с дополнительной проверкой, гарантирующей, что `canvas` является родителем `item`.

<a id="entry-e6eb1c2f7fab21"></a>

### `canvas_set_item_repeat(item: RID, repeat_size: Vector2, repeat_times: int) → void`

Копия элемента холста будет нарисована с локальным смещением `repeat_size` на количество раз `repeat_times`. По мере увеличения `repeat_times` копии будут расходиться от исходной текстуры.

<a id="entry-9e8e8dd9c69ef5"></a>

### `canvas_set_modulate(canvas: RID, color: Color) → void`

Модулирует все цвета на заданном холсте.

<a id="entry-7509e8bca058cc"></a>

### `canvas_set_shadow_texture_size(size: int) → void`

Устанавливает `ProjectSettings.rendering/2d/shadow_atlas/size` для использования при рендеринге тени [Light2D](type-Light2D.md) (в пикселях). Значение округляется до ближайшей степени 2.

<a id="entry-d1235013140977"></a>

### `canvas_texture_create() → RID`

Создает текстуру холста и добавляет ее в RenderingServer. Доступ к ней можно получить с помощью возвращаемого RID. Этот RID будет использоваться во всех функциях RenderingServer `canvas_texture_*`.
После завершения работы с RID вам нужно будет освободить RID с помощью метода RenderingServer `free_rid`. См. также `texture_2d_create`.
**Примечание:** Эквивалентный ресурс — [CanvasTexture](type-CanvasTexture.md), и он предназначен только для использования в 2D-рендеринге, а не в 3D.

<a id="entry-2c6257b4fb337d"></a>

### `canvas_texture_set_channel(canvas_texture: RID, channel: int, texture: RID) → void`

Аргумент `channel` · Перечисление `RenderingServer.CanvasTextureChannel`

Устанавливает `texture` `channel` для текстуры холста, указанной RID `canvas_texture`. Эквивалентно `CanvasTexture.diffuse_texture`, `CanvasTexture.normal_texture` и `CanvasTexture.specular_texture`.

<a id="entry-54a3161002c6c4"></a>

### `canvas_texture_set_shading_parameters(canvas_texture: RID, base_color: Color, shininess: float) → void`

Устанавливает `base_color` и `shininess` для использования в текстуре холста, указанной в `canvas_texture` RID. Эквивалентно `CanvasTexture.specular_color` и `CanvasTexture.specular_shininess`.

<a id="entry-f2760f7b2ff46e"></a>

### `canvas_texture_set_texture_filter(canvas_texture: RID, filter: int) → void`

Аргумент `filter` · Перечисление `RenderingServer.CanvasItemTextureFilter`

Устанавливает режим текстуры `filter`, который будет использоваться для текстуры холста, указанной в RID `canvas_texture`.

<a id="entry-588f6e26ab6bef"></a>

### `canvas_texture_set_texture_repeat(canvas_texture: RID, repeat: int) → void`

Аргумент `repeat` · Перечисление `RenderingServer.CanvasItemTextureRepeat`

Устанавливает режим текстуры `repeat`, который будет использоваться для текстуры холста, указанной в RID `canvas_texture`.

<a id="entry-4a41d9789c1e1c"></a>

### `compositor_create() → RID`

Создает новый композитор и добавляет его в RenderingServer. К нему можно получить доступ с помощью возвращаемого RID.
После завершения работы с RID вам нужно будет освободить RID с помощью метода `free_rid` RenderingServer.

<a id="entry-ed002dd4ef5867"></a>

### `compositor_effect_create() → RID`

Создает новый эффект рендеринга и добавляет его в RenderingServer. К нему можно получить доступ с помощью возвращаемого RID.
После завершения работы с RID вам нужно будет освободить RID с помощью метода `free_rid` RenderingServer.

<a id="entry-8214d540c9a7c1"></a>

### `compositor_effect_set_callback(effect: RID, callback_type: int, callback: Callable) → void`

Аргумент `callback_type` · Перечисление `RenderingServer.CompositorEffectCallbackType`

Устанавливает тип обратного вызова (`callback_type`) и метод обратного вызова (`callback`) для этого эффекта рендеринга.

<a id="entry-b020b0f4ebf2b8"></a>

### `compositor_effect_set_enabled(effect: RID, enabled: bool) → void`

Включает/отключает этот эффект рендеринга.

<a id="entry-9da180e7fafca3"></a>

### `compositor_effect_set_flag(effect: RID, flag: int, set: bool) → void`

Аргумент `flag` · Перечисление `RenderingServer.CompositorEffectFlags`

Устанавливает флаг (`flag`) для этого эффекта рендеринга на `true` или `false` (`set`).

<a id="entry-9e1aed46e70f3e"></a>

### `compositor_set_compositor_effects(compositor: RID, effects: RID[]) → void`

Устанавливает эффекты композитора для указанного RID композитора. `effects` должен быть массивом, содержащим RID, созданные с помощью `compositor_effect_create`.

<a id="entry-db038b835c5d2c"></a>

### `create_local_rendering_device() → RenderingDevice`

[rendering_server.cpp, строка 1889](../source/servers/eb18ab7e893397.html#f35)

Модификаторы `const`

Создает RenderingDevice, который можно использовать для выполнения операций рисования и вычисления в отдельном потоке. Не может рисовать на экране или обмениваться данными с глобальным RenderingDevice.
**Примечание:** При использовании драйвера рендеринга OpenGL или при работе в режиме headless эта функция всегда возвращает `null`.

<a id="entry-80955b9f204e9f"></a>

### `debug_canvas_item_get_rect(item: RID) → Rect2`

[rendering_server.cpp, строка 1811](../source/servers/eb18ab7e893397.html#f32)

Возвращает ограничивающий прямоугольник для элемента холста в локальном пространстве, рассчитанный рендерером. Эта граница используется внутренне для отбраковки.
**Предупреждение:** Эта функция предназначена для отладки в редакторе и будет проходить и возвращать ноль [Rect2](type-Rect2.md) в экспортированных проектах.

<a id="entry-9bef76727325e7"></a>

### `decal_create() → RID`

Создает декаль и добавляет ее в RenderingServer. Доступ к ней можно получить с помощью возвращаемого RID. Этот RID будет использоваться во всех функциях RenderingServer `decal_*`.
После завершения работы с RID вам нужно будет освободить RID с помощью метода RenderingServer `free_rid`.
Чтобы разместить на сцене, прикрепите эту декаль к экземпляру с помощью `instance_set_base`, используя возвращаемый RID.
**Примечание:** Эквивалентный узел — [Decal](type-Decal.md).

<a id="entry-25b8633f5f1c53"></a>

### `decal_set_albedo_mix(decal: RID, albedo_mix: float) → void`

Устанавливает `albedo_mix` в декале, указанном `decal` RID. Эквивалентно `Decal.albedo_mix`.

<a id="entry-ed46bb1bc698d7"></a>

### `decal_set_cull_mask(decal: RID, mask: int) → void`

Устанавливает отбраковку `mask` в декале, указанном `decal` RID. Эквивалентно `Decal.cull_mask`.

<a id="entry-c2e305ddc80578"></a>

### `decal_set_distance_fade(decal: RID, enabled: bool, begin: float, length: float) → void`

keywords `decal_set_lod`

Устанавливает параметры затухания расстояния в декале, указанном в `decal` RID. Эквивалентно `Decal.distance_fade_enabled`, `Decal.distance_fade_begin` и `Decal.distance_fade_length`.

<a id="entry-62f22688531b5e"></a>

### `decal_set_emission_energy(decal: RID, energy: float) → void`

Устанавливает эмиссию `energy` в наклейке, указанной `decal` RID. Эквивалентно `Decal.emission_energy`.

<a id="entry-c34b0a73b39f4a"></a>

### `decal_set_fade(decal: RID, above: float, below: float) → void`

Устанавливает верхний затухание (`above`) и нижний затухание (`below`) в декале, указанном в `decal` RID. Эквивалентно `Decal.upper_fade` и `Decal.lower_fade`.

<a id="entry-39a2f437a638bd"></a>

### `decal_set_modulate(decal: RID, color: Color) → void`

Устанавливает множитель цвета в декале, указанный в `decal` RID, на `color`. Эквивалентно `Decal.modulate`.

<a id="entry-5120180c366e87"></a>

### `decal_set_normal_fade(decal: RID, fade: float) → void`

Устанавливает нормальный `fade` в декале, указанном `decal` RID. Эквивалентно `Decal.normal_fade`.

<a id="entry-24f9bd8a84e8f9"></a>

### `decal_set_size(decal: RID, size: Vector3) → void`

Устанавливает `size` декали, указанный в `decal` RID. Эквивалентно `Decal.size`.

<a id="entry-e17a2a252d8a12"></a>

### `decal_set_texture(decal: RID, type: int, texture: RID) → void`

Аргумент `type` · Перечисление `RenderingServer.DecalTexture`

Устанавливает `texture` в указанном слоте текстуры `type` для указанной декали. Эквивалентно `Decal.set_texture`.

<a id="entry-2a1b7a4aaa79d0"></a>

### `decals_set_filter(filter: int) → void`

Аргумент `filter` · Перечисление `RenderingServer.DecalFilter`

Устанавливает режим текстуры `filter` для использования при рендеринге декалей. Этот параметр является глобальным и не может быть установлен для каждой декали.

<a id="entry-394f4c2c76e56d"></a>

### `directional_light_create() → RID`

Создает направленный свет и добавляет его в RenderingServer. Доступ к нему можно получить с помощью возвращаемого RID. Этот RID можно использовать в большинстве функций RenderingServer `light_*`.
После завершения работы с RID вам нужно будет освободить RID с помощью метода RenderingServer `free_rid`.
Чтобы разместить в сцене, прикрепите этот направленный свет к экземпляру с помощью `instance_set_base`, используя возвращаемый RID.
**Примечание:** Эквивалентный узел — [DirectionalLight3D](type-DirectionalLight3D.md).

<a id="entry-8a42c174d20c83"></a>

### `directional_shadow_atlas_set_size(size: int, is_16bits: bool) → void`

Устанавливает `size` направленных световых теней в 3D. См. также `ProjectSettings.rendering/lights_and_shadows/directional_shadow/size`. Этот параметр является глобальным и не может быть установлен для каждого окна просмотра.

<a id="entry-24203e4bebf5af"></a>

### `directional_soft_shadow_filter_set_quality(quality: int) → void`

Аргумент `quality` · Перечисление `RenderingServer.ShadowQuality`

Устанавливает фильтр `quality` для направленных световых теней в 3D. См. также `ProjectSettings.rendering/lights_and_shadows/directional_shadow/soft_shadow_filter_quality`. Этот параметр является глобальным и не может быть установлен для каждого окна просмотра.

<a id="entry-822913531e929d"></a>

### `environment_bake_panorama(environment: RID, bake_irradiance: bool, size: Vector2i) → Image`

Генерирует и возвращает [Image](type-Image.md), содержащий карту сияния для указанного `environment` RID неба. Это поддерживает встроенный материал неба и пользовательские шейдеры неба. Если `bake_irradiance` имеет значение `true`, карта сияния сохраняется вместо карты сияния. Карта сияния используется для рендеринга отражённого света, а карта сияния используется для рендеринга окружающего света. Рекомендуется ознакомиться также с `sky_bake_panorama`.
**Примечание:** Изображение сохраняется в линейном цветовом пространстве без выполнения тональной компрессии, что означает, что оно будет выглядеть слишком темным при просмотре напрямую в редакторе изображений.
**Примечание:** `size` должен иметь соотношение сторон 2:1, чтобы сгенерированная панорама имела квадратные пиксели. Для карт сияния нет смысла использовать высоту больше, чем `Sky.radiance_size`, так как это не увеличит детализацию. Карты освещённости содержат только низкочастотные данные, поэтому обычно нет смысла выходить за пределы размера 128×64 пикселей при сохранении карты освещённости.

<a id="entry-d352ccd8ff6bfe"></a>

### `environment_create() → RID`

Создает среду и добавляет ее в RenderingServer. Доступ к ней можно получить с помощью возвращаемого RID. Этот RID будет использоваться во всех функциях `environment_*` RenderingServer.
После завершения работы с RID вам нужно будет освободить RID с помощью метода `free_rid` RenderingServer.
**Примечание:** Эквивалентный ресурс — [Environment](type-Environment.md).

<a id="entry-10aeb4e6418343"></a>

### `environment_glow_set_use_bicubic_upscale(enable: bool) → void`

Если `enable` имеет значение `true`, включается бикубический upscaling для свечения, что улучшает качество за счет производительности. Эквивалентно `ProjectSettings.rendering/environment/glow/upscale_mode`.
**Примечание:** Этот параметр эффективен только при использовании методов рендеринга Forward+ или Mobile, так как Compatibility использует другую реализацию свечения.

<a id="entry-18b31720e782f3"></a>

### `environment_set_adjustment(env: RID, enable: bool, brightness: float, contrast: float, saturation: float, use_1d_color_correction: bool, color_correction: RID) → void`

Устанавливает значения, которые будут использоваться с эффектом постобработки "adjustments". Подробнее см. [Environment](type-Environment.md).

<a id="entry-c3973822ba63a2"></a>

### `environment_set_ambient_light(env: RID, color: Color, ambient: int = 0, energy: float = 1.0, sky_contribution: float = 0.0, reflection_source: int = 0) → void`

Аргумент `ambient` · Перечисление `RenderingServer.EnvironmentAmbientSource`

Аргумент `reflection_source` · Перечисление `RenderingServer.EnvironmentReflectionSource`

Устанавливает значения, которые будут использоваться для рендеринга окружающего освещения. Подробнее см. в [Environment](type-Environment.md).

<a id="entry-625029b12fd393"></a>

### `environment_set_background(env: RID, bg: int) → void`

Аргумент `bg` · Перечисление `RenderingServer.EnvironmentBG`

Устанавливает фоновый режим среды. Эквивалентно `Environment.background_mode`.

<a id="entry-3597ffb269648e"></a>

### `environment_set_bg_color(env: RID, color: Color) → void`

Цвет, отображаемый для чистых областей сцены. Действует только при использовании режима фона `ENV_BG_COLOR`.

<a id="entry-8e34c11b1f6d7a"></a>

### `environment_set_bg_energy(env: RID, multiplier: float, exposure_value: float) → void`

Устанавливает интенсивность цвета фона.

<a id="entry-d8a55e11bfe0dc"></a>

### `environment_set_camera_id(env: RID, id: int) → void`

Устанавливает идентификатор камеры, который будет использоваться в качестве фона среды.

<a id="entry-0f3bbeeadc2fe9"></a>

### `environment_set_canvas_max_layer(env: RID, max_layer: int) → void`

Устанавливает максимальный слой, который будет использоваться при использовании режима фона Canvas.

<a id="entry-49e7473640d404"></a>

### `environment_set_fog(env: RID, enable: bool, light_color: Color, light_energy: float, sun_scatter: float, density: float, height: float, height_density: float, aerial_perspective: float, sky_affect: float, fog_mode: int = 0) → void`

Аргумент `fog_mode` · Перечисление `RenderingServer.EnvironmentFogMode`

Настраивает туман для указанного RID среды. См. свойства `fog_*` в [Environment](type-Environment.md) для получения дополнительной информации.

<a id="entry-c27dc15f673495"></a>

### `environment_set_fog_depth(env: RID, curve: float, begin: float, end: float) → void`

Настраивает глубину тумана для указанного RID среды. Действует только тогда, когда режим тумана среды равен `ENV_FOG_MODE_DEPTH`. Для получения дополнительной информации см. свойства `fog_depth_*` в [Environment](type-Environment.md).

<a id="entry-7b699d11b5e257"></a>

### `environment_set_glow(env: RID, enable: bool, levels: PackedFloat32Array, intensity: float, strength: float, mix: float, bloom_threshold: float, blend_mode: int, hdr_bleed_threshold: float, hdr_bleed_scale: float, hdr_luminance_cap: float, glow_map_strength: float, glow_map: RID) → void`

Аргумент `blend_mode` · Перечисление `RenderingServer.EnvironmentGlowBlendMode`

Настраивает свечение для указанного RID среды. См. свойства `glow_*` в [Environment](type-Environment.md) для получения дополнительной информации.

<a id="entry-adc66a2ce05ef3"></a>

### `environment_set_sdfgi(env: RID, enable: bool, cascades: int, min_cell_size: float, y_scale: int, use_occlusion: bool, bounce_feedback: float, read_sky: bool, energy: float, normal_bias: float, probe_bias: float) → void`

Аргумент `y_scale` · Перечисление `RenderingServer.EnvironmentSDFGIYScale`

Настраивает глобальное освещение поля расстояний со знаком для указанного RID окружения. Для получения дополнительной информации см. свойства `sdfgi_*` в [Environment](type-Environment.md).

<a id="entry-e716db7f841267"></a>

### `environment_set_sdfgi_frames_to_converge(frames: int) → void`

Аргумент `frames` · Перечисление `RenderingServer.EnvironmentSDFGIFramesToConverge`

Устанавливает количество кадров, используемых для сходящегося знакового поля расстояний глобального освещения. Эквивалентно `ProjectSettings.rendering/global_illumination/sdfgi/frames_to_converge`.

<a id="entry-484ca84452d305"></a>

### `environment_set_sdfgi_frames_to_update_light(frames: int) → void`

Аргумент `frames` · Перечисление `RenderingServer.EnvironmentSDFGIFramesToUpdateLight`

Устанавливает скорость обновления для непрямого освещения динамических источников света при вычислении глобального освещения поля расстояний со знаком. Эквивалентно `ProjectSettings.rendering/global_illumination/sdfgi/frames_to_update_lights`.

<a id="entry-2d215c760b5bd6"></a>

### `environment_set_sdfgi_ray_count(ray_count: int) → void`

Аргумент `ray_count` · Перечисление `RenderingServer.EnvironmentSDFGIRayCount`

Устанавливает количество лучей, которые нужно отбросить за кадр при вычислении глобального освещения поля расстояний со знаком. Эквивалентно `ProjectSettings.rendering/global_illumination/sdfgi/probe_ray_count`.

<a id="entry-39498d66d453dd"></a>

### `environment_set_sky(env: RID, sky: RID) → void`

Устанавливает [Sky](type-Sky.md) для использования в качестве фона окружающей среды при использовании неба *BGMode*. Эквивалентно `Environment.sky`.

<a id="entry-ff5dff10a51cd7"></a>

### `environment_set_sky_custom_fov(env: RID, scale: float) → void`

Устанавливает пользовательское поле зрения для фона [Sky](type-Sky.md). Эквивалентно `Environment.sky_custom_fov`.

<a id="entry-829c31f95793f4"></a>

### `environment_set_sky_orientation(env: RID, orientation: Basis) → void`

Устанавливает вращение фона [Sky](type-Sky.md), выраженное как [Basis](type-Basis.md). Эквивалентно `Environment.sky_rotation`, где вектор вращения используется для построения [Basis](type-Basis.md).

<a id="entry-d8545d6d9e0d74"></a>

### `environment_set_ssao(env: RID, enable: bool, radius: float, intensity: float, power: float, detail: float, horizon: float, sharpness: float, light_affect: float, ao_channel_affect: float) → void`

Устанавливает переменные, которые будут использоваться с эффектом постобработки экранного пространства окружающего света (SSAO). Подробнее см. [Environment](type-Environment.md).

<a id="entry-66dcb6b229e7f2"></a>

### `environment_set_ssao_quality(quality: int, half_size: bool, adaptive_target: float, blur_passes: int, fadeout_from: float, fadeout_to: float) → void`

Аргумент `quality` · Перечисление `RenderingServer.EnvironmentSSAOQuality`

Устанавливает уровень качества эффекта постобработки экранного пространства Ambient Occlusion (SSAO). Подробнее см. [Environment](type-Environment.md).

<a id="entry-c520ad41620747"></a>

### `environment_set_ssil_quality(quality: int, half_size: bool, adaptive_target: float, blur_passes: int, fadeout_from: float, fadeout_to: float) → void`

Аргумент `quality` · Перечисление `RenderingServer.EnvironmentSSILQuality`

Устанавливает уровень качества эффекта постобработки непрямого освещения экранного пространства (SSIL). Подробнее см. в разделе [Environment](type-Environment.md).

<a id="entry-47e5edacb748c7"></a>

### `environment_set_ssr(env: RID, enable: bool, max_steps: int, fade_in: float, fade_out: float, depth_tolerance: float) → void`

Устанавливает переменные, которые будут использоваться с эффектом постобработки screen-space reflections (SSR). Подробнее см. [Environment](type-Environment.md).

<a id="entry-39b7c4fe7de720"></a>

### `environment_set_ssr_half_size(half_size: bool) → void`

Определяет, будут ли отражения в экранном пространстве отображаться в полном или половинном размере. Отображение в половинном размере происходит быстрее, но может выглядеть пикселизированным или вызывать мерцание.

<a id="entry-bce0514fceb1b1"></a>

### `environment_set_ssr_roughness_quality(quality: int) → void`

Аргумент `quality` · Перечисление `RenderingServer.EnvironmentSSRRoughnessQuality`

Устаревшая операция. В реализации Forward+ релиза 4.7.2 записывает однократное предупреждение и оставляет состояние рендерера прежним.

**deprecated** Эта опция больше не работает.

<a id="entry-2279bf1195ff09"></a>

### `environment_set_tonemap(env: RID, tone_mapper: int, exposure: float, white: float) → void`

Аргумент `tone_mapper` · Перечисление `RenderingServer.EnvironmentToneMapper`

Устанавливает переменные, которые будут использоваться с эффектом постобработки "tonemap". Подробнее см. [Environment](type-Environment.md).

<a id="entry-7434e06149ed0f"></a>

### `environment_set_tonemap_agx_contrast(env: RID, agx_contrast: float) → void`

Более подробную информацию см. в `Environment.tonemap_agx_contrast`.

<a id="entry-22a3c4661b0a8d"></a>

### `environment_set_volumetric_fog(env: RID, enable: bool, density: float, albedo: Color, emission: Color, emission_energy: float, anisotropy: float, length: float, detail_spread: float, gi_inject: float, temporal_reprojection: bool, temporal_reprojection_amount: float, ambient_inject: float, sky_affect: float) → void`

Устанавливает переменные, которые будут использоваться с эффектом постобработки объемного тумана. Подробнее см. [Environment](type-Environment.md).

<a id="entry-92c3e68bcd8695"></a>

### `environment_set_volumetric_fog_filter_active(active: bool) → void`

Позволяет фильтровать объемный буфер рассеивания тумана. Это приводит к гораздо более гладким объемам с очень небольшим количеством артефактов недостаточной выборки.

<a id="entry-9f066190420f2f"></a>

### `environment_set_volumetric_fog_volume_size(size: int, depth: int) → void`

Устанавливает разрешение буфера froxel объемного тумана. `size` изменяется в зависимости от соотношения сторон экрана и затем используется для установки ширины и высоты буфера. В то время как `depth` напрямую используется для установки глубины буфера.

<a id="entry-1e35b293821a41"></a>

### `fog_volume_create() → RID`

Создает новый объем тумана и добавляет его в RenderingServer. К нему можно получить доступ с помощью возвращаемого RID. Этот RID будет использоваться во всех функциях `fog_volume_*` RenderingServer.
После завершения работы с RID вам нужно будет освободить RID с помощью метода `free_rid` RenderingServer.
**Примечание:** Эквивалентный узел — [FogVolume](type-FogVolume.md).

<a id="entry-752c2e47e49cea"></a>

### `fog_volume_set_material(fog_volume: RID, material: RID) → void`

Устанавливает [Material](type-Material.md) объема тумана. Может быть [FogMaterial](type-FogMaterial.md) или пользовательским [ShaderMaterial](type-ShaderMaterial.md).

<a id="entry-99b6ff4999383d"></a>

### `fog_volume_set_shape(fog_volume: RID, shape: int) → void`

Аргумент `shape` · Перечисление `RenderingServer.FogVolumeShape`

Устанавливает форму объема тумана на `RenderingServer.FOG_VOLUME_SHAPE_ELLIPSOID`, `RenderingServer.FOG_VOLUME_SHAPE_CONE`, `RenderingServer.FOG_VOLUME_SHAPE_CYLINDER`, `RenderingServer.FOG_VOLUME_SHAPE_BOX` или `RenderingServer.FOG_VOLUME_SHAPE_WORLD`.

<a id="entry-7ba8ce036adb6d"></a>

### `fog_volume_set_size(fog_volume: RID, size: Vector3) → void`

Устанавливает размер объема тумана, когда форма имеет значение `RenderingServer.FOG_VOLUME_SHAPE_ELLIPSOID`, `RenderingServer.FOG_VOLUME_SHAPE_CONE`, `RenderingServer.FOG_VOLUME_SHAPE_CYLINDER` или `RenderingServer.FOG_VOLUME_SHAPE_BOX`.

<a id="entry-a110ee982b1fab"></a>

### `force_draw(swap_buffers: bool = true, frame_step: float = 0.0) → void`

Вызывает одновременную перерисовку всех вьюпортов. Должен вызываться из основного потока.

<a id="entry-510b7b4a826845"></a>

### `force_sync() → void`

Запускает синхронизацию между CPU и GPU, которая может потребоваться в определенных случаях. Вызывайте это только при необходимости, так как синхронизация CPU-GPU имеет эксплуатационные издержки.

<a id="entry-32a8063c42b8b4"></a>

### `free_rid(rid: RID) → void`

Пытается освободить объект в RenderingServer. Чтобы избежать утечек памяти, это следует вызывать после использования объекта, поскольку управление памятью не происходит автоматически при прямом использовании RenderingServer.

<a id="entry-047dab66756a3d"></a>

### `get_current_rendering_driver_name() → String`

[rendering_server.cpp, строка 2085](../source/servers/eb18ab7e893397.html#f50)

Модификаторы `const`

Возвращает имя текущего драйвера рендеринга. Это могут быть `vulkan`, `d3d12`, `metal`, `opengl3`, `opengl3_es` или `opengl3_angle`. См. также `get_current_rendering_method`.
Если `ProjectSettings.rendering/renderer/rendering_method` равен `forward_plus` или `mobile`, драйвер рендеринга определяется `ProjectSettings.rendering/rendering_device/driver`. 
Если `ProjectSettings.rendering/renderer/rendering_method` имеет значение `gl_compatibility`, драйвер рендеринга определяется параметром `ProjectSettings.rendering/gl_compatibility/driver`.
Драйвер рендеринга также определяется аргументом командной строки `--rendering-driver`, который переопределяет этот параметр проекта, или автоматическим резервным вариантом, применяемым в зависимости от оборудования.

<a id="entry-ee9bf408711135"></a>

### `get_current_rendering_method() → String`

[rendering_server.cpp, строка 2090](../source/servers/eb18ab7e893397.html#f51)

Модификаторы `const`

Возвращает имя текущего метода рендеринга. Это может быть `forward_plus`, `mobile` или `gl_compatibility`. См. также `get_current_rendering_driver_name`.
Метод рендеринга определяется `ProjectSettings.rendering/renderer/rendering_method`, аргументом командной строки `--rendering-method`, который переопределяет этот параметр проекта, или автоматическим резервным вариантом, который применяется в зависимости от оборудования.

<a id="entry-940f65d684b2c6"></a>

### `get_default_clear_color() → Color`

Возвращает цвет очистки по умолчанию, который используется, когда не выбран определенный цвет очистки. См. также `set_default_clear_color`.

<a id="entry-db1c4a2a28f09d"></a>

### `get_frame_setup_time_cpu() → float`

Модификаторы `const`

Возвращает время, необходимое для настройки рендеринга на ЦП в миллисекундах. Это значение является общим для всех вьюпортов и *не* требует, чтобы `viewport_set_measure_render_time` был включен на запрашиваемом вьюпорте. См. также `viewport_get_measured_render_time_cpu`.

<a id="entry-734f87837a8192"></a>

### `get_rendering_device() → RenderingDevice`

[rendering_server.cpp, строка 1884](../source/servers/eb18ab7e893397.html#f34)

Модификаторы `const`

Возвращает глобальный RenderingDevice.
**Примечание:** При использовании драйвера рендеринга OpenGL или при работе в режиме headless эта функция всегда возвращает `null`.

<a id="entry-dcdc3f3aaa36dd"></a>

### `get_rendering_info(info: int) → int`

Аргумент `info` · Перечисление `RenderingServer.RenderingInfo`

Возвращает статистику о движке рендеринга, которую можно использовать для профилирования производительности. См. также `viewport_get_render_info`, который возвращает информацию, специфичную для области просмотра.
**Примечание:** В настоящее время только 3D-рендеринг учитывается некоторыми из этих значений, такими как количество вызовов отрисовки.
**Примечание:** Информация о рендеринге недоступна, пока движок не отрисует хотя бы 2 кадра. Если информация о рендеринге недоступна, `get_rendering_info` возвращает `0`. Чтобы успешно вывести информацию о рендеринге в `_ready()`, используйте следующее:


```
func _ready():
	for _i in 2:
		await get_tree().process_frame

	print(RenderingServer.get_rendering_info(RENDERING_INFO_TOTAL_DRAW_CALLS_IN_FRAME))
```

<a id="entry-15dc0381ab02e3"></a>

### `get_shader_parameter_list(shader: RID) → Dictionary[]`

Модификаторы `const`

Возвращает параметры шейдера.

<a id="entry-650b72f7392801"></a>

### `get_test_cube() → RID`

Возвращает RID тестового куба. Эта сетка будет создана и возвращена при первом вызове `get_test_cube`, затем она будет кэширована для последующих вызовов. См. также `make_sphere_mesh`.

<a id="entry-68f6c69e3ba704"></a>

### `get_test_texture() → RID`

[rendering_server.cpp, строка 110](../source/servers/eb18ab7e893397.html#f7)

Возвращает RID текстуры 256×256 с тестовым узором на ней (в формате `Image.FORMAT_RGB8`). Эта текстура будет создана и возвращена при первом вызове `get_test_texture`, затем она будет кэширована для последующих вызовов. См. также `get_white_texture`.
**Пример:** Получите тестовую текстуру и примените ее к узлу [Sprite2D](type-Sprite2D.md):


```
var texture_rid = RenderingServer.get_test_texture()
var texture = ImageTexture.create_from_image(RenderingServer.texture_2d_get(texture_rid))
$Sprite2D.texture = texture
```

<a id="entry-b2889a95cfbe1e"></a>

### `get_video_adapter_api_version() → String`

Модификаторы `const`

Возвращает версию графического видеоадаптера *используемого в данный момент* (например, "1.2.189" для Vulkan, "3.3.0 NVIDIA 510.60.02" для OpenGL). Эта версия может отличаться от фактической последней версии, поддерживаемой оборудованием, так как Godot не всегда может запрашивать последнюю версию. См. также `OS.get_video_adapter_driver_info`.
**Примечание:** При запуске headless или server binary эта функция возвращает пустую строку.

<a id="entry-f75a1b0e669098"></a>

### `get_video_adapter_name() → String`

Модификаторы `const`

Возвращает имя видеоадаптера (например, "GeForce GTX 1080/PCIe/SSE2").
**Примечание:** При запуске headless или серверного двоичного файла эта функция возвращает пустую строку.
**Примечание:** На веб-платформе некоторые браузеры, такие как Firefox, могут сообщать другое, фиксированное имя графического процессора, например "GeForce GTX 980" (независимо от фактической модели графического процессора пользователя). Это делается для того, чтобы затруднить отпечатки пальцев.

<a id="entry-67a4f44c332b13"></a>

### `get_video_adapter_type() → int`

Модификаторы `const`

Перечисление результата `RenderingDevice.DeviceType`

Возвращает тип видеоадаптера. Поскольку выделенные графические карты определенного поколения *обычно* будут значительно быстрее интегрированных графических карт того же поколения, тип устройства можно использовать в качестве основы для автоматической регулировки графических настроек. Однако это не всегда так, поэтому обязательно предоставьте пользователям возможность вручную переопределять графические настройки.
**Примечание:** При использовании драйвера рендеринга OpenGL или при работе в режиме headless эта функция всегда возвращает `RenderingDevice.DEVICE_TYPE_OTHER`.

<a id="entry-435e920577930f"></a>

### `get_video_adapter_vendor() → String`

Модификаторы `const`

Возвращает поставщика видеоадаптера (например, «NVIDIA Corporation»).
**Примечание:** При запуске headless или серверного двоичного файла эта функция возвращает пустую строку.

<a id="entry-b24ce9e83df255"></a>

### `get_white_texture() → RID`

[rendering_server.cpp, строка 302](../source/servers/eb18ab7e893397.html#f13)

Возвращает идентификатор белой текстуры 4×4 (в формате `Image.FORMAT_RGB8`). Эта текстура будет создана и возвращена при первом вызове `get_white_texture`, затем она будет кэширована для последующих вызовов. См. также `get_test_texture`.
**Пример:** Получите белую текстуру и примените ее к узлу [Sprite2D](type-Sprite2D.md):


```
var texture_rid = RenderingServer.get_white_texture()
var texture = ImageTexture.create_from_image(RenderingServer.texture_2d_get(texture_rid))
$Sprite2D.texture = texture
```

<a id="entry-a1fc15846e6def"></a>

### `gi_set_use_half_resolution(half_resolution: bool) → void`

Если `half_resolution` равен `true`, рендеринг буферов [VoxelGI](type-VoxelGI.md) и SDFGI (`Environment.sdfgi_enabled`) с уменьшенным вдвое разрешением по каждой оси (например, 960×540 при размере области просмотра 1920×1080). Это значительно повышает производительность при включении VoxelGI или SDFGI за счет артефактов, которые могут быть видны на краях полигонов. Потеря качества становится менее заметной по мере увеличения разрешения области просмотра. Рендеринг [LightmapGI](type-LightmapGI.md) не зависит от этой настройки. Эквивалентно `ProjectSettings.rendering/global_illumination/gi/use_half_resolution`.

<a id="entry-d7f2b2ffcce493"></a>

### `global_shader_parameter_add(name: StringName, type: int, default_value: Variant) → void`

Аргумент `type` · Перечисление `RenderingServer.GlobalShaderParameterType`

Создает новый глобальный шейдер.
**Примечание:** Имена глобальных параметров шейдера чувствительны к регистру.

<a id="entry-bcb5b8619553ed"></a>

### `global_shader_parameter_get(name: StringName) → Variant`

Модификаторы `const`

Возвращает значение глобальной шейдерной формы, указанной `name`.
**Примечание:** `global_shader_parameter_get` имеет большое падение производительности, так как поток рендеринга должен синхронизироваться с вызывающим потоком, что медленно. Не используйте этот метод во время игры, чтобы избежать заиканий. Если вам нужно прочитать значения в скрипте после их установки, рассмотрите возможность создания автозагрузки, в которой вы будете хранить значения, которые вам нужно запросить, одновременно с установкой их в качестве глобальных параметров.

<a id="entry-455d0e4af67529"></a>

### `global_shader_parameter_get_list() → StringName[]`

Модификаторы `const`

Возвращает список имен глобальных униформ шейдеров.
**Примечание:** `global_shader_parameter_get` имеет большое падение производительности, так как поток рендеринга должен синхронизироваться с вызывающим потоком, что медленно. Не используйте этот метод во время игры, чтобы избежать заиканий. Если вам нужно прочитать значения в скрипте после их установки, рассмотрите возможность создания автозагрузки, в которой вы будете хранить значения, которые вам нужно запросить, одновременно с установкой их в качестве глобальных параметров.

<a id="entry-c08c86dd6b5e77"></a>

### `global_shader_parameter_get_type(name: StringName) → int`

Модификаторы `const`

Перечисление результата `RenderingServer.GlobalShaderParameterType`

Возвращает тип, связанный с глобальной шейдерной униформой, указанной `name`.
**Примечание:** `global_shader_parameter_get` имеет большое падение производительности, так как поток рендеринга должен синхронизироваться с вызывающим потоком, что медленно. Не используйте этот метод во время игры, чтобы избежать заиканий. Если вам нужно прочитать значения в скрипте после их установки, рассмотрите возможность создания автозагрузки, в которой вы будете хранить значения, которые вам нужно запросить, одновременно с установкой их в качестве глобальных параметров.

<a id="entry-0cff638205aa0b"></a>

### `global_shader_parameter_remove(name: StringName) → void`

Удаляет глобальную униформу шейдера, указанную `name`.

<a id="entry-3d71fb7ba44f4a"></a>

### `global_shader_parameter_set(name: StringName, value: Variant) → void`

Устанавливает глобальную униформу шейдера `name` на `value`.

<a id="entry-727e8d78bd141e"></a>

### `global_shader_parameter_set_override(name: StringName, value: Variant) → void`

Переопределяет глобальную униформу шейдера `name` на `value`. Эквивалентно узлу [ShaderGlobalsOverride](type-ShaderGlobalsOverride.md).

<a id="entry-c28c7ad47fce57"></a>

### `has_changed() → bool`

Модификаторы `const`

Возвращает `true`, если были внесены изменения в данные RenderingServer. В этом случае обычно вызывается `force_draw`.

<a id="entry-3dfd8c28d3a75b"></a>

### `has_feature(feature: int) → bool`

Модификаторы `const`

Аргумент `feature` · Перечисление `RenderingServer.Features`

Этот метод ничего не делает и всегда возвращает `false`.

**deprecated** Этот метод не использовался со времен Godot 3.0.

<a id="entry-4bc9edb98cd449"></a>

### `has_os_feature(feature: String) → bool`

Модификаторы `const`

Возвращает `true`, если ОС поддерживает определенную `feature`. Возможно, это `s3tc`, `etc` и `etc2`.

<a id="entry-58ab2687d8dcb6"></a>

### `instance_attach_object_instance_id(instance: RID, id: int) → void`

Прикрепляет уникальный идентификатор объекта к экземпляру. Идентификатор объекта должен быть прикреплен к экземпляру для правильного отбраковывания с помощью `instances_cull_aabb`, `instances_cull_convex` и `instances_cull_ray`.

<a id="entry-c70efeb294695a"></a>

### `instance_attach_skeleton(instance: RID, skeleton: RID) → void`

Прикрепляет скелет к экземпляру. Удаляет предыдущий скелет из экземпляра.

<a id="entry-f3b025a28de7b8"></a>

### `instance_create() → RID`

Создает визуальный экземпляр и добавляет его в RenderingServer. К нему можно получить доступ с помощью возвращаемого RID. Этот RID будет использоваться во всех функциях RenderingServer `instance_*`.
После завершения работы с RID вам нужно будет освободить RID с помощью метода RenderingServer `free_rid`.
Экземпляр — это способ размещения 3D-объекта в сценарии. Такие объекты, как частицы, сетки, отражающие зонды и декали, должны быть связаны с экземпляром, чтобы быть видимыми в сценарии с помощью `instance_set_base`.
**Примечание:** Эквивалентный узел — [VisualInstance3D](type-VisualInstance3D.md).

<a id="entry-d5952dee7bba03"></a>

### `instance_create2(base: RID, scenario: RID) → RID`

[rendering_server.cpp, строка 3624](../source/servers/eb18ab7e893397.html#f61)

Создает визуальный экземпляр, добавляет его в RenderingServer и задает как базу, так и сценарий. Доступ к нему можно получить с помощью возвращаемого RID. Этот RID будет использоваться во всех функциях `instance_*` RenderingServer.
После завершения работы с RID вам нужно будет освободить RID с помощью метода `free_rid` RenderingServer. Это сокращение для использования `instance_create` и установки базы и сценария вручную.

<a id="entry-e41608b1390f51"></a>

### `instance_geometry_get_shader_parameter(instance: RID, parameter: StringName) → Variant`

Модификаторы `const`

Возвращает значение шейдерной формы для каждого экземпляра из указанного экземпляра 3D-геометрии. Эквивалентно `GeometryInstance3D.get_instance_shader_parameter`.
**Примечание:** Имена параметров шейдера для каждого экземпляра чувствительны к регистру.

<a id="entry-db05c00fa4b2cd"></a>

### `instance_geometry_get_shader_parameter_default_value(instance: RID, parameter: StringName) → Variant`

Модификаторы `const`

Возвращает значение по умолчанию для шейдера-единообразного экземпляра из указанного экземпляра 3D-геометрии. Эквивалентно `GeometryInstance3D.get_instance_shader_parameter`.

<a id="entry-53a9a9df0b6337"></a>

### `instance_geometry_get_shader_parameter_list(instance: RID) → Dictionary[]`

Модификаторы `const`

Возвращает словарь имен униформ шейдера для каждого экземпляра униформ шейдера для каждого экземпляра из указанного экземпляра 3D-геометрии. Возвращаемый словарь находится в формате PropertyInfo с ключами `name`, `class_name`, `type`, `hint`, `hint_string` и `usage`. Эквивалентно `GeometryInstance3D.get_instance_shader_parameter`.

<a id="entry-0eee2548fb6d10"></a>

### `instance_geometry_set_cast_shadows_setting(instance: RID, shadow_casting_setting: int) → void`

Аргумент `shadow_casting_setting` · Перечисление `RenderingServer.ShadowCastingSetting`

Устанавливает настройку отбрасывания тени. Эквивалентно `GeometryInstance3D.cast_shadow`.

<a id="entry-41303109ec11fd"></a>

### `instance_geometry_set_flag(instance: RID, flag: int, enabled: bool) → void`

Аргумент `flag` · Перечисление `RenderingServer.InstanceFlags`

Устанавливает `flag` для заданного `instance` на `enabled`.

<a id="entry-8a6900b456af91"></a>

### `instance_geometry_set_lightmap(instance: RID, lightmap: RID, lightmap_uv_scale: Rect2, lightmap_slice: int) → void`

Устанавливает экземпляр карты освещения GI для использования с указанным экземпляром 3D-геометрии. Масштаб UV карты освещения для указанного экземпляра (эквивалент `GeometryInstance3D.gi_lightmap_scale`) и срез атласа карты освещения также должны быть указаны.

<a id="entry-53bceed7aa0f20"></a>

### `instance_geometry_set_lod_bias(instance: RID, lod_bias: float) → void`

Устанавливает уровень смещения детализации, используемый при рендеринге указанного экземпляра 3D-геометрии. Более высокие значения приводят к более высокой детализации с большего расстояния. Эквивалентно `GeometryInstance3D.lod_bias`.

<a id="entry-5d9c7b6e51a8d2"></a>

### `instance_geometry_set_material_overlay(instance: RID, material: RID) → void`

Устанавливает материал, который будет визуализироваться для всех поверхностей поверх активных материалов для сетки, связанной с этим экземпляром. Эквивалентно `GeometryInstance3D.material_overlay`.

<a id="entry-f8b33b755dc7d0"></a>

### `instance_geometry_set_material_override(instance: RID, material: RID) → void`

Устанавливает материал, который переопределит материал для всех поверхностей сетки, связанной с этим экземпляром. Эквивалентно `GeometryInstance3D.material_override`.

<a id="entry-83329fa66581e2"></a>

### `instance_geometry_set_shader_parameter(instance: RID, parameter: StringName, value: Variant) → void`

Устанавливает униформу шейдера для каждого экземпляра на указанном экземпляре 3D-геометрии. Эквивалентно [methodGeometryInstance3D.set_instance_shader_parameter].

<a id="entry-0ba8173f0dfe81"></a>

### `instance_geometry_set_transparency(instance: RID, transparency: float) → void`

Устанавливает прозрачность для данного экземпляра геометрии. Эквивалентно `GeometryInstance3D.transparency`.
Прозрачность `0.0` полностью непрозрачна, а `1.0` полностью прозрачна. Значения больше `0.0` (исключительно) заставят материалы геометрии проходить через прозрачный конвейер, который медленнее визуализируется и может вызывать проблемы с визуализацией из-за неправильной сортировки прозрачности. Однако, в отличие от использования прозрачного материала, установка `transparent` на значение больше `0.0` (исключительно) *не* отключит визуализацию теней.
В пространственных шейдерах `1.0 - transparent` устанавливается как значение по умолчанию встроенного `ALPHA`. 
**Примечание:** `transparency` ограничен значениями между `0.0` и `1.0`, поэтому это свойство нельзя использовать для того, чтобы сделать прозрачные материалы более непрозрачными, чем они есть изначально.

<a id="entry-800e3f4889928a"></a>

### `instance_geometry_set_visibility_range(instance: RID, min: float, max: float, min_margin: float, max_margin: float, fade_mode: int) → void`

Аргумент `fade_mode` · Перечисление `RenderingServer.VisibilityRangeFadeMode`

Устанавливает значения диапазона видимости для данного экземпляра геометрии. Эквивалентно `GeometryInstance3D.visibility_range_begin` и связанным свойствам.

<a id="entry-91b97114d27ec3"></a>

### `instance_set_base(instance: RID, base: RID) → void`

Устанавливает базу экземпляра. Базой может быть любой из 3D-объектов, созданных в RenderingServer, который может быть отображен. Например, любой из типов освещения, сетка, мультисетка, система частиц, зонд отражения, декаль, карта освещения, воксельное GI и уведомители видимости — все это типы, которые можно задать в качестве базы экземпляра для отображения в сценарии.

<a id="entry-f97b37e02f40f2"></a>

### `instance_set_blend_shape_weight(instance: RID, shape: int, weight: float) → void`

Устанавливает вес для заданной формы смешивания, связанной с этим экземпляром.

<a id="entry-23366ecbe8b605"></a>

### `instance_set_custom_aabb(instance: RID, aabb: AABB) → void`

Устанавливает пользовательский AABB для использования при отбраковке объектов из усеченной пирамиды видимости. Эквивалентно настройке `GeometryInstance3D.custom_aabb`.

<a id="entry-9fe973006ebc8a"></a>

### `instance_set_extra_visibility_margin(instance: RID, margin: float) → void`

Устанавливает поле для увеличения размера AABB при отбраковке объектов из усеченной пирамиды видимости. Это позволяет избежать отбраковки объектов, которые выходят за пределы усеченной пирамиды видимости. Эквивалентно `GeometryInstance3D.extra_cull_margin`.

<a id="entry-75e64fed799f65"></a>

### `instance_set_ignore_culling(instance: RID, enabled: bool) → void`

Если `true`, то игнорируется вся отсечка для указанного экземпляра 3D-геометрии, включая отсечку по пирамиде видимости, отсечку по окклюзии и отсечку по слою. Это не то же самое, что `GeometryInstance3D.ignore_occlusion_culling`, который игнорирует только отсечку по окклюзии, но оставляет отсечку по пирамиде видимости и по слою без изменений.

<a id="entry-69e08e0cf2815b"></a>

### `instance_set_layer_mask(instance: RID, mask: int) → void`

Устанавливает слои рендеринга, на которых будет отрисован этот экземпляр. Эквивалентно `VisualInstance3D.layers`.

<a id="entry-434641c055eefd"></a>

### `instance_set_pivot_data(instance: RID, sorting_offset: float, use_aabb_center: bool) → void`

Устанавливает смещение сортировки и переключается между использованием ограничивающей рамки или начала координат экземпляра для сортировки по глубине.

<a id="entry-b6f83b082660cf"></a>

### `instance_set_scenario(instance: RID, scenario: RID) → void`

Задает сценарий, в котором находится экземпляр. Сценарий — это трехмерный мир, в котором будут отображаться объекты.

<a id="entry-f8dae48d99cc6f"></a>

### `instance_set_surface_override_material(instance: RID, surface: int, material: RID) → void`

Устанавливает переопределяющий материал определенной поверхности. Эквивалентно `MeshInstance3D.set_surface_override_material`.

<a id="entry-4832b7b04b2eea"></a>

### `instance_set_transform(instance: RID, transform: Transform3D) → void`

Устанавливает преобразование мирового пространства экземпляра. Эквивалентно `Node3D.global_transform`.

<a id="entry-dcf69adcf00ad6"></a>

### `instance_set_visibility_parent(instance: RID, parent: RID) → void`

Устанавливает родительский элемент видимости для данного экземпляра. Эквивалентно `Node3D.visibility_parent`.

<a id="entry-4c9f5e867da94d"></a>

### `instance_set_visible(instance: RID, visible: bool) → void`

Устанавливает, будет ли экземпляр отрисован или нет. Эквивалентно `Node3D.visible`.

<a id="entry-b9888c354c3676"></a>

### `instance_teleport(instance: RID) → void`

Сбрасывает векторы движения и другие интерполируемые значения. Используйте этот метод *после* телепортации меша из одной позиции в другую, чтобы избежать артефактов размытия в движении (ghosting).

<a id="entry-c9db4c78f2d9d9"></a>

### `instances_cull_aabb(aabb: AABB, scenario: RID = RID()) → PackedInt64Array`

Модификаторы `const`

Возвращает массив идентификаторов объектов, пересекающихся с предоставленным AABB. Рассматриваются только 3D-узлы, которые наследуются от [VisualInstance3D](type-VisualInstance3D.md), например [MeshInstance3D](type-MeshInstance3D.md) или [DirectionalLight3D](type-DirectionalLight3D.md). Используйте `@GlobalScope.instance_from_id` для получения фактических узлов. Необходимо предоставить RID сценария, который доступен в [World3D](type-World3D.md), который вы хотите запросить. Это принудительно обновит все ресурсы, поставленные в очередь на обновление.
**Предупреждение:** Эта функция в первую очередь предназначена для использования в редакторе. Для внутриигровых случаев использования предпочитайте физическое столкновение.

<a id="entry-df478bfff7f643"></a>

### `instances_cull_convex(convex: Plane[], scenario: RID = RID()) → PackedInt64Array`

Модификаторы `const`

Возвращает массив идентификаторов объектов, пересекающихся с предоставленной выпуклой формой. Рассматриваются только 3D-узлы, которые наследуются от [VisualInstance3D](type-VisualInstance3D.md), такие как [MeshInstance3D](type-MeshInstance3D.md) или [DirectionalLight3D](type-DirectionalLight3D.md). Используйте `@GlobalScope.instance_from_id` для получения фактических узлов. Необходимо предоставить RID сценария, который доступен в [World3D](type-World3D.md), который вы хотите запросить. Это принудительно обновит все ресурсы, поставленные в очередь на обновление.
**Предупреждение:** Эта функция в первую очередь предназначена для использования в редакторе. Для внутриигровых случаев использования предпочитайте физическое столкновение.

<a id="entry-36023f366397d6"></a>

### `instances_cull_ray(from: Vector3, to: Vector3, scenario: RID = RID()) → PackedInt64Array`

Модификаторы `const`

Возвращает массив идентификаторов объектов, пересекающихся с предоставленным 3D-лучом. Рассматриваются только 3D-узлы, которые наследуются от [VisualInstance3D](type-VisualInstance3D.md), например [MeshInstance3D](type-MeshInstance3D.md) или [DirectionalLight3D](type-DirectionalLight3D.md). Используйте `@GlobalScope.instance_from_id` для получения фактических узлов. Необходимо предоставить RID сценария, который доступен в [World3D](type-World3D.md), который вы хотите запросить. Это принудительно обновит все ресурсы, поставленные в очередь на обновление.
**Предупреждение:** Эта функция в первую очередь предназначена для использования в редакторе. Для внутриигровых случаев использования предпочитайте физическое столкновение.

<a id="entry-70f8db8fe30852"></a>

### `is_on_render_thread() → bool`

Возвращает `true`, если наш код в данный момент выполняется в потоке рендеринга.

<a id="entry-28deca70ed2734"></a>

### `light_area_set_normalize_energy(light: RID, enable: bool) → void`

Определяет, нормализуется ли (делится) энергия [AreaLight3D](type-AreaLight3D.md) на его площадь. Если установлено значение `true`, изменение размера не влияет на общую выходную энергию. Эквивалентно `AreaLight3D.area_normalize_energy`.

<a id="entry-490eb0551d097a"></a>

### `light_area_set_size(light: RID, size: Vector2) → void`

Устанавливает размеры (ширину и высоту) в метрах для этого площадного света. Эквивалентно `AreaLight3D.area_size`.

<a id="entry-a3885cd8829167"></a>

### `light_directional_set_blend_splits(light: RID, enable: bool) → void`

Если `true`, этот направленный свет будет смешиваться между разделениями карты теней, что приведет к более плавному переходу между ними. Эквивалентно `DirectionalLight3D.directional_shadow_blend_splits`.

<a id="entry-6bbcf93bc68b17"></a>

### `light_directional_set_shadow_mode(light: RID, mode: int) → void`

Аргумент `mode` · Перечисление `RenderingServer.LightDirectionalShadowMode`

Устанавливает режим тени для этого направленного света. Эквивалентно `DirectionalLight3D.directional_shadow_mode`.

<a id="entry-25828371f886ad"></a>

### `light_directional_set_sky_mode(light: RID, mode: int) → void`

Аргумент `mode` · Перечисление `RenderingServer.LightDirectionalSkyMode`

Если `true`, этот свет не будет использоваться ни для чего, кроме шейдеров неба. Используйте это для источников света, которые влияют на ваш шейдер неба, и которые вы хотите скрыть от влияния на остальную часть сцены. Например, вы можете захотеть включить это, когда солнце в вашем шейдере неба опускается за горизонт.

<a id="entry-f863cf425e58ff"></a>

### `light_omni_set_shadow_mode(light: RID, mode: int) → void`

Аргумент `mode` · Перечисление `RenderingServer.LightOmniShadowMode`

Устанавливает, использовать ли двойной параболоид или кубическую карту для карты теней. Двойной параболоид быстрее, но может страдать от артефактов. Эквивалентно `OmniLight3D.omni_shadow_mode`.

<a id="entry-460856fcc01d22"></a>

### `light_projectors_set_filter(filter: int) → void`

Аргумент `filter` · Перечисление `RenderingServer.LightProjectorFilter`

Устанавливает режим фильтра текстуры для использования при рендеринге проекторов света. Этот параметр является глобальным и не может быть установлен для каждого источника света.

<a id="entry-8bc76d5daaef43"></a>

### `light_set_bake_mode(light: RID, bake_mode: int) → void`

Аргумент `bake_mode` · Перечисление `RenderingServer.LightBakeMode`

Устанавливает режим запекания для указанного 3D-света. Эквивалентно `Light3D.light_bake_mode`.

<a id="entry-c7642bb34d2ed9"></a>

### `light_set_color(light: RID, color: Color) → void`

Устанавливает цвет света. Эквивалентно `Light3D.light_color`.

<a id="entry-7402c7b985291d"></a>

### `light_set_cull_mask(light: RID, mask: int) → void`

Устанавливает маску отбраковки для этого 3D-света. Свет влияет только на объекты в выбранных слоях. Эквивалентно `Light3D.light_cull_mask`.

<a id="entry-fe894d49e8268f"></a>

### `light_set_distance_fade(decal: RID, enabled: bool, begin: float, shadow: float, length: float) → void`

keywords `light_set_lod`

Устанавливает расстояние затухания для этого 3D-света. Это действует как форма уровня детализации (LOD) и может использоваться для улучшения производительности. Эквивалентно `Light3D.distance_fade_enabled`, `Light3D.distance_fade_begin`, `Light3D.distance_fade_shadow` и `Light3D.distance_fade_length`.

<a id="entry-1a3c839698f2c1"></a>

### `light_set_max_sdfgi_cascade(light: RID, cascade: int) → void`

Устанавливает максимальный каскад SDFGI, в котором визуализируется непрямое освещение 3D-света. Более высокие значения позволяют визуализировать свет в SDFGI дальше от камеры.

<a id="entry-bb54e3427e8495"></a>

### `light_set_negative(light: RID, enable: bool) → void`

Если `true`, 3D-свет будет вычитать свет вместо добавления света. Эквивалентно `Light3D.light_negative`.

<a id="entry-415a4ad9eab6ac"></a>

### `light_set_param(light: RID, param: int, value: float) → void`

Аргумент `param` · Перечисление `RenderingServer.LightParam`

Устанавливает указанный параметр 3D-освещения. Эквивалентно `Light3D.set_param`.

<a id="entry-dc2d211c009a01"></a>

### `light_set_projector(light: RID, texture: RID) → void`

keywords `light_set_cookie`

Устанавливает текстуру проектора для использования с указанным 3D-освещением. Эквивалентно `Light3D.light_projector`.

<a id="entry-a6783686db154c"></a>

### `light_set_reverse_cull_face_mode(light: RID, enabled: bool) → void`

Если `true`, то отменяется отбраковка задней поверхности сетки. Это может быть полезно, когда у вас есть плоская сетка, за которой находится свет. Если вам нужно отбросить тень на обе стороны сетки, настройте сетку на использование двухсторонних теней с помощью `instance_geometry_set_cast_shadows_setting`. Эквивалентно `Light3D.shadow_reverse_cull_face`.

<a id="entry-378f445175e2c6"></a>

### `light_set_shadow(light: RID, enabled: bool) → void`

Если `true`, свет будет отбрасывать тени. Эквивалентно `Light3D.shadow_enabled`.

<a id="entry-bb08648bdf6d47"></a>

### `light_set_shadow_caster_mask(light: RID, mask: int) → void`

Устанавливает маску отбрасывателя тени для этого 3D-света. Тени будут отбрасываться только с использованием объектов в выбранных слоях. Эквивалентно `Light3D.shadow_caster_mask`.

<a id="entry-f85d6fc838c64f"></a>

### `lightmap_create() → RID`

Создает новый экземпляр глобального освещения карты освещения и добавляет его в RenderingServer. Доступ к нему можно получить с помощью возвращаемого RID. Этот RID будет использоваться во всех функциях `lightmap_*` RenderingServer.
После завершения работы с RID вам нужно будет освободить RID с помощью метода `free_rid` RenderingServer.
**Примечание:** Эквивалентный узел — [LightmapGI](type-LightmapGI.md).

<a id="entry-6717563bf27d3f"></a>

### `lightmap_get_probe_capture_bsp_tree(lightmap: RID) → PackedInt32Array`

Модификаторы `const`

Возвращает данные BSP-дерева, используемые для ускорения поиска зондов. Данные BSP структурированы как последовательность из шести 32-битных значений со знаком на узел BSP в следующем порядке: `float plane_x`, `float plane_y`, `float plane_z`, `float plane_distance`, `int32_t over`, `int32_t under`. Пустой лист обозначается значением `-2147483648` (минимальное 32-битное целое со знаком). См. также `lightmap_set_probe_capture_data`.

<a id="entry-7291099c8bf1a4"></a>

### `lightmap_get_probe_capture_points(lightmap: RID) → PackedVector3Array`

Модификаторы `const`

Возвращает позиции *в локальном пространстве* каждой точки захвата зонда карты освещения. Имейте в виду, что экземпляр карты освещения может иметь ненулевое преобразование, которое повлияет на положение точек захвата зонда. См. также `lightmap_set_probe_capture_data`.

<a id="entry-7d61154aaed02b"></a>

### `lightmap_get_probe_capture_sh(lightmap: RID) → PackedColorArray`

Модификаторы `const`

Возвращает данные [сферических гармоник](https://en.wikipedia.org/wiki/Spherical_harmonics) L0, L1 и L2 для каждой точки захвата зонда карты освещения. Это задается как 9 значений [Color](type-Color.md) на зонд, что означает, что размер возвращаемых данных всегда в 9 раз больше количества точек зонда. См. также `lightmap_set_probe_capture_data`.

<a id="entry-74a27be6fc116d"></a>

### `lightmap_get_probe_capture_tetrahedra(lightmap: RID) → PackedInt32Array`

Модификаторы `const`

Возвращает данные тетраэдризации, используемые для интерполяции между точками захвата зонда карты освещения. Каждый тетраэдр задается как последовательность из 4 чисел, каждое из которых является индексом в массиве точек захвата зонда, возвращаемом `lightmap_get_probe_capture_points`. См. также `lightmap_set_probe_capture_data`.

<a id="entry-31e866ef3f8d9d"></a>

### `lightmap_set_baked_exposure_normalization(lightmap: RID, baked_exposure: float) → void`

Используется для информирования рендерера о том, какое значение нормализации экспозиции использовалось при запекании карты освещения. Это значение будет использоваться и модулироваться во время выполнения, чтобы гарантировать, что карта освещения поддерживает постоянный уровень экспозиции, даже если нормализация экспозиции по всей сцене изменяется во время выполнения. Для получения дополнительной информации см. `camera_attributes_set_exposure`.

<a id="entry-f5e28b666d2132"></a>

### `lightmap_set_probe_bounds(lightmap: RID, bounds: AABB) → void`

Устанавливает границы, в которых этот экземпляр карты освещения должен визуально влиять, как с точки зрения статического запекания карты освещения, так и глобального освещения на основе зондов.

<a id="entry-9c03ea68552372"></a>

### `lightmap_set_probe_capture_data(lightmap: RID, points: PackedVector3Array, point_sh: PackedColorArray, tetrahedra: PackedInt32Array, bsp_tree: PackedInt32Array) → void`

Устанавливает данные захвата зонда для данного экземпляра карты освещения. См. `lightmap_get_probe_capture_points`, `lightmap_get_probe_capture_sh`, `lightmap_get_probe_capture_tetrahedra` и `lightmap_get_probe_capture_bsp_tree` для ожидаемых форматов данных.

<a id="entry-e89de26e6caf57"></a>

### `lightmap_set_probe_capture_update_speed(speed: float) → void`

Независимая от частоты кадров скорость обновления при отображении динамического освещения объектов из [LightmapProbe](type-LightmapProbe.md). Более высокие значения ускоряют обновление динамического освещения объектов. Более высокие значения могут предотвратить отображение «устаревшего» непрямого освещения на быстро движущихся объектах за счет возможного мерцания при перемещении объекта из яркой области в затененную. См. также `ProjectSettings.rendering/lightmapping/probe_capture/update_speed`.

<a id="entry-05d533ffe39a92"></a>

### `lightmap_set_probe_interior(lightmap: RID, interior: bool) → void`

Устанавливает, следует ли считать экземпляр карты освещения внутренним (когда `interior` равен `true`). Если карта освещения помечена как внутренняя, окружающее освещение игнорируется при запекании карт освещения.

<a id="entry-b1fc47fa146e71"></a>

### `lightmap_set_textures(lightmap: RID, light: RID, uses_sh: bool) → void`

Установите текстуры на данном экземпляре GI `lightmap` в массив текстур, на который указывает RID `light`. Если текстура карты освещения была запечена с `LightmapGI.directional`, установленным на `true`, то `uses_sh` также должен быть `true`.

<a id="entry-deda275bcf3000"></a>

### `lightmaps_set_bicubic_filter(enable: bool) → void`

Переключает, следует ли использовать бикубический фильтр при выборке карт освещения. Это сглаживает их внешний вид за счет производительности.

<a id="entry-16f0ba36d5103e"></a>

### `make_sphere_mesh(latitudes: int, longitudes: int, radius: float) → RID`

[rendering_server.cpp, строка 245](../source/servers/eb18ab7e893397.html#f11)

Возвращает сетку сферы с заданным числом горизонтальных подразделений, вертикальных подразделений и радиусом. См. также `get_test_cube`.

<a id="entry-b96e75bdfc9cd2"></a>

### `material_create() → RID`

Создает пустой материал и добавляет его в RenderingServer. К нему можно получить доступ с помощью возвращаемого RID. Этот RID будет использоваться во всех функциях RenderingServer `material_*`.
После завершения работы с RID вам нужно будет освободить RID с помощью метода RenderingServer `free_rid`.
**Примечание:** Эквивалентный ресурс — [Material](type-Material.md).

<a id="entry-ea0aaf3ad6d4e9"></a>

### `material_get_param(material: RID, parameter: StringName) → Variant`

Модификаторы `const`

Возвращает значение определенного параметра материала.

<a id="entry-65a174b52575ac"></a>

### `material_set_next_pass(material: RID, next_material: RID) → void`

Устанавливает следующий материал объекта.

<a id="entry-7b107332b0a3cc"></a>

### `material_set_param(material: RID, parameter: StringName, value: Variant) → void`

Устанавливает параметр материала.

<a id="entry-f24bd27246ec50"></a>

### `material_set_render_priority(material: RID, priority: int) → void`

Устанавливает приоритет рендеринга материала.

<a id="entry-7ef81178bfd120"></a>

### `material_set_shader(shader_material: RID, shader: RID) → void`

Устанавливает шейдер материала шейдера.

<a id="entry-5e843fceb49ff5"></a>

### `material_set_use_debanding(enable: bool) → void`

При использовании рендерера Mobile метод `material_set_use_debanding` можно использовать для включения или отключения функции устранения полос в 3D-материалах ([BaseMaterial3D](type-BaseMaterial3D.md) и [ShaderMaterial](type-ShaderMaterial.md)).
Метод `material_set_use_debanding` не оказывает никакого эффекта при использовании рендерера Compatibility или Forward+. В Forward+ вместо этого можно использовать устранение полос в [Viewport](type-Viewport.md).
См. также `ProjectSettings.rendering/anti_aliasing/quality/use_debanding` и `RenderingServer.viewport_set_use_debanding`.

<a id="entry-c48a6e60e38847"></a>

### `mesh_add_surface(mesh: RID, surface: Dictionary) → void`

Создает новую поверхность для данной `mesh`. Эквивалентно `mesh_add_surface_from_arrays`, но принимает один аргумент [Dictionary](type-Dictionary.md) вместо отдельных аргументов. Словарь должен иметь следующую структуру:


```
{
	# Обязательные:
    "primitive": RenderingServer.PrimitiveType,
    "format": RenderingServer.ArrayFormat,
    "vertex_data": PackedByteArray,
    "vertex_count": int,
    "aabb": AABB,

	# Необязательные:
	"attribute_data": PackedByteArray,
	"skin_data": PackedByteArray,
	"index_data": PackedByteArray,
	"index_count": int, # Обязательно, если указан `index_data`.
	"uv_scale": Vector4,
	"lods": [
		# Оба значения обязательны для каждого уровня LOD.
		{
			"edge_length": float,
			"index_data": PackedByteArray,
		},
	],
	"bone_aabbs": Array[AABB],
	"blend_shape_data": PackedByteArray,
	"material": Material,
}
```


См. также `mesh_get_surface`, которая возвращает данные в той же структуре, определенной выше.

<a id="entry-2328c5a0de56e0"></a>

### `mesh_add_surface_from_arrays(mesh: RID, primitive: int, arrays: Array, blend_shapes: Array = [], lods: Dictionary = {}, compress_format: int = 0) → void`

[rendering_server.cpp, строка 1395](../source/servers/eb18ab7e893397.html#f26)

Аргумент `primitive` · Перечисление `RenderingServer.PrimitiveType`

Аргумент `compress_format` · Перечисление `RenderingServer.ArrayFormat` · Битовая маска `true`

Создает новую поверхность для данной `mesh`. `mesh_get_surface_count` станет индексом поверхности для этой новой поверхности.
Поверхности создаются для рендеринга с использованием `primitive`, который может быть любым из значений, определенных в `Mesh.PrimitiveType`.
Аргумент `arrays` — это массив массивов. Каждый из элементов `Mesh.ARRAY_MAX` содержит массив с некоторыми данными сетки для этой поверхности, как описано соответствующим членом `Mesh.ArrayType`, или `null`, если он не используется поверхностью. Например, `arrays[0]` — это массив вершин. Этот первый подмассив вершин всегда обязателен; остальные необязательны. Добавление индексного массива переводит эту поверхность в «индексный режим», где вершины и другие массивы становятся источниками данных, а индексный массив определяет порядок вершин. Все подмассивы должны иметь ту же длину, что и массив вершин (или быть кратными длине массива вершин, когда несколько элементов подмассива соответствуют одной вершине), или быть пустыми, за исключением `Mesh.ARRAY_INDEX`, если он используется.
Аргумент `blend_shapes` — это массив данных вершин для каждой формы смешивания. Каждый элемент — это массив той же структуры, что и `arrays`, но `Mesh.ARRAY_VERTEX`, `Mesh.ARRAY_NORMAL` и `Mesh.ARRAY_TANGENT` устанавливаются тогда и только тогда, когда они установлены в `arrays`, а все остальные записи — `null`.
Аргумент `lods` — это словарь с ключами [float](type-float.md) и значениями [PackedInt32Array](type-PackedInt32Array.md). Каждая запись в словаре представляет уровень детализации поверхности, где значение — это массив `Mesh.ARRAY_INDEX`, используемый для уровня детализации, а ключ примерно пропорционален расстоянию, на котором используются характеристики детализации. То есть, увеличение ключа детализации также увеличивает расстояние, на котором объекты должны находиться от камеры, прежде чем будет использован детализация.
Аргумент `compress_format` представляет собой побитовое ИЛИ, при необходимости: одного значения `ArrayFormat`, сдвинутого влево на `ARRAY_FORMAT_CUSTOMn_SHIFT` для каждого используемого пользовательского канала, `ARRAY_FLAG_USE_DYNAMIC_UPDATE`, `ARRAY_FLAG_USE_8_BONE_WEIGHTS` или `ARRAY_FLAG_USES_EMPTY_VERTEX_ARRAY`.
См. `ArrayMesh.add_surface_from_arrays` и `ImporterMesh.add_surface` для более высокоуровневых эквивалентов этого метода.
**Примечание:** При использовании индексов рекомендуется использовать только точки, линии или треугольники.

<a id="entry-6bba9f8a392eb1"></a>

### `mesh_clear(mesh: RID) → void`

Удаляет все поверхности из сетки.

<a id="entry-7f3888f604440e"></a>

### `mesh_create() → RID`

Создает новую сетку и добавляет ее в RenderingServer. Доступ к ней можно получить с помощью возвращаемого RID. Этот RID будет использоваться во всех функциях RenderingServer `mesh_*`.
После завершения работы с RID вам нужно будет освободить RID с помощью метода RenderingServer `free_rid`.
Чтобы разместить в сцене, прикрепите эту сетку к экземпляру с помощью `instance_set_base`, используя возвращаемый RID.
**Примечание:** Эквивалентный ресурс — [Mesh](type-Mesh.md).

<a id="entry-e041793d7a6a13"></a>

### `mesh_create_from_surfaces(surfaces: Dictionary[], blend_shape_count: int = 0) → RID`

Создает новую сетку с предопределенными поверхностями и добавляет сетку в RenderingServer. К ней можно получить доступ с помощью возвращаемого RID. Этот RID будет использоваться во всех функциях RenderingServer `mesh_*`. Этот метод более эффективен для создания сеток с несколькими поверхностями по сравнению с созданием пустой сетки с помощью `mesh_create` и добавлением поверхностей по одной с помощью `mesh_add_surface`.
Каждый элемент в массиве `surfaces` должен соответствовать той же структуре, что описана в `mesh_add_surface`. Параметр `blend_shape_count` должен соответствовать данным форм смешивания, определенным во всех поверхностях.
После завершения работы с RID его необходимо освободить с помощью метода RenderingServer `free_rid`.
Чтобы разместить в сцене, прикрепите эту сетку к экземпляру с помощью `instance_set_base`, используя возвращаемый RID.
**Примечание:** Эквивалентный ресурс — [Mesh](type-Mesh.md).

<a id="entry-2f52cd1c8caddd"></a>

### `mesh_get_blend_shape_count(mesh: RID) → int`

Модификаторы `const`

Возвращает количество смешанных форм сетки.

<a id="entry-03f8e5b94a24b5"></a>

### `mesh_get_blend_shape_mode(mesh: RID) → int`

Модификаторы `const`

Перечисление результата `RenderingServer.BlendShapeMode`

Возвращает режим смешивания форм сетки.

<a id="entry-49f1a281116cdf"></a>

### `mesh_get_custom_aabb(mesh: RID) → AABB`

Модификаторы `const`

Возвращает пользовательский aabb сетки.

<a id="entry-741bcfd8fbe98b"></a>

### `mesh_get_surface(mesh: RID, surface: int) → Dictionary`

Возвращает полигональную сетку поверхности в виде словаря, имеющего одинаковую структуру, как описано в `mesh_add_surface`.

<a id="entry-2767c96808e6dd"></a>

### `mesh_get_surface_count(mesh: RID) → int`

Модификаторы `const`

Возвращает количество поверхностей сетки.

<a id="entry-84170fadeab798"></a>

### `mesh_set_blend_shape_mode(mesh: RID, mode: int) → void`

Аргумент `mode` · Перечисление `RenderingServer.BlendShapeMode`

Устанавливает режим смешивания форм сетки.

<a id="entry-ee01480df7d4aa"></a>

### `mesh_set_custom_aabb(mesh: RID, aabb: AABB) → void`

Устанавливает пользовательский aabb сетки.

<a id="entry-1df245543e3604"></a>

### `mesh_set_shadow_mesh(mesh: RID, shadow_mesh: RID) → void`

Устанавливает необязательную вторую сетку, которая может использоваться для рендеринга теней и предварительного прохода глубины. Может использоваться для повышения производительности путем предоставления сетки с объединенными вершинами и только данными о положении вершин (без нормалей, UV, цветов и т. д.).
**Примечание:** Эта сетка должна иметь точно такие же положения вершин, как и исходная сетка (включая LOD исходной сетки, если они есть). Если положения вершин отличаются, то сетка не будет отрисовываться правильно.

<a id="entry-5915bf39493e6d"></a>

### `mesh_surface_get_arrays(mesh: RID, surface: int) → Array`

[rendering_server.cpp, строка 1719](../source/servers/eb18ab7e893397.html#f28)

Модификаторы `const`

Возвращает массивы буферов поверхности сетки.

<a id="entry-b24c3caa207efd"></a>

### `mesh_surface_get_blend_shape_arrays(mesh: RID, surface: int) → Array[]`

[rendering_server.cpp, строка 1758](../source/servers/eb18ab7e893397.html#f30)

Модификаторы `const`

Возвращает массивы поверхности сетки для смешанных форм.

<a id="entry-aff61d4ff78fc0"></a>

### `mesh_surface_get_format_attribute_stride(format: int, vertex_count: int) → int`

[rendering_server.cpp, строка 1020](../source/servers/eb18ab7e893397.html#f21)

Модификаторы `const`

Аргумент `format` · Перечисление `RenderingServer.ArrayFormat` · Битовая маска `true`

Возвращает шаг буфера атрибутов для сетки с заданным `format`.

<a id="entry-8cb06d10e9ea9f"></a>

### `mesh_surface_get_format_index_stride(format: int, vertex_count: int) → int`

[rendering_server.cpp, строка 1042](../source/servers/eb18ab7e893397.html#f23)

Модификаторы `const`

Аргумент `format` · Перечисление `RenderingServer.ArrayFormat` · Битовая маска `true`

Возвращает шаг индексного буфера для сетки с заданным `format`.

<a id="entry-69c089b1fc46ed"></a>

### `mesh_surface_get_format_normal_tangent_stride(format: int, vertex_count: int) → int`

[rendering_server.cpp, строка 1009](../source/servers/eb18ab7e893397.html#f20)

Модификаторы `const`

Аргумент `format` · Перечисление `RenderingServer.ArrayFormat` · Битовая маска `true`

Возвращает шаг комбинированных нормалей и касательных для сетки с заданным `format`. Важно отметить, что, хотя нормали и касательные находятся в буфере вершин с вершинами, они только чередуются друг с другом и поэтому имеют шаг, отличный от позиций вершин.

<a id="entry-ea57ca675ccea8"></a>

### `mesh_surface_get_format_offset(format: int, vertex_count: int, array_index: int) → int`

[rendering_server.cpp, строка 986](../source/servers/eb18ab7e893397.html#f18)

Модификаторы `const`

Аргумент `format` · Перечисление `RenderingServer.ArrayFormat` · Битовая маска `true`

Возвращает смещение заданного атрибута на `array_index` в начале соответствующего буфера.

<a id="entry-0381b08d5040de"></a>

### `mesh_surface_get_format_skin_stride(format: int, vertex_count: int) → int`

[rendering_server.cpp, строка 1031](../source/servers/eb18ab7e893397.html#f22)

Модификаторы `const`

Аргумент `format` · Перечисление `RenderingServer.ArrayFormat` · Битовая маска `true`

Возвращает шаг буфера кожи для сетки с заданным `format`.

<a id="entry-70c344b529cee6"></a>

### `mesh_surface_get_format_vertex_stride(format: int, vertex_count: int) → int`

[rendering_server.cpp, строка 998](../source/servers/eb18ab7e893397.html#f19)

Модификаторы `const`

Аргумент `format` · Перечисление `RenderingServer.ArrayFormat` · Битовая маска `true`

Возвращает шаг позиций вершин для сетки с заданным `format`. Важно отметить, что позиции вершин сохраняются последовательно и не чередуются с другими атрибутами в буфере вершин (нормалями и касательными).

<a id="entry-31da7640cdb211"></a>

### `mesh_surface_get_material(mesh: RID, surface: int) → RID`

Модификаторы `const`

Возвращает материал поверхности сетки.

<a id="entry-53479ff00440b4"></a>

### `mesh_surface_remove(mesh: RID, surface: int) → void`

Удаляет поверхность с указанным индексом из сетки, сдвигая поверхности с более высоким индексом на одну единицу вниз.

<a id="entry-ee0ce2f6f270b4"></a>

### `mesh_surface_set_material(mesh: RID, surface: int, material: RID) → void`

Устанавливает материал поверхности сетки.

<a id="entry-c3f87d6810a6b1"></a>

### `mesh_surface_update_attribute_region(mesh: RID, surface: int, offset: int, data: PackedByteArray) → void`

Обновляет буфер атрибутов поверхности сетки с помощью заданных `data`. Ожидаемый размер данных на атрибут составляет 8 или 12 байт (4 байта на float, 2 float на [Vector2](type-Vector2.md) и 3 float на [Vector3](type-Vector3.md)) в зависимости от того, использует ли сетка вершины [Vector2](type-Vector2.md) или [Vector3](type-Vector3.md). Это значение можно определить с помощью `mesh_surface_get_format_attribute_stride`.
Начальная точка обновлений может быть изменена с помощью `offset`. Значение `offset` должно быть кратно 12 байтам в большинстве случаев для выравнивания по каждому атрибуту.
[PackedVector3Array](type-PackedVector3Array.md) позиций атрибутов может быть преобразован в [PackedByteArray](type-PackedByteArray.md) с помощью `PackedVector3Array.to_byte_array` для использования в `data`.

<a id="entry-f983d2865d347f"></a>

### `mesh_surface_update_index_region(mesh: RID, surface: int, offset: int, data: PackedByteArray) → void`

Обновляет индексный буфер поверхности меша переданными `data`. Ожидаемые данные — 16- или 32-битные беззнаковые целые числа, что можно определить с помощью `mesh_surface_get_format_index_stride`.

<a id="entry-5d2570280d2bcf"></a>

### `mesh_surface_update_skin_region(mesh: RID, surface: int, offset: int, data: PackedByteArray) → void`

Обновляет буфер скинов поверхности сетки с помощью заданных `data`. Ожидаемый размер данных на скин составляет 8 или 12 байт (4 байта на float, 2 float на [Vector2](type-Vector2.md) и 3 float на [Vector3](type-Vector3.md)) в зависимости от того, использует ли сетка вершины [Vector2](type-Vector2.md) или [Vector3](type-Vector3.md). Это значение можно определить с помощью `mesh_surface_get_format_skin_stride`.
Начальная точка обновлений может быть изменена с помощью `offset`. Значение `offset` должно быть кратно 12 байтам в большинстве случаев для выравнивания по каждому скину.
[PackedVector3Array](type-PackedVector3Array.md) позиций скинов может быть преобразован в [PackedByteArray](type-PackedByteArray.md) с помощью `PackedVector3Array.to_byte_array` для использования в `data`.

<a id="entry-d04fe7fb54b498"></a>

### `mesh_surface_update_vertex_region(mesh: RID, surface: int, offset: int, data: PackedByteArray) → void`

Обновляет буфер вершин поверхности сетки с помощью заданных `data`. Ожидаемый размер данных на вершину составляет 8 или 12 байт (4 байта на float, 2 float на [Vector2](type-Vector2.md) и 3 float на [Vector3](type-Vector3.md)) в зависимости от того, использует ли сетка вершины [Vector2](type-Vector2.md) или [Vector3](type-Vector3.md). Это значение можно определить с помощью `mesh_surface_get_format_vertex_stride`.
Начальная точка обновлений может быть изменена с помощью `offset`. Значение `offset` должно быть кратно 12 байтам в большинстве случаев для выравнивания по каждой вершине.
[PackedVector3Array](type-PackedVector3Array.md) позиций вершин может быть преобразован в [PackedByteArray](type-PackedByteArray.md) с помощью `PackedVector3Array.to_byte_array` для использования в `data`.

<a id="entry-8d9108b2aa6b4e"></a>

### `multimesh_allocate_data(multimesh: RID, instances: int, transform_format: int, color_format: bool = false, custom_data_format: bool = false, use_indirect: bool = false) → void`

Аргумент `transform_format` · Перечисление `RenderingServer.MultimeshTransformFormat`

Настраивает мультимеш с использованием указанных данных. Количество экземпляров задается `instances`. Формат преобразований экземпляров задается `transform_format`, который должен быть установлен в соответствии с тем, предназначен ли мультимеш для рендеринга в 2D или 3D. Если `color_format` равен `true`, каждый экземпляр будет иметь связанный цвет. Если `custom_data_format` равен `true`, каждый экземпляр будет иметь связанный вектор пользовательских данных. Если `use_indirect` равен `true`, для этого мультимеша будет создан буфер косвенных команд, позволяющий изменять количество экземпляров непосредственно на GPU. См. также `multimesh_get_command_buffer_rd_rid`.

<a id="entry-da8a09b963343a"></a>

### `multimesh_create() → RID`

Создает новую мультисетку на RenderingServer и возвращает дескриптор [RID](type-RID.md). Этот RID будет использоваться во всех функциях RenderingServer `multimesh_*`.
После завершения работы с RID вам нужно будет освободить RID с помощью метода `free_rid` RenderingServer.
Чтобы разместить в сцене, прикрепите эту мультисетку к экземпляру с помощью `instance_set_base`, используя возвращенный RID.
**Примечание:** Эквивалентный ресурс — [MultiMesh](type-MultiMesh.md).

<a id="entry-2278232e5ebfa0"></a>

### `multimesh_get_aabb(multimesh: RID) → AABB`

Модификаторы `const`

Вычисляет и возвращает выровненную по осям ограничивающую рамку, которая охватывает все экземпляры внутри мультисетки.

<a id="entry-54ec673509a75c"></a>

### `multimesh_get_buffer(multimesh: RID) → PackedFloat32Array`

Модификаторы `const`

Возвращает данные MultiMesh (например, преобразования экземпляров, цвета и т. д.). Подробности о возвращаемых данных см. в `multimesh_set_buffer`.
**Примечание:** Если буфер находится во внутреннем кэше движка, его придется извлечь из памяти GPU и, возможно, распаковать. Это означает, что `multimesh_get_buffer` — потенциально медленная операция, и ее следует избегать, когда это возможно.

<a id="entry-75accd7f84f2de"></a>

### `multimesh_get_buffer_rd_rid(multimesh: RID) → RID`

Модификаторы `const`

Возвращает дескриптор [RenderingDevice](type-RenderingDevice.md) [RID](type-RID.md) [MultiMesh](type-MultiMesh.md), который можно использовать как любой другой буфер на устройстве рендеринга.

<a id="entry-e1424246a973ed"></a>

### `multimesh_get_command_buffer_rd_rid(multimesh: RID) → RID`

Модификаторы `const`

Возвращает дескриптор [RenderingDevice](type-RenderingDevice.md) [RID](type-RID.md) буфера команд [MultiMesh](type-MultiMesh.md). Этот [RID](type-RID.md) действителен только в том случае, если `use_indirect` установлен в `true` при выделении данных через `multimesh_allocate_data`. Его можно использовать для прямого изменения количества экземпляров через буфер.
Структура данных зависит как от того, сколько поверхностей содержит сетка, так и от того, индексирована она или нет, в буфере есть 5 целых чисел, последнее из которых не используется, если сетка не индексирована.
Каждое из значений в буфере соответствует этим параметрам:


```
Индексированная:
  0 - indexCount;
  1 - instanceCount;
  2 - firstIndex;
  3 - vertexOffset;
  4 - firstInstance;
Неиндексированная:
  0 - vertexCount;
  1 - instanceCount;
  2 - firstVertex;
  3 - firstInstance;
  4 - unused;
```

<a id="entry-3fce83ffaef679"></a>

### `multimesh_get_custom_aabb(multimesh: RID) → AABB`

Модификаторы `const`

Возвращает пользовательский AABB, определенный для этого ресурса MultiMesh.

<a id="entry-b6f54799db4222"></a>

### `multimesh_get_instance_count(multimesh: RID) → int`

Модификаторы `const`

Возвращает количество экземпляров, выделенных для этой мультисетки.

<a id="entry-106573f388a657"></a>

### `multimesh_get_mesh(multimesh: RID) → RID`

Модификаторы `const`

Возвращает RID сетки, которая будет использоваться при рисовании этой мультисетки.

<a id="entry-c9100142835d8b"></a>

### `multimesh_get_visible_instances(multimesh: RID) → int`

Модификаторы `const`

Возвращает количество видимых экземпляров для этой мультисетки.

<a id="entry-3851e6ca3849e7"></a>

### `multimesh_instance_get_color(multimesh: RID, index: int) → Color`

Модификаторы `const`

Возвращает цвет, которым будет модулироваться указанный экземпляр.

<a id="entry-80cc6230c2ddc4"></a>

### `multimesh_instance_get_custom_data(multimesh: RID, index: int) → Color`

Модификаторы `const`

Возвращает пользовательские данные, связанные с указанным экземпляром.

<a id="entry-a21a05dd6c45cf"></a>

### `multimesh_instance_get_transform(multimesh: RID, index: int) → Transform3D`

Модификаторы `const`

Возвращает [Transform3D](type-Transform3D.md) указанного экземпляра.

<a id="entry-2bd2525ea1d8a0"></a>

### `multimesh_instance_get_transform_2d(multimesh: RID, index: int) → Transform2D`

Модификаторы `const`

Возвращает [Transform2D](type-Transform2D.md) указанного экземпляра. Для использования, когда мультисетка настроена на использование 2D-преобразований.

<a id="entry-f5d02fe5762d98"></a>

### `multimesh_instance_reset_physics_interpolation(multimesh: RID, index: int) → void`

Предотвращает интерполяцию физики для указанного экземпляра в течение текущего такта физики. 
Это полезно при перемещении экземпляра в новое место, чтобы обеспечить мгновенное изменение, а не интерполяцию из предыдущего места.

<a id="entry-ccfb624486c999"></a>

### `multimesh_instance_set_color(multimesh: RID, index: int, color: Color) → void`

Устанавливает цвет, которым будет модулироваться этот экземпляр. Эквивалентно `MultiMesh.set_instance_color`.

<a id="entry-81a4c456bc8737"></a>

### `multimesh_instance_set_custom_data(multimesh: RID, index: int, custom_data: Color) → void`

Устанавливает пользовательские данные для этого экземпляра. Пользовательские данные передаются как [Color](type-Color.md), но интерпретируются как `vec4` в шейдере. Эквивалентно `MultiMesh.set_instance_custom_data`.

<a id="entry-2b1afbbdcbfe5a"></a>

### `multimesh_instance_set_transform(multimesh: RID, index: int, transform: Transform3D) → void`

Устанавливает [Transform3D](type-Transform3D.md) для этого экземпляра. Эквивалентно `MultiMesh.set_instance_transform`.

<a id="entry-d391c4f6084b28"></a>

### `multimesh_instance_set_transform_2d(multimesh: RID, index: int, transform: Transform2D) → void`

Устанавливает [Transform2D](type-Transform2D.md) для этого экземпляра. Для использования, когда multimesh используется в 2D. Эквивалентно `MultiMesh.set_instance_transform_2d`.

<a id="entry-39181fb8ea75d9"></a>

### `multimesh_instances_reset_physics_interpolation(multimesh: RID) → void`

Предотвращает интерполяцию физических параметров для всех экземпляров во время текущего физического цикла.
Это полезно при перемещении всех экземпляров в новые места, чтобы обеспечить мгновенные изменения, а не интерполяцию от предыдущих местоположений.

<a id="entry-18496814d12da4"></a>

### `multimesh_set_buffer(multimesh: RID, buffer: PackedFloat32Array) → void`

Установите все данные, которые будут использоваться для рисования `multimesh` сразу в `buffer` (например, преобразования экземпляров и цвета). Размер `buffer` должен соответствовать количеству экземпляров, умноженному на размер данных для каждого экземпляра (который зависит от включенных полей MultiMesh). В противном случае выводится сообщение об ошибке и ничего не отображается. См. также `multimesh_get_buffer`.
Размер данных для каждого экземпляра и ожидаемый порядок данных:


```
2D:
  - Позиция: 8 floats (8 floats for Transform2D)
  - Позиция+ Vertex color: 12 floats (8 floats for Transform2D, 4 floats for Color)
  - Позиция+ Custom data: 12 floats (8 floats for Transform2D, 4 floats of custom data)
  - Позиция+ Vertex color + Custom data: 16 floats (8 floats for Transform2D, 4 floats for Color, 4 floats of custom data)
3D:
  - Позиция: 12 floats (12 floats for Transform3D)
  - Позиция+ Vertex color: 16 floats (12 floats for Transform3D, 4 floats for Color)
  - Позиция+ Custom data: 16 floats (12 floats for Transform3D, 4 floats of custom data)
  - Позиция+ Vertex color + Custom data: 20 floats (12 floats for Transform3D, 4 floats for Color, 4 floats of custom data)
```


Преобразования экземпляров выполняются в порядке приоритета строк. В частности:
-Для [Transform2D](type-Transform2D.md) порядок с плавающей точкой равен: `(x.x, y.x, padding_float, origin.x, x.y, y.y, padding_float, origin.y)`.
- Для [Transform2D](type-Transform2D.md) порядок с плавающей точкой равен: `(basis.x.x, basis.y.x, basis.z.x, origin.x, basis.x.y, basis.y.y, basis.z.y, origin.y, basis.x.z, basis.y.z, basis.z.z, origin.z)`.

<a id="entry-103f97b4ed5f91"></a>

### `multimesh_set_buffer_interpolated(multimesh: RID, buffer: PackedFloat32Array, buffer_previous: PackedFloat32Array) → void`

Альтернативная версия `multimesh_set_buffer` для использования с интерполяцией физики.
Принимает как массив текущих данных, так и массив данных для предыдущего тика физики.

<a id="entry-7183361ae2aa19"></a>

### `multimesh_set_custom_aabb(multimesh: RID, aabb: AABB) → void`

Устанавливает пользовательский AABB для этого ресурса MultiMesh.

<a id="entry-016a86fd9f8191"></a>

### `multimesh_set_mesh(multimesh: RID, mesh: RID) → void`

Устанавливает сетку, которая будет отрисована мультисеткой. Эквивалентно `MultiMesh.mesh`.

<a id="entry-317f8c0e2313c8"></a>

### `multimesh_set_physics_interpolated(multimesh: RID, interpolated: bool) → void`

Включает и выключает физическую интерполяцию для этого ресурса MultiMesh.

<a id="entry-f256c9a57b59e4"></a>

### `multimesh_set_physics_interpolation_quality(multimesh: RID, quality: int) → void`

Аргумент `quality` · Перечисление `RenderingServer.MultimeshPhysicsInterpolationQuality`

Устанавливает качество интерполяции физики для [MultiMesh](type-MultiMesh.md).
Значение `MULTIMESH_INTERP_QUALITY_FAST` дает быструю, но низкокачественную интерполяцию, значение `MULTIMESH_INTERP_QUALITY_HIGH` дает более медленную, но более качественную интерполяцию.

<a id="entry-017d085044d519"></a>

### `multimesh_set_visible_instances(multimesh: RID, visible: int) → void`

Устанавливает количество экземпляров, видимых в данный момент времени. Если -1, все выделенные экземпляры отрисовываются. Эквивалентно `MultiMesh.visible_instance_count`.

<a id="entry-a97c083506b4fa"></a>

### `occluder_create() → RID`

Создает экземпляр occluder и добавляет его в RenderingServer. К нему можно получить доступ с помощью возвращаемого RID. Этот RID будет использоваться во всех функциях `occluder_*` RenderingServer.
После завершения работы с RID вам нужно будет освободить RID с помощью метода `free_rid` RenderingServer.
**Примечание:** Эквивалентный ресурс — [Occluder3D](type-Occluder3D.md) (не путать с узлом [OccluderInstance3D](type-OccluderInstance3D.md)).

<a id="entry-7126a1ca9dcbd6"></a>

### `occluder_set_mesh(occluder: RID, vertices: PackedVector3Array, indices: PackedInt32Array) → void`

Устанавливает данные сетки для заданного RID окклюдера, который управляет формой отбраковки окклюзии, которая будет выполнена.

<a id="entry-2f34df41fb5c72"></a>

### `omni_light_create() → RID`

Создает новый источник света omni и добавляет его в RenderingServer. Доступ к нему можно получить с помощью возвращаемого RID. Этот RID можно использовать в большинстве функций RenderingServer `light_*`.
После завершения работы с RID вам нужно будет освободить RID с помощью метода RenderingServer `free_rid`.
Чтобы разместить в сцене, прикрепите этот источник света omni к экземпляру с помощью `instance_set_base`, используя возвращаемый RID.
**Примечание:** Эквивалентный узел — [OmniLight3D](type-OmniLight3D.md).

<a id="entry-907b8f66dfe81a"></a>

### `particles_collision_create() → RID`

Создает новое столкновение или аттрактор частиц 3D GPU и добавляет его в RenderingServer. Доступ к нему можно получить с помощью возвращаемого RID. Этот RID можно использовать в большинстве функций `particles_collision_*` RenderingServer.
**Примечание:** Эквивалентными узлами являются [GPUParticlesCollision3D](type-GPUParticlesCollision3D.md) и [GPUParticlesAttractor3D](type-GPUParticlesAttractor3D.md).

<a id="entry-0599ea1a5d0003"></a>

### `particles_collision_height_field_update(particles_collision: RID) → void`

Запрашивает обновление для 3D GPU частица высота столкновения поля. Это может быть автоматически вызвано 3D GPU частица высота столкновения поля в зависимости от его `GPUParticlesCollisionHeightField3D.update_mode`.

<a id="entry-58e13bec52bd6b"></a>

### `particles_collision_set_attractor_attenuation(particles_collision: RID, curve: float) → void`

Устанавливает затухание `curve` для аттрактора частиц 3D GPU, указанного в `particles_collision` RID. Используется только для аттракторов, а не коллайдеров. Эквивалентно `GPUParticlesAttractor3D.attenuation`.

<a id="entry-63fbbb40da5ca6"></a>

### `particles_collision_set_attractor_directionality(particles_collision: RID, amount: float) → void`

Устанавливает направленность `amount` для аттрактора 3D GPU-частиц, указанного в `particles_collision` RID. Используется только для аттракторов, а не для коллайдеров. Эквивалентно `GPUParticlesAttractor3D.directionality`.

<a id="entry-63f707bafb6e4e"></a>

### `particles_collision_set_attractor_strength(particles_collision: RID, strength: float) → void`

Устанавливает `strength` для аттрактора частиц 3D GPU, указанного в `particles_collision` RID. Используется только для аттракторов, а не для коллайдеров. Эквивалентно `GPUParticlesAttractor3D.strength`.

<a id="entry-76b4fb552af257"></a>

### `particles_collision_set_box_extents(particles_collision: RID, extents: Vector3) → void`

Устанавливает `extends` для столкновения частиц 3D GPU по `parts_collision` RID. Эквивалентно `GPUParticlesCollisionBox3D.size`, `GPUParticlesCollisionSDF3D.size`, `GPUParticlesCollisionHeightField3D.size`, `GPUParticlesAttractorBox3D.size` или `GPUParticlesAttractorVectorField3D.size` в зависимости от типа `parts_collision`.

<a id="entry-6027ef54c98994"></a>

### `particles_collision_set_collision_type(particles_collision: RID, type: int) → void`

Аргумент `type` · Перечисление `RenderingServer.ParticlesCollisionType`

Задает форму столкновения или аттрактора `type` для столкновения или аттрактора частиц 3D GPU, указанных в RID `particles_collision`.

<a id="entry-a866abe8627b0f"></a>

### `particles_collision_set_cull_mask(particles_collision: RID, mask: int) → void`

Устанавливает отбраковку `mask` для столкновения или аттрактора 3D-частиц GPU, указанных в `particles_collision` RID. Эквивалентно `GPUParticlesCollision3D.cull_mask` или `GPUParticlesAttractor3D.cull_mask` в зависимости от типа `particles_collision`.

<a id="entry-8dce2820e6aac5"></a>

### `particles_collision_set_field_texture(particles_collision: RID, texture: RID) → void`

Устанавливает поле расстояния со знаком `texture` для столкновения частиц 3D GPU, заданного RID `particles_collision`. Эквивалентно `GPUParticlesCollisionSDF3D.texture` или `GPUParticlesAttractorVectorField3D.texture` в зависимости от типа `particles_collision`.

<a id="entry-85776ad7c4148c"></a>

### `particles_collision_set_height_field_mask(particles_collision: RID, mask: int) → void`

Устанавливает поле высоты `mask` для столкновения поля высоты частиц 3D GPU, заданного RID `particles_collision`. Эквивалентно `GPUParticlesCollisionHeightField3D.heightfield_mask`.

<a id="entry-ad4f9057be346c"></a>

### `particles_collision_set_height_field_resolution(particles_collision: RID, resolution: int) → void`

Аргумент `resolution` · Перечисление `RenderingServer.ParticlesCollisionHeightfieldResolution`

Устанавливает карту высот `resolution` для столкновения полей высот 3D-частиц GPU, заданного RID `particles_collision`. Эквивалентно `GPUParticlesCollisionHeightField3D.resolution`.

<a id="entry-67ddba0f774537"></a>

### `particles_collision_set_sphere_radius(particles_collision: RID, radius: float) → void`

Устанавливает `radius` для столкновения или аттрактора сферы 3D GPU-частиц, указанных в `particles_collision` RID. Эквивалентно `GPUParticlesCollisionSphere3D.radius` или `GPUParticlesAttractorSphere3D.radius` в зависимости от типа `particles_collision`.

<a id="entry-43e05e827b977b"></a>

### `particles_create() → RID`

Создает систему частиц на основе GPU и добавляет ее в RenderingServer. Доступ к ней можно получить с помощью возвращаемого RID. Этот RID будет использоваться во всех функциях RenderingServer `particles_*`.
После завершения работы с RID вам нужно будет освободить RID с помощью метода RenderingServer `free_rid`.
Чтобы разместить в сцене, прикрепите эти частицы к экземпляру с помощью `instance_set_base` с помощью возвращаемого RID.
**Примечание:** Эквивалентные узлы — [GPUParticles2D](type-GPUParticles2D.md) и [GPUParticles3D](type-GPUParticles3D.md).
**Примечание:** Все методы `particles_*` применяются только к частицам на основе GPU, а не к частицам на основе CPU. [CPUParticles2D](type-CPUParticles2D.md) и [CPUParticles3D](type-CPUParticles3D.md) не имеют эквивалентных функций RenderingServer, поскольку они используют [MultiMeshInstance2D](type-MultiMeshInstance2D.md) и [MultiMeshInstance3D](type-MultiMeshInstance3D.md) (см. методы `multimesh_*`).

<a id="entry-d914401d3318f1"></a>

### `particles_emit(particles: RID, transform: Transform3D, velocity: Vector3, color: Color, custom: Color, emit_flags: int) → void`

Вручную испускает частицы из экземпляра `particles`.

<a id="entry-e8abb724ea0a67"></a>

### `particles_get_current_aabb(particles: RID) → AABB`

Вычисляет и возвращает выровненный по осям ограничивающий прямоугольник, содержащий все частицы. Эквивалентно `GPUParticles3D.capture_aabb`.

<a id="entry-4808bfc74cf751"></a>

### `particles_get_emitting(particles: RID) → bool`

Возвращает `true`, если частицы в данный момент настроены на излучение.

<a id="entry-7af3dd57ee6dd6"></a>

### `particles_is_inactive(particles: RID) → bool`

Возвращает `true`, если частицы не испускаются и частицы установлены в неактивное состояние.

<a id="entry-9f56b5fdbe9aa0"></a>

### `particles_request_process(particles: RID) → void`

Добавить систему частиц в список систем частиц, которые необходимо обновить. Обновление произойдет в следующем кадре или при следующем вызове `instances_cull_aabb`, `instances_cull_convex` или `instances_cull_ray`.

<a id="entry-7af09116339d88"></a>

### `particles_request_process_time(particles: RID, process_time: float, process_time_residual: float = 0.0) → void`

Запрашивает у частиц дополнительное время обработки в течение одного кадра.
`process_time` определяет время, в течение которого частицы будут обрабатываться при включенной эмиссии. `process_time_residual` определяет время, в течение которого частицы будут обрабатываться с выключенной эмиссией для симуляции. В сочетании с масштабом скорости частиц, установленным в `0.0`, это полезно для возможности перемещения по временной шкале системы частиц.

<a id="entry-3825cf8614f7a0"></a>

### `particles_restart(particles: RID) → void`

Сбросить частицы при следующем обновлении. Эквивалентно `GPUParticles3D.restart`.

<a id="entry-a9dac60d06c009"></a>

### `particles_set_amount(particles: RID, amount: int) → void`

Устанавливает количество частиц для рисования и выделяет для них память. Эквивалентно `GPUParticles3D.amount`.

<a id="entry-97eecba88b6bd0"></a>

### `particles_set_amount_ratio(particles: RID, ratio: float) → void`

Устанавливает соотношение количества испускаемых частиц. Эквивалентно `GPUParticles3D.amount_ratio`.

<a id="entry-ab9be6f6636ec8"></a>

### `particles_set_collision_base_size(particles: RID, size: float) → void`

Устанавливает базовый размер для столкновений частиц. Эквивалентно `GPUParticles3D.collision_base_size`.

<a id="entry-9121e935596c98"></a>

### `particles_set_custom_aabb(particles: RID, aabb: AABB) → void`

Устанавливает пользовательский ограничивающий прямоугольник, выровненный по осям, для системы частиц. Эквивалентно `GPUParticles3D.visibility_aabb`.

<a id="entry-a7364a3def0a9d"></a>

### `particles_set_draw_order(particles: RID, order: int) → void`

Аргумент `order` · Перечисление `RenderingServer.ParticlesDrawOrder`

Устанавливает порядок отрисовки частиц. Эквивалентно `GPUParticles3D.draw_order`.

<a id="entry-cb4dac49ea5c5a"></a>

### `particles_set_draw_pass_mesh(particles: RID, pass: int, mesh: RID) → void`

Устанавливает сетку, которая будет использоваться для указанного прохода отрисовки. Эквивалентно `GPUParticles3D.draw_pass_1`, `GPUParticles3D.draw_pass_2`, `GPUParticles3D.draw_pass_3` и `GPUParticles3D.draw_pass_4`.

<a id="entry-0073314b7726c8"></a>

### `particles_set_draw_passes(particles: RID, count: int) → void`

Устанавливает количество используемых проходов отрисовки. Эквивалентно `GPUParticles3D.draw_passes`.

<a id="entry-a43321da8c9493"></a>

### `particles_set_emission_transform(particles: RID, transform: Transform3D) → void`

Устанавливает [Transform3D](type-Transform3D.md), который будет использоваться частицами при первом излучении.

<a id="entry-d8e760f4cc28f6"></a>

### `particles_set_emitter_velocity(particles: RID, velocity: Vector3) → void`

Устанавливает скорость узла частицы, которая будет использоваться `ParticleProcessMaterial.inherit_velocity_ratio`.

<a id="entry-a45e6adac6bf10"></a>

### `particles_set_emitting(particles: RID, emitting: bool) → void`

Если `true`, частицы будут испускаться с течением времени. Установка `false` не сбрасывает частицы, а только останавливает их испускание. Эквивалентно `GPUParticles3D.emitting`.

<a id="entry-bc99de0d77ab87"></a>

### `particles_set_explosiveness_ratio(particles: RID, ratio: float) → void`

Устанавливает коэффициент взрывоопасности. Эквивалентно `GPUParticles3D.explosiveness`.

<a id="entry-0151c3a02dfcbe"></a>

### `particles_set_fixed_fps(particles: RID, fps: int) → void`

Устанавливает частоту кадров, на которой будет зафиксирован рендеринг системы частиц. Эквивалентно `GPUParticles3D.fixed_fps`.

<a id="entry-7b93f63cac7a53"></a>

### `particles_set_fractional_delta(particles: RID, enable: bool) → void`

Если `true`, используется дробная дельта, которая сглаживает движение частиц. Эквивалентно `GPUParticles3D.fract_delta`.

<a id="entry-f7b48c8d57cf1d"></a>

### `particles_set_interp_to_end(particles: RID, factor: float) → void`

Устанавливает значение, сообщающее [ParticleProcessMaterial](type-ParticleProcessMaterial.md) о необходимости ускорить движение всех частиц к концу их жизненного цикла.

<a id="entry-a120b68dcd20d9"></a>

### `particles_set_interpolate(particles: RID, enable: bool) → void`

Устанавливает, должны ли частицы использовать интерполяцию между фиксированными шагами. Эквивалентно `GPUParticles3D.interpolate`.

<a id="entry-c0efd67601a145"></a>

### `particles_set_lifetime(particles: RID, lifetime: float) → void`

Устанавливает время жизни каждой частицы в системе. Эквивалентно `GPUParticles3D.lifetime`.

<a id="entry-c13f4aa5c3e196"></a>

### `particles_set_mode(particles: RID, mode: int) → void`

Аргумент `mode` · Перечисление `RenderingServer.ParticlesMode`

Устанавливает, должны ли частицы GPU, указанные в `particles` RID, отображаться в 2D или 3D в соответствии с `mode`.

<a id="entry-0d78281ad6bcde"></a>

### `particles_set_one_shot(particles: RID, one_shot: bool) → void`

Если `true`, частицы испустят один раз и затем остановятся. Эквивалентно `GPUParticles3D.one_shot`.

<a id="entry-ff083a82901313"></a>

### `particles_set_pre_process_time(particles: RID, time: float) → void`

Устанавливает время предварительной обработки для анимации частиц. Это позволяет отложить запуск анимации до тех пор, пока частицы не начнут испускать свет. Эквивалентно `GPUParticles3D.preprocess`.

<a id="entry-fcce4d01c92c86"></a>

### `particles_set_process_material(particles: RID, material: RID) → void`

Устанавливает материал для обработки частиц.
**Примечание:** Это не материал, используемый для рисования материалов. Эквивалентно `GPUParticles3D.process_material`.

<a id="entry-6068e8d718d34e"></a>

### `particles_set_randomness_ratio(particles: RID, ratio: float) → void`

Устанавливает коэффициент случайности эмиссии. Это рандомизирует эмиссию частиц в пределах их фазы. Эквивалентно `GPUParticles3D.randomness`.

<a id="entry-e27e9dcc58ba0c"></a>

### `particles_set_speed_scale(particles: RID, scale: float) → void`

Устанавливает шкалу скорости системы частиц. Эквивалентно `GPUParticles3D.speed_scale`.

<a id="entry-617f462e9db815"></a>

### `particles_set_subemitter(particles: RID, subemitter_particles: RID) → void`

Задает субэмиттерные частицы для системы частиц. Эквивалентно `GPUParticles3D.sub_emitter`.

<a id="entry-fd1a56cdea613c"></a>

### `particles_set_trail_bind_poses(particles: RID, bind_poses: Transform3D[]) → void`

Задает позы привязки траектории для системы частиц. Это задается в виде массива [Transform3D](type-Transform3D.md), представляющих позу привязки для каждого прохода отрисовки. См. `GPUParticles3D.draw_skin`, `Skin.get_bind_count` и `Skin.get_bind_pose`. Установите значение для каждого прохода отрисовки равным `Transform3D.IDENTITY`, чтобы использовать поведение по умолчанию, которое используется во встроенных траекториях ([RibbonTrailMesh](type-RibbonTrailMesh.md) и [TubeTrailMesh](type-TubeTrailMesh.md)).

<a id="entry-5c7cf27d8a11a4"></a>

### `particles_set_trails(particles: RID, enable: bool, length_sec: float) → void`

Если `enable` равно `true`, включает следы для `particles` с указанным `length_sec` в секундах. Эквивалентно `GPUParticles3D.trail_enabled` и `GPUParticles3D.trail_lifetime`.

<a id="entry-185b35bfbd0639"></a>

### `particles_set_transform_align(particles: RID, align: int) → void`

Аргумент `align` · Перечисление `RenderingServer.ParticlesTransformAlign`

Задает выравнивание преобразования для системы частиц. Эквивалентно `GPUParticles3D.transform_align`.

<a id="entry-f2fbf912b2fe14"></a>

### `particles_set_transform_align_axis(particles: RID, rotation_axis: int) → void`

Аргумент `rotation_axis` · Перечисление `RenderingServer.ParticlesTransformAlignAxis`

Задает, какую ось использовать для выравнивания преобразования.

<a id="entry-872a75e640c30f"></a>

### `particles_set_transform_align_channel_filter(particles: RID, channel_filter: int) → void`

Аргумент `channel_filter` · Перечисление `RenderingServer.ParticlesTransformAlignCustomSrc`

При использовании Z-Billboarding метода, который пользовательский канал используется для чтения.

<a id="entry-43fa47f1118abe"></a>

### `particles_set_use_local_coordinates(particles: RID, enable: bool) → void`

Если `true`, частицы используют локальные координаты. Если `false`, они используют глобальные координаты. Эквивалентно `GPUParticles3D.local_coords`.

<a id="entry-229632991fd811"></a>

### `positional_soft_shadow_filter_set_quality(quality: int) → void`

Аргумент `quality` · Перечисление `RenderingServer.ShadowQuality`

Устанавливает качество фильтра для теней точечного и всенаправленного света в 3D. См. также `ProjectSettings.rendering/lights_and_shadows/positional_shadow/soft_shadow_filter_quality`. Этот параметр является глобальным и не может быть установлен для каждого окна просмотра.

<a id="entry-dadab91d94cf43"></a>

### `reflection_probe_create() → RID`

Создает зонд отражения и добавляет его в RenderingServer. К нему можно получить доступ с помощью возвращаемого RID. Этот RID будет использоваться во всех функциях RenderingServer `reflection_probe_*`.
После завершения работы с RID вам нужно будет освободить RID с помощью метода `free_rid` RenderingServer.
Чтобы разместить в сцене, прикрепите этот зонд отражения к экземпляру с помощью `instance_set_base` с помощью возвращаемого RID.
**Примечание:** Эквивалентный узел — [ReflectionProbe](type-ReflectionProbe.md).

<a id="entry-b00a74c004643f"></a>

### `reflection_probe_set_ambient_color(probe: RID, color: Color) → void`

Устанавливает пользовательский цвет окружающего света отражательного зонда. Эквивалентно `ReflectionProbe.ambient_color`.

<a id="entry-c4214eb3ea61d3"></a>

### `reflection_probe_set_ambient_energy(probe: RID, energy: float) → void`

Устанавливает пользовательскую энергию окружающего света отражательного зонда. Эквивалентно `ReflectionProbe.ambient_color_energy`.

<a id="entry-4051cc45f09636"></a>

### `reflection_probe_set_ambient_mode(probe: RID, mode: int) → void`

Аргумент `mode` · Перечисление `RenderingServer.ReflectionProbeAmbientMode`

Устанавливает режим окружающего освещения отражательного зонда. Эквивалентно `ReflectionProbe.ambient_mode`.

<a id="entry-7eae301023d67d"></a>

### `reflection_probe_set_as_interior(probe: RID, enable: bool) → void`

Если `true`, отражения будут игнорировать вклад неба. Эквивалентно `ReflectionProbe.interior`.

<a id="entry-afbf481332aa0f"></a>

### `reflection_probe_set_blend_distance(probe: RID, blend_distance: float) → void`

Устанавливает расстояние в метрах, на котором зонд сливается с сценой.

<a id="entry-c1e3206eefbc1c"></a>

### `reflection_probe_set_cull_mask(probe: RID, layers: int) → void`

Устанавливает маску отбраковки рендера для этого зонда отражения. Только экземпляры с соответствующим слоем будут отражены этим зондом. Эквивалентно `ReflectionProbe.cull_mask`.

<a id="entry-5b6434a7655e21"></a>

### `reflection_probe_set_enable_box_projection(probe: RID, enable: bool) → void`

Если `true`, используется проекционный блок. Это может сделать отражения более корректными в определенных ситуациях. Эквивалентно `ReflectionProbe.box_projection`.

<a id="entry-50f94c3ca4397a"></a>

### `reflection_probe_set_enable_shadows(probe: RID, enable: bool) → void`

Если `true`, вычисляет тени в зонде отражения. Это делает отражение намного медленнее для вычисления. Эквивалентно `ReflectionProbe.enable_shadows`.

<a id="entry-01e5868a01a5ed"></a>

### `reflection_probe_set_intensity(probe: RID, intensity: float) → void`

Устанавливает интенсивность зонда отражения. Интенсивность модулирует силу отражения. Эквивалентно `ReflectionProbe.intensity`.

<a id="entry-91a59b2ad6d344"></a>

### `reflection_probe_set_max_distance(probe: RID, distance: float) → void`

Устанавливает максимальное расстояние от зонда, на котором может находиться объект, прежде чем он будет отбракован. Эквивалентно `ReflectionProbe.max_distance`.

<a id="entry-978819c809f7ae"></a>

### `reflection_probe_set_mesh_lod_threshold(probe: RID, pixels: float) → void`

Устанавливает уровень детализации сетки для использования при рендеринге зонда отражения. Более высокие значения будут использовать менее подробные версии сеток, которые имеют сгенерированные вариации LOD, что может улучшить производительность. Эквивалентно `ReflectionProbe.mesh_lod_threshold`.

<a id="entry-53ea07a2178179"></a>

### `reflection_probe_set_origin_offset(probe: RID, offset: Vector3) → void`

Устанавливает смещение начала координат, которое будет использоваться, когда этот зонд отражения находится в режиме проекции ящика. Эквивалентно `ReflectionProbe.origin_offset`.

<a id="entry-cb756996e5a679"></a>

### `reflection_probe_set_reflection_mask(probe: RID, layers: int) → void`

Устанавливает маску отражения рендеринга для этого зонда отражения. Только экземпляры с соответствующим слоем будут иметь отражения, примененные от этого зонда. Эквивалентно `ReflectionProbe.reflection_mask`.

<a id="entry-da5deb14ce2d93"></a>

### `reflection_probe_set_resolution(probe: RID, resolution: int) → void`

Устарело. Этот метод ничего не делает.

**deprecated** Этот метод перестал работать со времён Godot 3.

<a id="entry-a1ab64f2ea07d6"></a>

### `reflection_probe_set_size(probe: RID, size: Vector3) → void`

Устанавливает размер области, которую будет захватывать отражательный зонд. Эквивалентно `ReflectionProbe.size`.

<a id="entry-d5c7addf80cb74"></a>

### `reflection_probe_set_update_mode(probe: RID, mode: int) → void`

Аргумент `mode` · Перечисление `RenderingServer.ReflectionProbeUpdateMode`

Устанавливает частоту обновления зонда отражения. Может быть один раз или каждый кадр.

<a id="entry-36781bb0e48ad3"></a>

### `request_frame_drawn_callback(callable: Callable) → void`

Планирует обратный вызов указанного вызываемого объекта после отрисовки кадра.

<a id="entry-848f1abd1a6a68"></a>

### `scenario_create() → RID`

Создает сценарий и добавляет его в RenderingServer. К нему можно получить доступ с помощью возвращаемого RID. Этот RID будет использоваться во всех функциях `scenario_*` RenderingServer.
После завершения работы с RID вам нужно будет освободить RID с помощью метода `free_rid` RenderingServer.
Сценарий — это трехмерный мир, в котором существуют все визуальные экземпляры.

<a id="entry-43f10654879e02"></a>

### `scenario_set_camera_attributes(scenario: RID, effects: RID) → void`

Устанавливает атрибуты камеры (`effects`), которые будут использоваться с этим сценарием. См. также [CameraAttributes](type-CameraAttributes.md).

<a id="entry-a37a6e5945a4fa"></a>

### `scenario_set_compositor(scenario: RID, compositor: RID) → void`

Устанавливает композитор (`compositor`), который будет использоваться с этим сценарием. См. также [Compositor](type-Compositor.md).

<a id="entry-a38d0d1b1bdaa5"></a>

### `scenario_set_environment(scenario: RID, environment: RID) → void`

Устанавливает среду, которая будет использоваться с этим сценарием. См. также [Environment](type-Environment.md).

<a id="entry-b32691fdef14b1"></a>

### `scenario_set_fallback_environment(scenario: RID, environment: RID) → void`

Устанавливает резервную среду для использования этим сценарием. Резервная среда используется, если среда не установлена. Внутри редактора это используется для предоставления среды по умолчанию.

<a id="entry-11c613200444ed"></a>

### `screen_space_roughness_limiter_set_active(enable: bool, amount: float, limit: float) → void`

Устанавливает параметры ограничителя шероховатости экранного пространства, например, следует ли его включать и его пороговые значения. Эквивалентно `ProjectSettings.rendering/anti_aliasing/screen_space_roughness_limiter/enabled`, `ProjectSettings.rendering/anti_aliasing/screen_space_roughness_limiter/amount` и `ProjectSettings.rendering/anti_aliasing/screen_space_roughness_limiter/limit`.

<a id="entry-764f5c4fa2d3cf"></a>

### `set_boot_image(image: Image, color: Color, scale: bool, use_filter: bool = true) → void`

[rendering_server.cpp, строка 3618](../source/servers/eb18ab7e893397.html#f60)

Задает загрузочное изображение. Параметр `color` определяет цвет фона. Значение параметра `scale` указывает, будет ли изображение масштабироваться под размер экрана. Если `use_filter` равно `true`, изображение будет масштабироваться с помощью линейной интерполяции. Если `use_filter` равно `false`, изображение будет масштабироваться с помощью интерполяции методом ближайшего соседа.

**deprecated** Вместо этого используйте `set_boot_image_with_stretch`.

<a id="entry-8d1b15fdb94e10"></a>

### `set_boot_image_with_stretch(image: Image, color: Color, stretch_mode: int, use_filter: bool = true) → void`

Аргумент `stretch_mode` · Перечисление `RenderingServer.SplashStretchMode`

Задает загрузочное изображение. Параметр `color` определяет цвет фона. Значение параметра `stretch_mode` указывает, как будет растягиваться изображение (см. `SplashStretchMode` для возможных значений). Если `use_filter` равно `true`, изображение будет масштабироваться с помощью линейной интерполяции. Если `use_filter` равно `false`, изображение будет масштабироваться с помощью интерполяции методом ближайшего соседа.

<a id="entry-65a6159e0bafec"></a>

### `set_debug_generate_wireframes(generate: bool) → void`

Если `generate` имеет значение `true`, генерируются отладочные каркасы для всех мешей, загружаемых при использовании рендерера совместимости. По умолчанию движок не генерирует отладочные каркасы во время выполнения, поскольку они замедляют загрузку ресурсов и занимают видеопамять.
**Примечание:** Необходимо вызвать этот метод перед загрузкой любых мешей при использовании рендерера совместимости. В противном случае каркасы использоваться не будут.

<a id="entry-603bb612cde72d"></a>

### `set_default_clear_color(color: Color) → void`

Устанавливает цвет очистки по умолчанию, который используется, когда не выбран определенный цвет очистки. См. также `get_default_clear_color`.

<a id="entry-9718d22b109509"></a>

### `shader_create() → RID`

Создает пустой шейдер и добавляет его в RenderingServer. К нему можно получить доступ с помощью возвращаемого RID. Этот RID будет использоваться во всех функциях `shader_*` RenderingServer.
После завершения работы с RID вам нужно будет освободить RID с помощью метода `free_rid` RenderingServer.
**Примечание:** Эквивалентный ресурс — [Shader](type-Shader.md).

<a id="entry-2d64e63d8391a9"></a>

### `shader_get_code(shader: RID) → String`

Модификаторы `const`

Возвращает исходный код шейдера в виде строки.

<a id="entry-8b40625aad155e"></a>

### `shader_get_default_texture_parameter(shader: RID, name: StringName, index: int = 0) → RID`

Модификаторы `const`

Возвращает текстуру по умолчанию из шейдера, найденного по имени.
**Примечание:** Если используется массив сэмплера, используйте `index` для доступа к указанной текстуре.

<a id="entry-c48311cdeb0547"></a>

### `shader_get_parameter_default(shader: RID, name: StringName) → Variant`

Модификаторы `const`

Возвращает значение по умолчанию для указанного шейдера uniform. Обычно это значение, записанное в исходном коде шейдера.

<a id="entry-f39d7a2633f0d5"></a>

### `shader_set_code(shader: RID, code: String) → void`

Устанавливает исходный код шейдера (который запускает перекомпиляцию после изменения).

<a id="entry-4bb06e8480b232"></a>

### `shader_set_default_texture_parameter(shader: RID, name: StringName, texture: RID, index: int = 0) → void`

Устанавливает текстуру шейдера по умолчанию. Перезаписывает текстуру, заданную по имени.
**Примечание:** Если используется массив сэмплера, используйте `index` для доступа к указанной текстуре.

<a id="entry-3c3727ef9284a9"></a>

### `shader_set_path_hint(shader: RID, path: String) → void`

Устанавливает подсказку пути для указанного шейдера. Это должно, как правило, соответствовать `Resource.resource_path` ресурса [Shader](type-Shader.md).

<a id="entry-f18dfccb7e3a0e"></a>

### `skeleton_allocate_data(skeleton: RID, bones: int, is_2d_skeleton: bool = false) → void`

Выделяет данные для этого скелета, используя количество костей, указанное в `bones`. Если `is_2d_skeleton` имеет значение `true`, скелет будет рассматриваться как 2D, а не 3D. См. также `skeleton_get_bone_count`.

<a id="entry-4d020ad5661a89"></a>

### `skeleton_bone_get_transform(skeleton: RID, bone: int) → Transform3D`

Модификаторы `const`

Возвращает набор [Transform3D](type-Transform3D.md) для определенной кости этого скелета.

<a id="entry-c9c097be570721"></a>

### `skeleton_bone_get_transform_2d(skeleton: RID, bone: int) → Transform2D`

Модификаторы `const`

Возвращает набор [Transform2D](type-Transform2D.md) для определенной кости этого скелета.

<a id="entry-ae36dad30940b2"></a>

### `skeleton_bone_set_transform(skeleton: RID, bone: int, transform: Transform3D) → void`

Устанавливает [Transform3D](type-Transform3D.md) для определенной кости этого скелета.

<a id="entry-9be51772123e8d"></a>

### `skeleton_bone_set_transform_2d(skeleton: RID, bone: int, transform: Transform2D) → void`

Устанавливает [Transform2D](type-Transform2D.md) для определенной кости этого скелета.

<a id="entry-3d0eb8433b883e"></a>

### `skeleton_create() → RID`

Создает скелет и добавляет его в RenderingServer. К нему можно получить доступ с помощью возвращаемого RID. Этот RID будет использоваться во всех функциях `skeleton_*` RenderingServer.
После завершения работы с RID вам нужно будет освободить RID с помощью метода `free_rid` RenderingServer.

<a id="entry-92cfdcd0ca81eb"></a>

### `skeleton_get_bone_count(skeleton: RID) → int`

Модификаторы `const`

Возвращает количество костей, выделенных для этого скелета. См. также `skeleton_allocate_data`.

<a id="entry-700f364dda91cc"></a>

### `skeleton_set_base_transform_2d(skeleton: RID, base_transform: Transform2D) → void`

Задает базовое значение [Transform2D](type-Transform2D.md), используемое для указанного скелета.

<a id="entry-ec75a40f86aeb1"></a>

### `sky_bake_panorama(sky: RID, energy: float, bake_irradiance: bool, size: Vector2i) → Image`

Генерирует и возвращает [Image](type-Image.md), содержащий карту сияния для указанного RID `sky`. Это поддерживает встроенный материал неба и пользовательские шейдеры неба. Если `bake_irradiance` имеет значение `true`, вместо карты сияния сохраняется карта сияния. Карта сияния используется для рендеринга отраженного света, а карта сияния — для рендеринга окружающего света. См. также `environment_bake_panorama`.
**Примечание:** Изображение сохраняется в линейном цветовом пространстве без какой-либо тональной компрессии, что означает, что оно будет выглядеть слишком тёмным при просмотре напрямую в редакторе изображений. Значения `energy` выше `1.0` можно использовать для осветления полученного изображения.
**Примечание:** `size` должно иметь соотношение сторон 2:1, чтобы сгенерированная панорама имела квадратные пиксели. Для карт освещённости нет смысла использовать высоту больше `Sky.radiance_size`, так как это не увеличит детализацию. Карты освещённости содержат только низкочастотные данные, поэтому обычно нет смысла выходить за пределы размера 128×64 пикселей при сохранении карты освещённости.

<a id="entry-f09967d03dbacd"></a>

### `sky_create() → RID`

Создает пустое небо и добавляет его в RenderingServer. К нему можно получить доступ с помощью возвращаемого RID. Этот RID будет использоваться во всех функциях `sky_*` RenderingServer.
После завершения работы с RID вам нужно будет освободить RID с помощью метода `free_rid` RenderingServer.

<a id="entry-d779007ecfeedd"></a>

### `sky_set_material(sky: RID, material: RID) → void`

Устанавливает материал, который небо использует для визуализации фона, карт окружения и отражений.

<a id="entry-aafbf66ab3adeb"></a>

### `sky_set_mode(sky: RID, mode: int) → void`

Аргумент `mode` · Перечисление `RenderingServer.SkyMode`

Устанавливает процесс `mode` неба, указанного RID `sky`. Эквивалентно `Sky.process_mode`.

<a id="entry-3b8dc0968a59f0"></a>

### `sky_set_radiance_size(sky: RID, radiance_size: int) → void`

Устанавливает `radiance_size` неба, указанного в `sky` RID (в пикселях). Эквивалентно `Sky.radiance_size`.

<a id="entry-bc2965aed2aa36"></a>

### `spot_light_create() → RID`

Создает точечный источник света и добавляет его в RenderingServer. К нему можно получить доступ с помощью возвращаемого RID. Этот RID можно использовать в большинстве функций `light_*` RenderingServer.
После завершения работы с RID вам нужно будет освободить RID с помощью метода `free_rid` RenderingServer.
Чтобы разместить в сцене, прикрепите этот точечный источник света к экземпляру с помощью `instance_set_base`, используя возвращаемый RID.

<a id="entry-873b0d7677e5be"></a>

### `sub_surface_scattering_set_quality(quality: int) → void`

Аргумент `quality` · Перечисление `RenderingServer.SubSurfaceScatteringQuality`

Устанавливает `ProjectSettings.rendering/environment/subsurface_scattering/subsurface_scattering_quality` для использования при рендеринге материалов, в которых включено подповерхностное рассеивание.

<a id="entry-595227ad92ca86"></a>

### `sub_surface_scattering_set_scale(scale: float, depth_scale: float) → void`

Задает `ProjectSettings.rendering/environment/subsurface_scattering/subsurface_scattering_scale` и `ProjectSettings.rendering/environment/subsurface_scattering/subsurface_scattering_depth_scale` для использования при рендеринге материалов, в которых включено подповерхностное рассеивание.

<a id="entry-02de9c71cd9db1"></a>

### `texture_2d_create(image: Image) → RID`

Создает 2-мерную текстуру и добавляет ее в RenderingServer. Доступ к ней можно получить с помощью возвращаемого RID. Этот RID будет использоваться во всех функциях RenderingServer `texture_2d_*`.
После завершения работы с RID вам нужно будет освободить RID с помощью метода `free_rid` RenderingServer.
**Примечание:** Эквивалентный ресурс — [Texture2D](type-Texture2D.md).
**Примечание:** Не путать с `RenderingDevice.texture_create`, который создает собственный тип текстуры графического API в отличие от специфичного для Godot ресурса [Texture2D](type-Texture2D.md).

<a id="entry-d72042d6fe6c7d"></a>

### `texture_2d_get(texture: RID) → Image`

Модификаторы `const`

Возвращает экземпляр [Image](type-Image.md) из заданного `texture` [RID](type-RID.md).
**Пример:** Получите тестовую текстуру из `get_test_texture` и примените ее к узлу [Sprite2D](type-Sprite2D.md):


```
var texture_rid = RenderingServer.get_test_texture()
var texture = ImageTexture.create_from_image(RenderingServer.texture_2d_get(texture_rid))
$Sprite2D.texture = texture
```

<a id="entry-1fbadbc921140f"></a>

### `texture_2d_layer_get(texture: RID, layer: int) → Image`

Модификаторы `const`

Возвращает экземпляр [Image](type-Image.md) из заданных `texture` [RID](type-RID.md) и `layer`.

<a id="entry-2f9a60cce89831"></a>

### `texture_2d_layered_create(layers: Image[], layered_type: int) → RID`

Аргумент `layered_type` · Перечисление `RenderingServer.TextureLayeredType`

Создает 2-мерную многослойную текстуру и добавляет ее в RenderingServer. Доступ к ней можно получить с помощью возвращаемого RID. Этот RID будет использоваться во всех функциях RenderingServer `texture_2d_layered_*`.
После завершения работы с RID вам нужно будет освободить RID с помощью метода RenderingServer `free_rid`.
**Примечание:** Эквивалентный ресурс — [TextureLayered](type-TextureLayered.md).

<a id="entry-5268ede9316a75"></a>

### `texture_2d_layered_placeholder_create(layered_type: int) → RID`

Аргумент `layered_type` · Перечисление `RenderingServer.TextureLayeredType`

Создает заполнитель для двухмерной многослойной текстуры и добавляет его в RenderingServer. Доступ к нему можно получить с помощью возвращаемого RID. Этот RID будет использоваться во всех функциях RenderingServer `texture_2d_layered_*`, хотя при использовании он ничего не делает. См. также `texture_2d_placeholder_create`.
**Примечание:** Эквивалентный ресурс — [PlaceholderTextureLayered](type-PlaceholderTextureLayered.md).

<a id="entry-486c96b43f9d6f"></a>

### `texture_2d_placeholder_create() → RID`

Создает заполнитель для двухмерной многослойной текстуры и добавляет его в RenderingServer. К нему можно получить доступ с помощью возвращаемого RID. Этот RID будет использоваться во всех функциях RenderingServer `texture_2d_layered_*`, хотя он ничего не делает при использовании. См. также `texture_2d_layered_placeholder_create`.
После завершения работы с RID вам нужно будет освободить RID с помощью метода RenderingServer `free_rid`.
**Примечание:** Эквивалентный ресурс — [PlaceholderTexture2D](type-PlaceholderTexture2D.md).

<a id="entry-60639669cdb26b"></a>

### `texture_2d_update(texture: RID, image: Image, layer: int) → void`

Обновляет текстуру, указанную `texture` [RID](type-RID.md), данными в `image`. Также необходимо указать `layer`, который должен быть `0` при обновлении однослойной текстуры ([Texture2D](type-Texture2D.md)).
**Примечание:** `image` должен иметь ту же ширину, высоту и формат, что и текущие данные `texture`. В противном случае будет выведена ошибка, и исходная текстура не будет изменена. Если вам нужно использовать другую ширину, высоту или формат, используйте вместо этого `texture_replace`.

<a id="entry-c53a72a7f15d93"></a>

### `texture_3d_create(format: int, width: int, height: int, depth: int, mipmaps: bool, data: Image[]) → RID`

Аргумент `format` · Перечисление `Image.Format`

**Примечание:** Эквивалентный ресурс — [Texture3D](type-Texture3D.md).

<a id="entry-25679ebe23be0d"></a>

### `texture_3d_get(texture: RID) → Image[]`

Модификаторы `const`

Возвращает данные 3D-текстуры в виде массива [Image](type-Image.md) для указанной текстуры [RID](type-RID.md).

<a id="entry-e4c3ed9ae103e4"></a>

### `texture_3d_placeholder_create() → RID`

Создает заполнитель для трехмерной текстуры и добавляет его в RenderingServer. К нему можно получить доступ с помощью возвращаемого RID. Этот RID будет использоваться во всех функциях `texture_3d_*` RenderingServer, хотя он ничего не делает при использовании.
После завершения работы с RID вам нужно будет освободить RID с помощью метода `free_rid` RenderingServer.
**Примечание:** Эквивалентный ресурс — [PlaceholderTexture3D](type-PlaceholderTexture3D.md).

<a id="entry-2227b12726176a"></a>

### `texture_3d_update(texture: RID, data: Image[]) → void`

Обновляет текстуру, указанную данными `texture` [RID](type-RID.md) с данными в `data`. Все слои текстуры должны быть заменены одновременно.
**Примечание:** `texture` должна иметь ту же ширину, высоту, глубину и формат, что и текущие данные текстуры. В противном случае будет выведена ошибка, и исходная текстура не будет изменена. Если вам нужно использовать другую ширину, высоту, глубину или формат, используйте вместо этого `texture_replace`.

<a id="entry-5897ff396c0b4d"></a>

### `texture_create_from_native_handle(type: int, format: int, native_handle: int, width: int, height: int, depth: int, layers: int = 1, layered_type: int = 0) → RID`

Аргумент `type` · Перечисление `RenderingServer.TextureType`

Аргумент `format` · Перечисление `Image.Format`

Аргумент `layered_type` · Перечисление `RenderingServer.TextureLayeredType`

Создает текстуру на основе собственного дескриптора, созданного вне рендерера Godot.
**Примечание:** Если используется только рендерер устройства рендеринга, рекомендуется использовать `RenderingDevice.texture_create_from_extension` вместе с `RenderingServer.texture_rd_create`, а не этот метод. Таким образом, формат и использование текстуры можно контролировать более эффективно.

<a id="entry-b720a801fc6f98"></a>

### `texture_drawable_blit_rect(textures: RID[], rect: Rect2i, material: RID, modulate: Color, source_textures: RID[], to_mipmap: int = 0) → void`

Рисует на `rect` до 4 заданных Drawable `textures`, используя шейдер TextureBlit из `material`. `modulate` и до 4 `source_textures` — это униформы для обработки шейдером. `to_mipmap` может указывать на выполнение отрисовки на более низком уровне мипмапов.
**Примечание:** Все `textures` должны быть одинакового размера и формата.

<a id="entry-c0223085700c2b"></a>

### `texture_drawable_create(width: int, height: int, format: int, color: Color = Color(1, 1, 1, 1), with_mipmaps: bool = false) → RID`

Аргумент `format` · Перечисление `RenderingServer.TextureDrawableFormat`

Создает двухмерную текстуру и добавляет ее в RenderingServer. Доступ к ней осуществляется по возвращаемому RID. Этот RID будет использоваться во всех функциях RenderingServer `texture_drawable*`.
После завершения работы с RID вам потребуется освободить его, используя метод `free_rid` RenderingServer.
**Примечание:** Эквивалентным ресурсом является [DrawableTexture2D](type-DrawableTexture2D.md).

<a id="entry-dd297fda2e6d96"></a>

### `texture_drawable_generate_mipmaps(texture: RID) → void`

Вычисляет новые мипмапы для заданного объекта Drawable `texture`.

<a id="entry-e8066a354c218e"></a>

### `texture_drawable_get_default_material() → RID`

Модификаторы `const`

Возвращает объект ShaderMaterial с шейдером texture_blit по умолчанию.

<a id="entry-72fbd61a52cebe"></a>

### `texture_get_format(texture: RID) → int`

Модификаторы `const`

Перечисление результата `Image.Format`

Возвращает формат текстуры.

<a id="entry-0809d1c44056ce"></a>

### `texture_get_native_handle(texture: RID, srgb: bool = false) → int`

Модификаторы `const`

Возвращает внутренний графический дескриптор для этого объекта текстуры. Используется при взаимодействии со сторонними API, в основном с помощью GDExtension.
`srgb` должен быть `true`, если текстура использует нелинейное кодирование sRGB, и `false`, если текстура использует линейное кодирование.
**Примечание:** Эта функция возвращает `uint64_t`, который внутренне сопоставляется с `GLuint` (OpenGL) или `VkImage` (Vulkan).

<a id="entry-161a18a2e07305"></a>

### `texture_get_path(texture: RID) → String`

Модификаторы `const`

Возвращает путь к ресурсу (начинающийся с `res://` или `uid://`) для указанного RID текстуры. Возвращает пустую строку [String](type-String.md), если ресурс является встроенным. См. также `texture_set_path`.

<a id="entry-d26d1d6174e73b"></a>

### `texture_get_rd_texture(texture: RID, srgb: bool = false) → RID`

Модификаторы `const`

Возвращает текстуру [RID](type-RID.md), которую можно использовать с [RenderingDevice](type-RenderingDevice.md).
`srgb` должно быть `true`, если текстура использует нелинейное кодирование sRGB, и `false`, если текстура использует линейное кодирование.

<a id="entry-8729f7e03aa0be"></a>

### `texture_proxy_create(base: RID) → RID`

Этот метод ничего не делает и всегда возвращает недействительный [RID](type-RID.md).

**deprecated** ProxyTexture был удален в Godot 4.

<a id="entry-f4de7849f225b5"></a>

### `texture_proxy_update(texture: RID, proxy_to: RID) → void`

Этот метод ничего не даёт.

**deprecated** ProxyTexture был удален в Godot 4.

<a id="entry-a475c75444bc32"></a>

### `texture_rd_create(rd_texture: RID, layer_type: int = 0) → RID`

Аргумент `layer_type` · Перечисление `RenderingServer.TextureLayeredType`

Создает новый объект текстуры на основе текстуры, созданной непосредственно на [RenderingDevice](type-RenderingDevice.md). Если текстура содержит слои, для определения типа слоя используется `layer_type`.
После завершения работы с RID вам потребуется освободить RID, используя метод `free_rid` RenderingServer.
**Примечание:** Метод `free_rid` RenderingServer не освобождает базовый `rd_texture`, вам потребуется освободить `rd_texture` с помощью `RenderingDevice.free_rid`.

<a id="entry-e7258ee497176c"></a>

### `texture_replace(texture: RID, by_texture: RID) → void`

Заменяет данные текстуры `texture` текстурой, указанной в RID `by_texture`, не изменяя RID `texture`.

<a id="entry-04f152356acde0"></a>

### `texture_set_force_redraw_if_visible(texture: RID, enable: bool) → void`

Определяет, следует ли принудительно перерисовывать RID текстуры, когда она видна на экране, если `OS.low_processor_usage_mode` имеет значение `true`. Это используется [AnimatedTexture](type-AnimatedTexture.md) для принудительной перерисовки.

<a id="entry-f60f4e0473cfe4"></a>

### `texture_set_path(texture: RID, path: String) → void`

Задает путь к ресурсу для этого RID текстуры. См. также `texture_get_path`.
**Примечание:** Это всего лишь подсказка, и она не приводит к автоматическому сохранению текстуры при указании пути `res://`.

<a id="entry-67beb6cf3f2fc7"></a>

### `texture_set_size_override(texture: RID, width: int, height: int) → void`

Задает размер, в котором текстура должна *отображаться* в 2D, игнорируя ее исходный размер. Это не изменяет масштаб самих данных текстуры, а только то, как они отображаются в 2D. Установите `width` и `height` равными 0, чтобы отключить изменение размера.

<a id="entry-10652ebc96bdf7"></a>

### `viewport_attach_camera(viewport: RID, camera: RID) → void`

Устанавливает камеру области просмотра.

<a id="entry-fdbe07fb66e8af"></a>

### `viewport_attach_canvas(viewport: RID, canvas: RID) → void`

Устанавливает холст области просмотра.

<a id="entry-8babf7d0b3969d"></a>

### `viewport_attach_to_screen(viewport: RID, rect: Rect2 = Rect2(0, 0, 0, 0), screen: int = 0) → void`

Копирует область просмотра в область экрана, указанную `rect`. Если `viewport_set_render_direct_to_screen` равен `true`, то область просмотра не использует буфер кадра, и содержимое области просмотра отображается непосредственно на экране. Однако обратите внимание, что корневая область просмотра отображается последней, поэтому она будет отображаться поверх экрана. Соответственно, вы должны установить корневую область просмотра в область, которая не покрывает область, к которой вы прикрепили эту область просмотра.
Например, вы можете настроить корневую область просмотра так, чтобы она вообще не отображалась, с помощью следующего кода:



```gdscript
func _ready():
	RenderingServer.viewport_attach_to_screen(get_viewport().get_viewport_rid(), Rect2())
	RenderingServer.viewport_attach_to_screen($Viewport.get_viewport_rid(), Rect2(0, 0, 600, 600))
```



Использование этого может привести к значительной оптимизации, особенно на устройствах начального уровня. Однако это достигается за счет необходимости вручную управлять вашими окнами просмотра. Для дальнейшей оптимизации см. `viewport_set_render_direct_to_screen`.

<a id="entry-16f46765489406"></a>

### `viewport_create() → RID`

Создает пустую область просмотра и добавляет ее в RenderingServer. Доступ к ней можно получить с помощью возвращаемого RID. Этот RID будет использоваться во всех функциях `viewport_*` RenderingServer.
После завершения работы с RID вам нужно будет освободить RID с помощью метода `free_rid` RenderingServer.
**Примечание:** Эквивалентный узел — [Viewport](type-Viewport.md).

<a id="entry-7a3fdcd19f85cf"></a>

### `viewport_get_measured_render_time_cpu(viewport: RID) → float`

Модификаторы `const`

Возвращает время ЦП, затраченное на рендеринг последнего кадра в миллисекундах. Это *только* включает время, затраченное на операции, связанные с рендерингом; функции скриптов `_process` и другие подсистемы движка не включены в это показание. Чтобы получить полное показание времени ЦП, затраченного на рендеринг сцены, сложите время рендеринга всех областей просмотра, которые отрисовываются в каждом кадре, плюс `get_frame_setup_time_cpu`. В отличие от `Engine.get_frames_per_second`, этот метод будет точно отражать использование ЦП, даже если частота кадров ограничена с помощью V-Sync или `Engine.max_fps`. См. также `viewport_get_measured_render_time_gpu`.
**Примечание:** Требует включения измерений на указанном `viewport` с помощью `viewport_set_measure_render_time`. В противном случае этот метод возвращает `0.0`.

<a id="entry-7d4ae2ea868851"></a>

### `viewport_get_measured_render_time_gpu(viewport: RID) → float`

Модификаторы `const`

Возвращает время GPU, затраченное на рендеринг последнего кадра в миллисекундах. Чтобы получить полное показание времени GPU, затраченного на рендеринг сцены, суммируйте время рендеринга всех областей просмотра, которые отрисовываются в каждом кадре. В отличие от `Engine.get_frames_per_second`, этот метод точно отражает использование GPU, даже если частота кадров ограничена с помощью V-Sync или `Engine.max_fps`. См. также `viewport_get_measured_render_time_cpu`.
**Примечание:** Требует включения измерений на указанном `viewport` с помощью `viewport_set_measure_render_time`. В противном случае этот метод возвращает `0.0`.
**Примечание:** Когда использование GPU достаточно низкое в течение определенного периода времени, GPU снижают свое состояние питания (что, в свою очередь, снижает тактовую частоту ядра и памяти). Это может привести к увеличению сообщаемого времени GPU, если загрузка GPU удерживается на достаточно низком уровне с помощью ограничения частоты кадров (по сравнению с тем, что было бы в состоянии максимальной мощности GPU). Помните об этом при бенчмаркинге с использованием `viewport_get_measured_render_time_gpu`. Это поведение можно переопределить в настройках графического драйвера за счет более высокого энергопотребления.

<a id="entry-b185d897d8c761"></a>

### `viewport_get_render_info(viewport: RID, type: int, info: int) → int`

Аргумент `type` · Перечисление `RenderingServer.ViewportRenderInfoType`

Аргумент `info` · Перечисление `RenderingServer.ViewportRenderInfo`

Возвращает статистику о движке рендеринга, которую можно использовать для профилирования производительности. Она разделена на проходы рендеринга `type`, каждый из которых имеет те же `info`, которые вы можете запросить (разные проходы будут возвращать разные значения).
См. также `get_rendering_info`, который возвращает глобальную информацию по всем окнам просмотра.
**Примечание:** Информация о рендеринге окна просмотра недоступна, пока движок не отрисует хотя бы 2 кадра. Если информация о рендеринге недоступна, `viewport_get_render_info` возвращает `0`. Чтобы успешно вывести информацию о рендеринге в `_ready()`, используйте следующее:


```
func _ready():
	for _i in 2:
		await get_tree().process_frame

	print(
			RenderingServer.viewport_get_render_info(get_viewport().get_viewport_rid(),
			RenderingServer.VIEWPORT_RENDER_INFO_TYPE_VISIBLE,
			RenderingServer.VIEWPORT_RENDER_INFO_DRAW_CALLS_IN_FRAME)
	)
```

<a id="entry-d7c0512823756c"></a>

### `viewport_get_render_target(viewport: RID) → RID`

Модификаторы `const`

Возвращает цель рендеринга для области просмотра.

<a id="entry-8729b75cb031a1"></a>

### `viewport_get_texture(viewport: RID) → RID`

Модификаторы `const`

Возвращает последний отрисованный кадр области просмотра.

<a id="entry-14822025c88314"></a>

### `viewport_get_update_mode(viewport: RID) → int`

Модификаторы `const`

Перечисление результата `RenderingServer.ViewportUpdateMode`

Возвращает режим обновления области просмотра.
**Предупреждение:** Вызов этого из любого потока, кроме потока рендеринга, отрицательно скажется на производительности.

<a id="entry-9179d9fbf9118a"></a>

### `viewport_remove_canvas(viewport: RID, canvas: RID) → void`

Отсоединяет область просмотра от холста.

<a id="entry-bcdae1d0f26273"></a>

### `viewport_set_active(viewport: RID, active: bool) → void`

Если `true`, то область просмотра становится активной, в противном случае она становится неактивной.

<a id="entry-91b982169183b4"></a>

### `viewport_set_anisotropic_filtering_level(viewport: RID, anisotropic_filtering_level: int) → void`

Аргумент `anisotropic_filtering_level` · Перечисление `RenderingServer.ViewportAnisotropicFiltering`

Устанавливает максимальное количество выборок при использовании анизотропной фильтрации текстур (как степень двойки). Большее количество выборок приведет к более резким текстурам под косыми углами, но это более затратно для вычисления. Значение `0` принудительно отключает анизотропную фильтрацию, даже для материалов, где она включена.
Уровень анизотропной фильтрации также влияет на декали и проекторы света, если они настроены на использование анизотропной фильтрации. См. `ProjectSettings.rendering/textures/decals/filter` и `ProjectSettings.rendering/textures/light_projectors/filter`.
**Примечание:** В 3D, чтобы эта настройка имела эффект, установите `BaseMaterial3D.texture_filter` на `BaseMaterial3D.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS_ANISOTROPIC` или `BaseMaterial3D.TEXTURE_FILTER_NEAREST_WITH_MIPMAPS_ANISOTROPIC` для материалов.
**Примечание:** В 2D, чтобы эта настройка имела эффект, установите `CanvasItem.texture_filter` на `CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS_ANISOTROPIC` или `CanvasItem.TEXTURE_FILTER_NEAREST_WITH_MIPMAPS_ANISOTROPIC` на узле [CanvasItem](type-CanvasItem.md), отображающем текстуру (или в [CanvasTexture](type-CanvasTexture.md)). Однако анизотропная фильтрация редко бывает полезна в 2D, поэтому включайте ее для текстур в 2D только в том случае, если это создает значимую визуальную разницу.

<a id="entry-266c06d4f544d1"></a>

### `viewport_set_canvas_cull_mask(viewport: RID, canvas_cull_mask: int) → void`

Устанавливает маску рендеринга, связанную с этим [Viewport](type-Viewport.md). Только узлы [CanvasItem](type-CanvasItem.md) с соответствующим слоем видимости рендеринга будут рендериться этим [Viewport](type-Viewport.md).

<a id="entry-430819e4a71b88"></a>

### `viewport_set_canvas_stacking(viewport: RID, canvas: RID, layer: int, sublayer: int) → void`

Устанавливает порядок наложения для холста области просмотра.
`layer` — это фактический слой холста, а `sublayer` определяет порядок наложения холста среди тех, что находятся в том же слое.
**Примечание:** `layer` должен быть между `CANVAS_LAYER_MIN` и `CANVAS_LAYER_MAX` (включительно). Любое другое значение будет переноситься.

<a id="entry-2d9103bba78bf5"></a>

### `viewport_set_canvas_transform(viewport: RID, canvas: RID, offset: Transform2D) → void`

Устанавливает преобразование холста области просмотра.

<a id="entry-9186c816c822fb"></a>

### `viewport_set_clear_mode(viewport: RID, clear_mode: int) → void`

Аргумент `clear_mode` · Перечисление `RenderingServer.ViewportClearMode`

Устанавливает режим очистки области просмотра.

<a id="entry-f6504c16e04769"></a>

### `viewport_set_debug_draw(viewport: RID, draw: int) → void`

Аргумент `draw` · Перечисление `RenderingServer.ViewportDebugDraw`

Устанавливает режим отладки отрисовки области просмотра.

<a id="entry-99272afc03353d"></a>

### `viewport_set_default_canvas_item_texture_filter(viewport: RID, filter: int) → void`

Аргумент `filter` · Перечисление `RenderingServer.CanvasItemTextureFilter`

Устанавливает режим фильтрации текстур по умолчанию для указанного RID `viewport`.

<a id="entry-f45132653248c6"></a>

### `viewport_set_default_canvas_item_texture_repeat(viewport: RID, repeat: int) → void`

Аргумент `repeat` · Перечисление `RenderingServer.CanvasItemTextureRepeat`

Устанавливает режим повторения текстуры по умолчанию для указанного `viewport` RID.

<a id="entry-adefc18edaa18e"></a>

### `viewport_set_disable_2d(viewport: RID, disable: bool) → void`

Если `true`, холст области просмотра (т. е. 2D-элементы и элементы графического интерфейса) не отображается.

<a id="entry-55069731c96f10"></a>

### `viewport_set_disable_3d(viewport: RID, disable: bool) → void`

Если `true`, 3D-элементы области просмотра не отображаются.

<a id="entry-74d1cfcda44b38"></a>

### `viewport_set_environment_mode(viewport: RID, mode: int) → void`

Аргумент `mode` · Перечисление `RenderingServer.ViewportEnvironmentMode`

Устанавливает режим среды вьюпорта, который позволяет включать или отключать рендеринг 3D-среды поверх 2D-холста. Если отключено, 2D не будет зависеть от среды. Если включено, 2D будет зависеть от среды, если режим фона среды равен `ENV_BG_CANVAS`. Поведение по умолчанию — наследование настройки от родителя вьюпорта. Если самый верхний родитель также установлен на `VIEWPORT_ENVIRONMENT_INHERIT`, то поведение будет таким же, как если бы он был установлен на `VIEWPORT_ENVIRONMENT_ENABLED`.

<a id="entry-8fab535215c6e5"></a>

### `viewport_set_fsr_sharpness(viewport: RID, sharpness: float) → void`

Определяет, насколько резким будет увеличенное изображение при использовании режима увеличения FSR. Резкость уменьшается вдвое с каждым целым числом. Значения варьируются от 0,0 (максимальная резкость) до 2,0. Значения выше 2,0 не будут иметь видимого значения.

<a id="entry-77711aae107f9e"></a>

### `viewport_set_global_canvas_transform(viewport: RID, transform: Transform2D) → void`

Задает глобальную матрицу преобразования области просмотра.

<a id="entry-e0a8c06404ca67"></a>

### `viewport_set_measure_render_time(viewport: RID, enable: bool) → void`

Устанавливает измерение для заданного `viewport` RID (полученного с помощью `Viewport.get_viewport_rid`). После включения `viewport_get_measured_render_time_cpu` и `viewport_get_measured_render_time_gpu` будут возвращать значения больше `0.0` при запросе с заданным `viewport`.

<a id="entry-9ed4ebcde57ddc"></a>

### `viewport_set_msaa_2d(viewport: RID, msaa: int) → void`

Аргумент `msaa` · Перечисление `RenderingServer.ViewportMSAA`

Устанавливает режим сглаживания мультисэмпла для 2D/Canvas на указанном `viewport` RID. Эквивалентно `ProjectSettings.rendering/anti_aliasing/quality/msaa_2d` или `Viewport.msaa_2d`.

<a id="entry-c1a113b6d47d85"></a>

### `viewport_set_msaa_3d(viewport: RID, msaa: int) → void`

Аргумент `msaa` · Перечисление `RenderingServer.ViewportMSAA`

Устанавливает режим сглаживания мультисэмпла для 3D на указанном `viewport` RID. Эквивалентно `ProjectSettings.rendering/anti_aliasing/quality/msaa_3d` или `Viewport.msaa_3d`.

<a id="entry-0354e5577b7277"></a>

### `viewport_set_occlusion_culling_build_quality(quality: int) → void`

Аргумент `quality` · Перечисление `RenderingServer.ViewportOcclusionCullingBuildQuality`

Устанавливает `ProjectSettings.rendering/occlusion_culling/bvh_build_quality` для использования при occlusion culling. Этот параметр является глобальным и не может быть установлен для каждого viewport.

<a id="entry-d5287c740a79e9"></a>

### `viewport_set_occlusion_rays_per_thread(rays_per_thread: int) → void`

Устанавливает `ProjectSettings.rendering/occlusion_culling/occlusion_rays_per_thread` для использования при occlusion culling. Этот параметр является глобальным и не может быть установлен на основе viewport.

<a id="entry-7a338a51888e33"></a>

### `viewport_set_parent_viewport(viewport: RID, parent_viewport: RID) → void`

Устанавливает родительский элемент области просмотра на область просмотра, указанную в RID `parent_viewport`.

<a id="entry-bd3a31b86e575d"></a>

### `viewport_set_positional_shadow_atlas_quadrant_subdivision(viewport: RID, quadrant: int, subdivision: int) → void`

Устанавливает количество подразделений для использования в указанном теневом атласе `quadrant` для omni и spot теней. См. также `Viewport.set_positional_shadow_atlas_quadrant_subdiv`.

<a id="entry-48804d4d3ff8c5"></a>

### `viewport_set_positional_shadow_atlas_size(viewport: RID, size: int, use_16_bits: bool = false) → void`

Устанавливает `size` изображений атласа теней (используемых для всенаправленных и точечных источников света) на области просмотра, указанной в `viewport` RID. Значение округляется до ближайшей степени 2. Если `use_16_bits` равно `true`, используйте 16 бит для карты глубины всенаправленных/точечных теней. Включение этого параметра приводит к снижению точности теней и может привести к появлению теневых угрей, но может привести к повышению производительности на некоторых устройствах.
**Примечание:** Если установлено значение `0`, позиционные тени вообще не будут видны. Это может значительно повысить производительность на слабых системах за счет снижения нагрузки как на ЦП, так и на ГП (поскольку для отрисовки сцены без теней требуется меньше вызовов отрисовки).

<a id="entry-a7ebedbfad40de"></a>

### `viewport_set_render_direct_to_screen(viewport: RID, enabled: bool) → void`

Если `true`, отрисовывать содержимое области просмотра непосредственно на экране. Это позволяет выполнить низкоуровневую оптимизацию, при которой можно пропустить рисование области просмотра в корневой области просмотра. Хотя эта оптимизация может привести к значительному увеличению скорости (особенно на старых устройствах), она достигается ценой удобства использования. Когда это включено, вы не можете читать из области просмотра или из screen_texture. Вы также теряете преимущество определенных настроек окна, таких как различные режимы растяжения. Еще одно последствие, о котором следует знать, заключается в том, что в 2D рендеринг происходит в координатах окна, поэтому если у вас область просмотра в два раза больше размера окна, и вы устанавливаете это, то будет отрисована только та часть, которая помещается в окне, автоматическое масштабирование невозможно, даже если ваша игровая сцена значительно больше размера окна.

<a id="entry-3eacd7b375925f"></a>

### `viewport_set_scaling_3d_mode(viewport: RID, scaling_3d_mode: int) → void`

Аргумент `scaling_3d_mode` · Перечисление `RenderingServer.ViewportScaling3DMode`

Устанавливает режим масштабирования разрешения 3D. Билинейный масштаб рендерит с разным разрешением для либо недостаточной, либо избыточной выборки области просмотра. FidelityFX Super Resolution 1.0, сокращенно FSR, — это технология масштабирования, которая создает высококачественные изображения с высокой частотой кадров с помощью пространственно-чувствительного алгоритма масштабирования. FSR немного дороже билинейного, но обеспечивает значительно более высокое качество изображения. FSR следует использовать везде, где это возможно.

<a id="entry-954f2cbbdb935a"></a>

### `viewport_set_scaling_3d_scale(viewport: RID, scale: float) → void`

Масштабирует буфер 3D-рендеринга на основе размера области просмотра, использует фильтр изображения, указанный в `ViewportScaling3DMode`, для масштабирования выходного изображения до полного размера области просмотра. Значения ниже `1.0` можно использовать для ускорения 3D-рендеринга за счет качества (недостаточная выборка). Значения выше `1.0` допустимы только для билинейного режима и могут использоваться для улучшения качества 3D-рендеринга за счет высокой производительности (суперсэмплинг). См. также `ViewportMSAA` для сглаживания с несколькими выборками, которое значительно дешевле, но сглаживает только края полигонов.
При использовании масштабирования FSR AMD рекомендует предоставлять пользователям следующие значения в качестве предустановленных параметров «Ультра-качество: 0,77», «Качество: 0,67», «Сбалансированное: 0,59», «Производительность: 0,5» вместо предоставления всего масштаба.

<a id="entry-bd73960f3c9077"></a>

### `viewport_set_scenario(viewport: RID, scenario: RID) → void`

Устанавливает сценарий окна просмотра. Сценарий содержит информацию об окружающей среде, атлас отражений и т. д.

<a id="entry-8737befe07c9e1"></a>

### `viewport_set_screen_space_aa(viewport: RID, mode: int) → void`

Аргумент `mode` · Перечисление `RenderingServer.ViewportScreenSpaceAA`

Устанавливает режим сглаживания экранного пространства области просмотра. Эквивалентно `ProjectSettings.rendering/anti_aliasing/quality/screen_space_aa` или `Viewport.screen_space_aa`.

<a id="entry-70e8a65b1a0667"></a>

### `viewport_set_sdf_oversize_and_scale(viewport: RID, oversize: int, scale: int) → void`

Аргумент `oversize` · Перечисление `RenderingServer.ViewportSDFOversize`

Аргумент `scale` · Перечисление `RenderingServer.ViewportSDFScale`

Устанавливает поле расстояния со знаком 2D окна просмотра `ProjectSettings.rendering/2d/sdf/oversize` и `ProjectSettings.rendering/2d/sdf/scale`. Используется при сэмплировании поля расстояния со знаком в шейдерах [CanvasItem](type-CanvasItem.md), а также при столкновении [GPUParticles2D](type-GPUParticles2D.md). Это *не* используется SDFGI в 3D-рендеринге.

<a id="entry-a2ed43cf78bd96"></a>

### `viewport_set_size(viewport: RID, width: int, height: int, view_count: int = 1) → void`

Задает ширину `width` и высоту `height` области просмотра в пикселях. При желании можно установить значение параметра `view_count` для увеличения количества слоев просмотра при стереорендеринге.

<a id="entry-a85a7d0572d483"></a>

### `viewport_set_snap_2d_transforms_to_pixel(viewport: RID, enabled: bool) → void`

Если `true`, преобразования элементов холста (т. е. исходное положение) привязываются к ближайшему пикселю при рендеринге. Это может привести к более четкому виду за счет менее плавного движения, особенно если включено сглаживание [Camera2D](type-Camera2D.md). Эквивалентно `ProjectSettings.rendering/2d/snap/snap_2d_transforms_to_pixel`.

<a id="entry-26f49e85fe9bb3"></a>

### `viewport_set_snap_2d_vertices_to_pixel(viewport: RID, enabled: bool) → void`

Если `true`, вершины элемента холста (т. е. точки полигона) привязываются к ближайшему пикселю при рендеринге. Это может привести к более четкому виду за счет менее плавного движения, особенно если включено сглаживание [Camera2D](type-Camera2D.md). Эквивалентно `ProjectSettings.rendering/2d/snap/snap_2d_vertices_to_pixel`.

<a id="entry-8602a10021e844"></a>

### `viewport_set_texture_mipmap_bias(viewport: RID, mipmap_bias: float) → void`

Влияет на резкость конечной текстуры, считывая значение мипмапа с более низким или более высоким уровнем детализации (также называемое "смещением LOD текстуры"). Отрицательные значения делают текстуры с мипмапами более резкими, но более зернистыми при просмотре с расстояния, в то время как положительные значения делают текстуры с мипмапами более размытыми (даже вблизи). Чтобы получить более резкие текстуры на расстоянии без чрезмерного увеличения зернистости, установите это значение в диапазоне от `-0.75` до `0.0`. Включение временного сглаживания (`ProjectSettings.rendering/anti_aliasing/quality/use_taa`) может помочь уменьшить зернистость, видимую при использовании отрицательного смещения мипмапа.
**Примечание:** Когда режим 3D-масштабирования установлен на FSR 1.0, это значение используется для регулировки автоматического смещения мипмапа, которое рассчитывается внутренне на основе коэффициента масштабирования. Формула для этого: `-log2(1.0 / scale) + mipmap_bias`.
**Примечание:** Этот метод поддерживается только в рендерерах Forward+ и Mobile, а не в Compatibility. В Compatibility этот метод всегда обрабатывается так, как если бы `mipmap_bias` был установлен на `0.0`.

<a id="entry-ccbf6907562069"></a>

### `viewport_set_transparent_background(viewport: RID, enabled: bool) → void`

Если `true`, область просмотра делает свой фон прозрачным.

<a id="entry-63c5dbcd9f5d01"></a>

### `viewport_set_update_mode(viewport: RID, update_mode: int) → void`

Аргумент `update_mode` · Перечисление `RenderingServer.ViewportUpdateMode`

Устанавливает, когда следует обновлять область просмотра.

<a id="entry-5cb6808d7e5d11"></a>

### `viewport_set_use_debanding(viewport: RID, enable: bool) → void`

Эквивалентно `Viewport.use_debanding`. См. также `ProjectSettings.rendering/anti_aliasing/quality/use_debanding`.

<a id="entry-513f7025bbeb5d"></a>

### `viewport_set_use_hdr_2d(viewport: RID, enabled: bool) → void`

Если `true`, 2D-рендеринг будет использовать буфер кадров в формате RGBA16 с высоким динамическим диапазоном (HDR). Кроме того, 2D-рендеринг будет выполняться на линейных значениях и будет преобразован с использованием соответствующей функции преобразования непосредственно перед выводом на экран (если Viewport подключен к экрану).
На практике это означает, что конечный результат Viewport не будет ограничен диапазоном `0-1` и может использоваться в 3D-рендеринге без корректировки цветового кодирования. Это позволяет 2D-рендерингу использовать преимущества эффектов, требующих высокого динамического диапазона (например, 2D-свечение), а также существенно улучшает внешний вид эффектов, требующих высокодетализированных градиентов. Этот параметр имеет тот же эффект, что и `Viewport.use_hdr_2d`.

<a id="entry-f9647ef2a5d717"></a>

### `viewport_set_use_occlusion_culling(viewport: RID, enable: bool) → void`

Если `true`, включает occlusion culling на указанном окне просмотра. Эквивалентно `ProjectSettings.rendering/occlusion_culling/use_occlusion_culling`.

<a id="entry-f36f16555aa483"></a>

### `viewport_set_use_taa(viewport: RID, enable: bool) → void`

Если `true`, использовать временное сглаживание. Эквивалентно `ProjectSettings.rendering/anti_aliasing/quality/use_taa` или `Viewport.use_taa`.

<a id="entry-3b31f1443fa359"></a>

### `viewport_set_use_xr(viewport: RID, use_xr: bool) → void`

Если `true`, область просмотра использует технологии дополненной или виртуальной реальности. См. [XRInterface](type-XRInterface.md).

<a id="entry-73586e36834d9d"></a>

### `viewport_set_vrs_mode(viewport: RID, mode: int) → void`

Аргумент `mode` · Перечисление `RenderingServer.ViewportVRSMode`

Устанавливает режим Variable Rate Shading (VRS) для области просмотра. Если графический процессор не поддерживает VRS, это свойство игнорируется. Эквивалентно `ProjectSettings.rendering/vrs/mode`.

<a id="entry-54e6176e5f2335"></a>

### `viewport_set_vrs_texture(viewport: RID, texture: RID) → void`

Текстура, используемая, когда режим VRS установлен на `RenderingServer.VIEWPORT_VRS_TEXTURE`. Эквивалентно `ProjectSettings.rendering/vrs/texture`.

<a id="entry-377894894459be"></a>

### `viewport_set_vrs_update_mode(viewport: RID, mode: int) → void`

Аргумент `mode` · Перечисление `RenderingServer.ViewportVRSUpdateMode`

Устанавливает режим обновления для Variable Rate Shading (VRS) для области просмотра. VRS требует, чтобы входная текстура была преобразована в формат, используемый методом VRS, поддерживаемым оборудованием. Режим обновления определяет, как часто это происходит. Если графический процессор не поддерживает VRS или VRS не включен, это свойство игнорируется.
Если установлено значение `RenderingServer.VIEWPORT_VRS_UPDATE_ONCE`, входная текстура копируется один раз, а режим изменяется на `RenderingServer.VIEWPORT_VRS_UPDATE_DISABLED`.

<a id="entry-d13186ef97b57d"></a>

### `visibility_notifier_create() → RID`

Создает новый объект уведомителя 3D-видимости и добавляет его в RenderingServer. К нему можно получить доступ с помощью возвращаемого RID. Этот RID будет использоваться во всех функциях RenderingServer `visibility_notifier_*`.
После завершения работы с RID вам нужно будет освободить RID с помощью метода RenderingServer `free_rid`.
Чтобы разместить в сцене, прикрепите этот уведомитель к экземпляру с помощью `instance_set_base`, используя возвращаемый RID.
**Примечание:** Эквивалентный узел — [VisibleOnScreenNotifier3D](type-VisibleOnScreenNotifier3D.md).

<a id="entry-6050bbb9b83ded"></a>

### `visibility_notifier_set_aabb(notifier: RID, aabb: AABB) → void`

Устанавливает AABB указанного уведомителя о видимости (Visibility Notifier).

<a id="entry-9b8c4f22486866"></a>

### `visibility_notifier_set_callbacks(notifier: RID, enter_callable: Callable, exit_callable: Callable) → void`

Задает методы, которые будут вызываться при входе или выходе элемента, отправляющего уведомление или исчезает из поля зрения.

<a id="entry-905f27145f943a"></a>

### `voxel_gi_allocate_data(voxel_gi: RID, to_cell_xform: Transform3D, aabb: AABB, octree_size: Vector3i, octree_cells: PackedByteArray, data_cells: PackedByteArray, distance_field: PackedByteArray, level_counts: PackedInt32Array) → void`

Выделяет и инициализирует данные воксельного глобального освещения (Voxel Gl) для указанного RID `voxel_gi`. `octree_cells` должно быть кратно 32. `octree_cells` должно быть вдвое больше размера `data_cells`. Выделенные данные можно будет получить позже, используя различные методы `voxel_gi_get_*`.

<a id="entry-9c1fa23e80071d"></a>

### `voxel_gi_create() → RID`

Создает новый объект глобального освещения на основе вокселей и добавляет его в RenderingServer. К нему можно получить доступ с помощью возвращаемого RID. Этот RID будет использоваться во всех функциях RenderingServer `voxel_gi_*`.
После завершения работы с RID вам нужно будет освободить RID с помощью метода RenderingServer `free_rid`.
**Примечание:** Эквивалентный узел — [VoxelGI](type-VoxelGI.md).

<a id="entry-00c8a8ebc9a299"></a>

### `voxel_gi_get_data_cells(voxel_gi: RID) → PackedByteArray`

Модификаторы `const`

Возвращает ячейки данных для указанного экземпляра данных voxel GI. См. также `voxel_gi_allocate_data`.

<a id="entry-ed57aae7df0a42"></a>

### `voxel_gi_get_distance_field(voxel_gi: RID) → PackedByteArray`

Модификаторы `const`

Возвращает данные поля расстояний для указанного экземпляра данных глобального освещения вокселей. См. также `voxel_gi_allocate_data`.

<a id="entry-91f6e1a2358768"></a>

### `voxel_gi_get_level_counts(voxel_gi: RID) → PackedInt32Array`

Модификаторы `const`

Возвращает количество уровней для указанного экземпляра данных глобального освещения вокселей. См. также `voxel_gi_allocate_data`.

<a id="entry-d2748b5af24c0b"></a>

### `voxel_gi_get_octree_cells(voxel_gi: RID) → PackedByteArray`

Модификаторы `const`

Возвращает данные ячеек октодерева для указанного экземпляра данных воксельного глобального освещения. См. также `voxel_gi_allocate_data`.

<a id="entry-c96823d23c2828"></a>

### `voxel_gi_get_octree_size(voxel_gi: RID) → Vector3i`

Модификаторы `const`

Возвращает размер октодерева для указанного экземпляра данных воксельного глобального освещения, который соответствует количеству подразделений на ось. Это можно увидеть в редакторе, наведя курсор на кнопку **Bake VoxelGI** в верхней части окна просмотра 3D-редактора, когда выбран узел [VoxelGI](type-VoxelGI.md), и посмотрев на поле **Subdivisions** во всплывающей подсказке.

<a id="entry-0e1224e4314ec8"></a>

### `voxel_gi_get_to_cell_xform(voxel_gi: RID) → Transform3D`

Модификаторы `const`

Возвращает преобразование в пространство ячеек для указанного экземпляра данных глобального освещения вокселей. См. также `voxel_gi_allocate_data`.

<a id="entry-c7a50aa534995d"></a>

### `voxel_gi_set_baked_exposure_normalization(voxel_gi: RID, baked_exposure: float) → void`

Используется для информирования рендерера о том, какое значение нормализации экспозиции использовалось при запекании voxel gi. Это значение будет использоваться и модулироваться во время выполнения, чтобы гарантировать, что voxel gi поддерживает постоянный уровень экспозиции, даже если нормализация экспозиции всей сцены изменяется во время выполнения. Для получения дополнительной информации см. `camera_attributes_set_exposure`.

<a id="entry-6bf4671e64c4d6"></a>

### `voxel_gi_set_bias(voxel_gi: RID, bias: float) → void`

Устанавливает значение `VoxelGIData.bias` для использования в [RID](type-RID.md) указанного `voxel_gi`.

<a id="entry-3b62c82dd9e269"></a>

### `voxel_gi_set_dynamic_range(voxel_gi: RID, range: float) → void`

Устанавливает значение `VoxelGIData.dynamic_range` для использования в [RID](type-RID.md) указанного `voxel_gi`.

<a id="entry-0924efd41c6701"></a>

### `voxel_gi_set_energy(voxel_gi: RID, energy: float) → void`

Устанавливает значение `VoxelGIData.energy` для использования в [RID](type-RID.md) указанного `voxel_gi`.

<a id="entry-1f994cc2334f28"></a>

### `voxel_gi_set_interior(voxel_gi: RID, enable: bool) → void`

Устанавливает значение `VoxelGIData.interior` для использования в [RID](type-RID.md) указанного `voxel_gi`.

<a id="entry-c39828cd082bc4"></a>

### `voxel_gi_set_normal_bias(voxel_gi: RID, bias: float) → void`

Устанавливает значение `VoxelGIData.normal_bias` для использования в [RID](type-RID.md) указанного `voxel_gi`.

<a id="entry-493dba9637d746"></a>

### `voxel_gi_set_propagation(voxel_gi: RID, amount: float) → void`

Устанавливает значение `VoxelGIData.propagation` для использования в [RID](type-RID.md) указанного `voxel_gi`.

<a id="entry-df99918d6a7c9b"></a>

### `voxel_gi_set_quality(quality: int) → void`

Аргумент `quality` · Перечисление `RenderingServer.VoxelGIQuality`

Устанавливает значение `ProjectSettings.rendering/global_illumination/voxel_gi/quality` для использования при рендеринге. Этот параметр является глобальным и не может быть установлен на основе VoxelGI.

<a id="entry-cdfa08c3fe7bb5"></a>

### `voxel_gi_set_use_two_bounces(voxel_gi: RID, enable: bool) → void`

Устанавливает значение `VoxelGIData.use_two_bounces` для использования в [RID](type-RID.md) указанного `voxel_gi`.

## Свойства

<a id="entry-2070e6ba66e006"></a>

### `render_loop_enabled`

Тип `bool` · Запись `set_render_loop_enabled` · Чтение `is_render_loop_enabled`

Если `false`, отключает рендеринг полностью, но логика движка все еще обрабатывается. Вы можете вызвать `force_draw`, чтобы нарисовать кадр даже при отключенном рендеринге.

## Сигналы

<a id="entry-98a0ea874a7e89"></a>

### `frame_post_draw()`

Вызывается в конце кадра, после того как RenderingServer завершил обновление всех Viewports.

<a id="entry-5de4685f6887af"></a>

### `frame_pre_draw()`

Вызывается в начале кадра, до того, как RenderingServer обновит все Viewports (области просмотра).

## Константы и перечисления

<a id="entry-018c93d0769fdc"></a>

### `NO_INDEX_ARRAY`

Значение `-1`

Отмечает ошибку, показывающую, что массив индексов пуст.

<a id="entry-888a1835aa573e"></a>

### `ARRAY_WEIGHTS_SIZE`

Значение `4`

Количество грузов/костей на вершину.

<a id="entry-7123c96305b693"></a>

### `CANVAS_ITEM_Z_MIN`

Значение `-4096`

Минимальный Z-слой для элементов холста.

<a id="entry-7d6bdb74138753"></a>

### `CANVAS_ITEM_Z_MAX`

Значение `4096`

Максимальный Z-слой для элементов холста.

<a id="entry-eb467a5bcca433"></a>

### `CANVAS_LAYER_MIN`

Значение `-2147483648`

Минимальный слой холста.

<a id="entry-6d95a156b9e971"></a>

### `CANVAS_LAYER_MAX`

Значение `2147483647`

Максимальный слой холста.

<a id="entry-bab05845d1f78d"></a>

### `MAX_GLOW_LEVELS`

Значение `7`

Максимальное количество уровней свечения, которые можно использовать с эффектом постобработки свечения.

<a id="entry-7a572727de3768"></a>

### `MAX_CURSORS`

Значение `8`

**deprecated** Эта константа не используется движком.

<a id="entry-86f09f70570401"></a>

### `MAX_2D_DIRECTIONAL_LIGHTS`

Значение `8`

Максимальное количество направленных источников света, которые можно визуализировать в 2D-режиме в заданное время.

<a id="entry-9a3f236d0fc14c"></a>

### `MAX_MESH_SURFACES`

Значение `256`

Максимальное количество поверхностей, которое может иметь сетка.

<a id="entry-2499b441b82c7c"></a>

### `TEXTURE_TYPE_2D`

Значение `0` · Перечисление `TextureType`

2D текстура.

<a id="entry-5bf65d56cc02d6"></a>

### `TEXTURE_TYPE_LAYERED`

Значение `1` · Перечисление `TextureType`

Многослойная текстура.

<a id="entry-4db99c887f4b12"></a>

### `TEXTURE_TYPE_3D`

Значение `2` · Перечисление `TextureType`

3D текстура.

<a id="entry-757be6611f8ef9"></a>

### `TEXTURE_LAYERED_2D_ARRAY`

Значение `0` · Перечисление `TextureLayeredType`

Массив 2-мерных текстур (см. [Texture2DArray](type-Texture2DArray.md)).

<a id="entry-e2c6c9bb8810a4"></a>

### `TEXTURE_LAYERED_CUBEMAP`

Значение `1` · Перечисление `TextureLayeredType`

Текстура кубической карты (см. [Cubemap](type-Cubemap.md)).

<a id="entry-22b30746ea3fcc"></a>

### `TEXTURE_LAYERED_CUBEMAP_ARRAY`

Значение `2` · Перечисление `TextureLayeredType`

Массив текстур кубической карты (см. [CubemapArray](type-CubemapArray.md)).

<a id="entry-8911c450b3495d"></a>

### `CUBEMAP_LAYER_LEFT`

Значение `0` · Перечисление `CubeMapLayer`

Левая грань [Cubemap](type-Cubemap.md).

<a id="entry-a2267f4848196c"></a>

### `CUBEMAP_LAYER_RIGHT`

Значение `1` · Перечисление `CubeMapLayer`

Правая грань [Cubemap](type-Cubemap.md).

<a id="entry-cf8aa636608376"></a>

### `CUBEMAP_LAYER_BOTTOM`

Значение `2` · Перечисление `CubeMapLayer`

Нижняя грань [Cubemap](type-Cubemap.md).

<a id="entry-2e7b7beb5f0231"></a>

### `CUBEMAP_LAYER_TOP`

Значение `3` · Перечисление `CubeMapLayer`

Верхняя грань [Cubemap](type-Cubemap.md).

<a id="entry-2718de8c4a5ff8"></a>

### `CUBEMAP_LAYER_FRONT`

Значение `4` · Перечисление `CubeMapLayer`

Передняя грань [Cubemap](type-Cubemap.md).

<a id="entry-1335fc8dc07a2f"></a>

### `CUBEMAP_LAYER_BACK`

Значение `5` · Перечисление `CubeMapLayer`

Задняя грань [Cubemap](type-Cubemap.md).

<a id="entry-a33b10eb6c32aa"></a>

### `TEXTURE_DRAWABLE_FORMAT_RGBA8`

Значение `0` · Перечисление `TextureDrawableFormat`

Текстурный формат OpenGL RGBA, состоящий из четырех компонентов, каждый с 8-битной глубиной цвета.

<a id="entry-8f47e298d15789"></a>

### `TEXTURE_DRAWABLE_FORMAT_RGBA8_SRGB`

Значение `1` · Перечисление `TextureDrawableFormat`

Текстурный формат OpenGL RGBA с четырьмя компонентами, каждый с 8-битной глубиной цвета.
При отрисовке выполняется преобразование цветового пространства sRGB в линейное.

<a id="entry-3c19b347379f15"></a>

### `TEXTURE_DRAWABLE_FORMAT_RGBAH`

Значение `2` · Перечисление `TextureDrawableFormat`

Текстурный формат OpenGL GL_RGBA16F, состоящий из четырех компонентов, каждый из которых представляет собой 16-битное значение с плавающей запятой "половинной точности".

<a id="entry-0ece3d134cc181"></a>

### `TEXTURE_DRAWABLE_FORMAT_RGBAF`

Значение `3` · Перечисление `TextureDrawableFormat`

Текстурный формат OpenGL GL_RGBA32F, состоящий из четырех компонентов, каждый из которых представляет собой 32-битное значение с плавающей запятой.

<a id="entry-1b3e7460016621"></a>

### `SHADER_SPATIAL`

Значение `0` · Перечисление `ShaderMode`

Шейдер — это 3D-шейдер.

<a id="entry-596bb2ff915c4c"></a>

### `SHADER_CANVAS_ITEM`

Значение `1` · Перечисление `ShaderMode`

Шейдер — это 2D-шейдер.

<a id="entry-dae5e24451b3fb"></a>

### `SHADER_PARTICLES`

Значение `2` · Перечисление `ShaderMode`

Shader — шейдер частиц (может использоваться как в 2D, так и в 3D).

<a id="entry-1050627cd6573b"></a>

### `SHADER_SKY`

Значение `3` · Перечисление `ShaderMode`

Шейдер — это 3D-шейдер неба.

<a id="entry-0add3f5e0b0686"></a>

### `SHADER_FOG`

Значение `4` · Перечисление `ShaderMode`

Шейдер — это 3D-шейдер тумана.

<a id="entry-e6ed993af47b05"></a>

### `SHADER_TEXTURE_BLIT`

Значение `5` · Перечисление `ShaderMode`

Shader — это шейдер texture_blit.

<a id="entry-4b0ea30ff3d57c"></a>

### `SHADER_MAX`

Значение `6` · Перечисление `ShaderMode`

Представляет размер перечисления `ShaderMode`.

<a id="entry-cabd2732413b35"></a>

### `MATERIAL_RENDER_PRIORITY_MIN`

Значение `-128`

Минимальный приоритет рендеринга всех материалов.

<a id="entry-3a398ad1a60c97"></a>

### `MATERIAL_RENDER_PRIORITY_MAX`

Значение `127`

Максимальный приоритет рендеринга всех материалов.

<a id="entry-99a3b75a488ba3"></a>

### `ARRAY_VERTEX`

Значение `0` · Перечисление `ArrayType`

Массив — это массив позиций вершин.

<a id="entry-57cb1fc55e7a62"></a>

### `ARRAY_NORMAL`

Значение `1` · Перечисление `ArrayType`

Массив — это обычный массив.

<a id="entry-533cda6386b86d"></a>

### `ARRAY_TANGENT`

Значение `2` · Перечисление `ArrayType`

Массив является касательным массивом.

<a id="entry-fcbb9c0811d12c"></a>

### `ARRAY_COLOR`

Значение `3` · Перечисление `ArrayType`

Массив — это массив цветов вершин.

<a id="entry-7dc4dfe82cd1e0"></a>

### `ARRAY_TEX_UV`

Значение `4` · Перечисление `ArrayType`

Массив представляет собой массив UV-координат.

<a id="entry-1f0c22e9779d30"></a>

### `ARRAY_TEX_UV2`

Значение `5` · Перечисление `ArrayType`

Массив представляет собой массив UV-координат для второго набора UV-координат.

<a id="entry-c57a029a645545"></a>

### `ARRAY_CUSTOM0`

Значение `6` · Перечисление `ArrayType`

Массив — это пользовательский массив данных для первого набора пользовательских данных.

<a id="entry-d963642d73bab2"></a>

### `ARRAY_CUSTOM1`

Значение `7` · Перечисление `ArrayType`

Массив — это пользовательский массив данных для второго набора пользовательских данных.

<a id="entry-0a9409f1ba5431"></a>

### `ARRAY_CUSTOM2`

Значение `8` · Перечисление `ArrayType`

Массив — это пользовательский массив данных для третьего набора пользовательских данных.

<a id="entry-4eb095a091e40f"></a>

### `ARRAY_CUSTOM3`

Значение `9` · Перечисление `ArrayType`

Массив — это пользовательский массив данных для четвертого набора пользовательских данных.

<a id="entry-3e9f184e2429ed"></a>

### `ARRAY_BONES`

Значение `10` · Перечисление `ArrayType`

Массив содержит информацию о костях.

<a id="entry-33468d499729f4"></a>

### `ARRAY_WEIGHTS`

Значение `11` · Перечисление `ArrayType`

Массив — это информация о весе.

<a id="entry-5f2921e935d9b4"></a>

### `ARRAY_INDEX`

Значение `12` · Перечисление `ArrayType`

Массив — это индексный массив.

<a id="entry-edd8159b8ac0c3"></a>

### `ARRAY_MAX`

Значение `13` · Перечисление `ArrayType`

Представляет размер перечисления `ArrayType`.

<a id="entry-8f1290b1353b32"></a>

### `ARRAY_CUSTOM_COUNT`

Значение `4`

Количество доступных пользовательских массивов данных (`ARRAY_CUSTOM0`, `ARRAY_CUSTOM1`, `ARRAY_CUSTOM2`, `ARRAY_CUSTOM3`).

<a id="entry-102c106c0edad0"></a>

### `ARRAY_CUSTOM_RGBA8_UNORM`

Значение `0` · Перечисление `ArrayCustomFormat`

Пользовательский массив данных содержит 8-битные на канал данные о цвете красный/зеленый/синий/альфа. Значения нормализованы, беззнаковые с плавающей точкой в диапазоне `[0.0, 1.0]`.

<a id="entry-46881369bc6fff"></a>

### `ARRAY_CUSTOM_RGBA8_SNORM`

Значение `1` · Перечисление `ArrayCustomFormat`

Пользовательский массив данных содержит 8-битные на канал данные о цвете красный/зеленый/синий/альфа. Значения нормализованы, знаковые с плавающей точкой в диапазоне `[-1.0, 1.0]`.

<a id="entry-d74fe34bc27235"></a>

### `ARRAY_CUSTOM_RG_HALF`

Значение `2` · Перечисление `ArrayCustomFormat`

Пользовательский массив данных содержит 16-битные данные о красном/зеленом цвете на канал. Значения являются числами с плавающей точкой с половинной точностью.

<a id="entry-d2b7a9ed1527b3"></a>

### `ARRAY_CUSTOM_RGBA_HALF`

Значение `3` · Перечисление `ArrayCustomFormat`

Пользовательский массив данных содержит 16-битные на канал данные о цвете красный/зеленый/синий/альфа. Значения являются числами с плавающей точкой с половинной точностью.

<a id="entry-2ed9062ae5ba31"></a>

### `ARRAY_CUSTOM_R_FLOAT`

Значение `4` · Перечисление `ArrayCustomFormat`

Пользовательский массив данных содержит 32-битные данные красного цвета на канал. Значения являются числами с плавающей точкой одинарной точности.

<a id="entry-000806a5ec553d"></a>

### `ARRAY_CUSTOM_RG_FLOAT`

Значение `5` · Перечисление `ArrayCustomFormat`

Пользовательский массив данных содержит 32-битные на канал данные красного/зеленого цвета. Значения являются числами с плавающей точкой одинарной точности.

<a id="entry-373fde1e40e268"></a>

### `ARRAY_CUSTOM_RGB_FLOAT`

Значение `6` · Перечисление `ArrayCustomFormat`

Пользовательский массив данных содержит 32-битные данные о красном/зеленом/синем цвете на канал. Значения являются числами с плавающей точкой одинарной точности.

<a id="entry-b019d23a51fd01"></a>

### `ARRAY_CUSTOM_RGBA_FLOAT`

Значение `7` · Перечисление `ArrayCustomFormat`

Пользовательский массив данных содержит 32-битные на канал данные о цвете красный/зеленый/синий/альфа. Значения являются числами с плавающей точкой одинарной точности.

<a id="entry-2022b7d340bdfe"></a>

### `ARRAY_CUSTOM_MAX`

Значение `8` · Перечисление `ArrayCustomFormat`

Представляет размер перечисления `ArrayCustomFormat`.

<a id="entry-d34cb9f77fc06a"></a>

### `ARRAY_FORMAT_VERTEX`

Значение `1` · Перечисление `ArrayFormat` · Битовая маска `true`

Флаг, используемый для обозначения массива позиций вершин.

<a id="entry-767a1705dba3ff"></a>

### `ARRAY_FORMAT_NORMAL`

Значение `2` · Перечисление `ArrayFormat` · Битовая маска `true`

Флаг, используемый для обозначения обычного массива.

<a id="entry-6b11fe08071e3b"></a>

### `ARRAY_FORMAT_TANGENT`

Значение `4` · Перечисление `ArrayFormat` · Битовая маска `true`

Флаг, используемый для обозначения касательного массива.

<a id="entry-1f8c97cd411f39"></a>

### `ARRAY_FORMAT_COLOR`

Значение `8` · Перечисление `ArrayFormat` · Битовая маска `true`

Флаг, используемый для обозначения массива цветов вершин.

<a id="entry-7582bd6b13e73b"></a>

### `ARRAY_FORMAT_TEX_UV`

Значение `16` · Перечисление `ArrayFormat` · Битовая маска `true`

Флаг, используемый для обозначения массива UV-координат.

<a id="entry-038b9f09c89862"></a>

### `ARRAY_FORMAT_TEX_UV2`

Значение `32` · Перечисление `ArrayFormat` · Битовая маска `true`

Флаг, используемый для обозначения массива UV-координат для вторых UV-координат.

<a id="entry-1a0d62379a184c"></a>

### `ARRAY_FORMAT_CUSTOM0`

Значение `64` · Перечисление `ArrayFormat` · Битовая маска `true`

Флаг, используемый для маркировки массива пользовательских данных по вершинам для первого набора пользовательских данных.

<a id="entry-035aac93f82a3a"></a>

### `ARRAY_FORMAT_CUSTOM1`

Значение `128` · Перечисление `ArrayFormat` · Битовая маска `true`

Флаг, используемый для маркировки массива пользовательских данных по вершинам для второго набора пользовательских данных.

<a id="entry-ac6c44db731773"></a>

### `ARRAY_FORMAT_CUSTOM2`

Значение `256` · Перечисление `ArrayFormat` · Битовая маска `true`

Флаг, используемый для маркировки массива пользовательских данных по вершинам для третьего набора пользовательских данных.

<a id="entry-1c430ebaad7740"></a>

### `ARRAY_FORMAT_CUSTOM3`

Значение `512` · Перечисление `ArrayFormat` · Битовая маска `true`

Флаг, используемый для маркировки массива пользовательских данных по вершинам для четвертого набора пользовательских данных.

<a id="entry-04d616afa93248"></a>

### `ARRAY_FORMAT_BONES`

Значение `1024` · Перечисление `ArrayFormat` · Битовая маска `true`

Флаг, используемый для маркировки массива информации о костях.

<a id="entry-4c4f1d5a115402"></a>

### `ARRAY_FORMAT_WEIGHTS`

Значение `2048` · Перечисление `ArrayFormat` · Битовая маска `true`

Флаг, используемый для обозначения массива весов.

<a id="entry-c064fca2d99606"></a>

### `ARRAY_FORMAT_INDEX`

Значение `4096` · Перечисление `ArrayFormat` · Битовая маска `true`

Флаг, используемый для обозначения индексного массива.

<a id="entry-5fae945efb9050"></a>

### `ARRAY_FORMAT_BLEND_SHAPE_MASK`

Значение `7` · Перечисление `ArrayFormat` · Битовая маска `true`

Маска каналов сетки разрешена в смешанных формах.

<a id="entry-b6a49c611f55f4"></a>

### `ARRAY_FORMAT_CUSTOM_BASE`

Значение `13` · Перечисление `ArrayFormat` · Битовая маска `true`

Сдвиг первого пользовательского канала.

<a id="entry-142c4ddddfad10"></a>

### `ARRAY_FORMAT_CUSTOM_BITS`

Значение `3` · Перечисление `ArrayFormat` · Битовая маска `true`

Количество бит формата на пользовательский канал. См. `ArrayCustomFormat`.

<a id="entry-b73f242b9015f1"></a>

### `ARRAY_FORMAT_CUSTOM0_SHIFT`

Значение `13` · Перечисление `ArrayFormat` · Битовая маска `true`

Величина сдвига `ArrayCustomFormat` для индекса пользовательского канала 0.

<a id="entry-04fd4f58b7aff2"></a>

### `ARRAY_FORMAT_CUSTOM1_SHIFT`

Значение `16` · Перечисление `ArrayFormat` · Битовая маска `true`

Величина сдвига `ArrayCustomFormat` для индекса пользовательского канала 1.

<a id="entry-d77d25be5ea7ef"></a>

### `ARRAY_FORMAT_CUSTOM2_SHIFT`

Значение `19` · Перечисление `ArrayFormat` · Битовая маска `true`

Величина сдвига `ArrayCustomFormat` для индекса пользовательского канала 2.

<a id="entry-f8d10b6e88c051"></a>

### `ARRAY_FORMAT_CUSTOM3_SHIFT`

Значение `22` · Перечисление `ArrayFormat` · Битовая маска `true`

Величина сдвига `ArrayCustomFormat` для индекса пользовательского канала 3.

<a id="entry-c2c7a23e17145a"></a>

### `ARRAY_FORMAT_CUSTOM_MASK`

Значение `7` · Перечисление `ArrayFormat` · Битовая маска `true`

Маска битов пользовательского формата для каждого пользовательского канала. Должна быть сдвинута на одну из констант SHIFT. См. `ArrayCustomFormat`.

<a id="entry-ffd6c8f70468b3"></a>

### `ARRAY_COMPRESS_FLAGS_BASE`

Значение `25` · Перечисление `ArrayFormat` · Битовая маска `true`

Сдвиг первого флага сжатия. Флаги сжатия должны быть переданы в `ArrayMesh.add_surface_from_arrays` и `SurfaceTool.commit`.

<a id="entry-2bc54a4dd595e7"></a>

### `ARRAY_FLAG_USE_2D_VERTICES`

Значение `33554432` · Перечисление `ArrayFormat` · Битовая маска `true`

Флаг, используемый для обозначения того, что массив содержит 2D вершины.

<a id="entry-f1047587086969"></a>

### `ARRAY_FLAG_USE_DYNAMIC_UPDATE`

Значение `67108864` · Перечисление `ArrayFormat` · Битовая маска `true`

Флаг, используемый для обозначения того, что данные сетки будут использовать `GL_DYNAMIC_DRAW` на GLES. Не используется на Vulkan.

<a id="entry-4f1aba49e09c4c"></a>

### `ARRAY_FLAG_USE_8_BONE_WEIGHTS`

Значение `134217728` · Перечисление `ArrayFormat` · Битовая маска `true`

Флаг, используемый для обозначения того, что массив использует 8 весов костей вместо 4.

<a id="entry-dbae739872e7a9"></a>

### `ARRAY_FLAG_USES_EMPTY_VERTEX_ARRAY`

Значение `268435456` · Перечисление `ArrayFormat` · Битовая маска `true`

Флаг, используемый для обозначения того, что сетка не имеет массива вершин и вместо этого будет выводить положения вершин в шейдере с использованием индексов и другой информации.

<a id="entry-8fb94f53a6b44f"></a>

### `ARRAY_FLAG_COMPRESS_ATTRIBUTES`

Значение `536870912` · Перечисление `ArrayFormat` · Битовая маска `true`

Флаг, используемый для обозначения того, что сетка использует сжатые атрибуты (вершины, нормали, касательные, UV). Когда включена эта форма сжатия, позиции вершин будут упакованы в атрибут RGBA16UNORM и масштабированы в вершинном шейдере. Нормаль и касательная будут упакованы в RG16UNORM, представляющий ось, и 16-битное число с плавающей точкой, сохраненное в A-канале вершины. UV будут использовать 16-битные нормализованные числа с плавающей точкой вместо полных 32-битных знаковых чисел с плавающей точкой. При использовании этого режима сжатия необходимо использовать либо для вершины, нормали и касательные, либо только вершины. Вы не можете использовать нормали без касательных. Импортеры автоматически включат это сжатие, если смогут.

<a id="entry-7d0c096faa9932"></a>

### `ARRAY_FLAG_FORMAT_VERSION_BASE`

Значение `35` · Перечисление `ArrayFormat` · Битовая маска `true`

Флаг, используемый для обозначения начала битов, используемых для хранения версии сетки.

<a id="entry-f1d15fac1b3c11"></a>

### `ARRAY_FLAG_FORMAT_VERSION_SHIFT`

Значение `35` · Перечисление `ArrayFormat` · Битовая маска `true`

Флаг, используемый для сдвига формата сетки int с целью приведения версии к младшим разрядам.

<a id="entry-c8eb9f0ef33dd2"></a>

### `ARRAY_FLAG_FORMAT_VERSION_1`

Значение `0` · Перечисление `ArrayFormat` · Битовая маска `true`

Флаг, используемый для записи формата, использовавшегося в предыдущих версиях сетки до введения новой версии.

<a id="entry-514930b91f1b9f"></a>

### `ARRAY_FLAG_FORMAT_VERSION_2`

Значение `34359738368` · Перечисление `ArrayFormat` · Битовая маска `true`

Флаг, используемый для записи второй итерации флага версии сетки. Основное различие между этим и `ARRAY_FLAG_FORMAT_VERSION_1` заключается в том, что эта версия поддерживает `ARRAY_FLAG_COMPRESS_ATTRIBUTES`, и в этой версии позиции вершин де-чередуются из нормалей и касательных.

<a id="entry-c5de074592a455"></a>

### `ARRAY_FLAG_FORMAT_CURRENT_VERSION`

Значение `34359738368` · Перечисление `ArrayFormat` · Битовая маска `true`

Флаг, используемый для записи текущей версии, которую ожидает движок. В настоящее время это то же самое, что и `ARRAY_FLAG_FORMAT_VERSION_2`.

<a id="entry-08d00d754d5794"></a>

### `ARRAY_FLAG_FORMAT_VERSION_MASK`

Значение `255` · Перечисление `ArrayFormat` · Битовая маска `true`

Флаг, используемый для изоляции битов, используемых для версии сетки, после использования `ARRAY_FLAG_FORMAT_VERSION_SHIFT` для их смещения на место.

<a id="entry-d9159b8f1f0fe3"></a>

### `PRIMITIVE_POINTS`

Значение `0` · Перечисление `PrimitiveType`

Примитив для рисования состоящий из точек.

<a id="entry-dd7da14bcb5e98"></a>

### `PRIMITIVE_LINES`

Значение `1` · Перечисление `PrimitiveType`

Примитив для рисования состоящий из линий.

<a id="entry-93d5aab7663c3f"></a>

### `PRIMITIVE_LINE_STRIP`

Значение `2` · Перечисление `PrimitiveType`

Примитив для рисования состоит из полосы линий от начала до конца.

<a id="entry-a671140c95a363"></a>

### `PRIMITIVE_TRIANGLES`

Значение `3` · Перечисление `PrimitiveType`

Примитивный рисунок состоящий из треугольников.

<a id="entry-fc877d4c949311"></a>

### `PRIMITIVE_TRIANGLE_STRIP`

Значение `4` · Перечисление `PrimitiveType`

Примитив для рисования состоящий из полосы треугольников (последние 3 вершины всегда объединяются, образуя треугольник).

<a id="entry-e0bd646465de98"></a>

### `PRIMITIVE_MAX`

Значение `5` · Перечисление `PrimitiveType`

Представляет размер перечисления `PrimitiveType`.

<a id="entry-c8da0ab10a488d"></a>

### `BLEND_SHAPE_MODE_NORMALIZED`

Значение `0` · Перечисление `BlendShapeMode`

Формы смешивания нормализованы.

<a id="entry-7a35b1eb95b1b8"></a>

### `BLEND_SHAPE_MODE_RELATIVE`

Значение `1` · Перечисление `BlendShapeMode`

Формы смешивания определяются относительно базового веса.

<a id="entry-134493e54d435e"></a>

### `MULTIMESH_TRANSFORM_2D`

Значение `0` · Перечисление `MultimeshTransformFormat`

Используйте [Transform2D](type-Transform2D.md) для хранения преобразования MultiMesh.

<a id="entry-28d2defc35b415"></a>

### `MULTIMESH_TRANSFORM_3D`

Значение `1` · Перечисление `MultimeshTransformFormat`

Используйте [Transform3D](type-Transform3D.md) для сохранения преобразования MultiMesh.

<a id="entry-61a52efc188646"></a>

### `MULTIMESH_INTERP_QUALITY_FAST`

Значение `0` · Перечисление `MultimeshPhysicsInterpolationQuality`

Интерполяция физики MultiMesh отдает предпочтение скорости, а не качеству.

<a id="entry-a97a8d60e04498"></a>

### `MULTIMESH_INTERP_QUALITY_HIGH`

Значение `1` · Перечисление `MultimeshPhysicsInterpolationQuality`

Интерполяция физики MultiMesh отдает предпочтение качеству, а не скорости.

<a id="entry-2c13643474cea7"></a>

### `LIGHT_PROJECTOR_FILTER_NEAREST`

Значение `0` · Перечисление `LightProjectorFilter`

Фильтр ближайшего соседа для проекторов света (используется для проекторов света пиксельной графики). Для рендеринга не используются mip-карты, что означает, что проекторы света на расстоянии будут выглядеть резкими, но зернистыми. Это примерно равно затратам на производительность, как и использование mip-карт.

<a id="entry-412f3ac2bee811"></a>

### `LIGHT_PROJECTOR_FILTER_LINEAR`

Значение `1` · Перечисление `LightProjectorFilter`

Линейный фильтр для проекторов света (используется для проекторов света без пиксельной графики). Для рендеринга не используются mip-карты, что означает, что проекторы света на расстоянии будут выглядеть гладкими, но размытыми. Это примерно равно затратам на производительность, как и использование mip-карт.

<a id="entry-d86d56b2aaf1e3"></a>

### `LIGHT_PROJECTOR_FILTER_NEAREST_MIPMAPS`

Значение `2` · Перечисление `LightProjectorFilter`

Фильтр ближайшего соседа для проекторов света (используется для проекторов света пиксельной графики). Для рендеринга используются изотропные mip-карты, что означает, что проекторы света на расстоянии будут выглядеть гладкими, но размытыми. Это примерно равно затратам на производительность, как и без использования mip-карт.

<a id="entry-3fa3574cf20109"></a>

### `LIGHT_PROJECTOR_FILTER_LINEAR_MIPMAPS`

Значение `3` · Перечисление `LightProjectorFilter`

Линейный фильтр для проекторов света (используется для проекторов света, не использующих пиксельную графику). Для рендеринга используются изотропные mip-карты, что означает, что проекторы света на расстоянии будут выглядеть гладкими, но размытыми. Это примерно равно затратам на производительность, как и без использования mip-карт.

<a id="entry-7042b7559ba9a5"></a>

### `LIGHT_PROJECTOR_FILTER_NEAREST_MIPMAPS_ANISOTROPIC`

Значение `4` · Перечисление `LightProjectorFilter`

Фильтр ближайшего соседа для проекторов света (используется для проекторов света в пиксельной графике). Анизотропные MIP-карты используются для рендеринга, что означает, что проекторы света на расстоянии будут выглядеть гладкими и резкими при просмотре под косыми углами. Это выглядит лучше по сравнению с изотропными MIP-картами, но медленнее. Уровень анизотропной фильтрации определяется `ProjectSettings.rendering/textures/default_filters/anisotropic_filtering_level`.

<a id="entry-40864097ab725f"></a>

### `LIGHT_PROJECTOR_FILTER_LINEAR_MIPMAPS_ANISOTROPIC`

Значение `5` · Перечисление `LightProjectorFilter`

Линейный фильтр для проекторов света (используется для проекторов света, не использующих пиксельную графику). Анизотропные mip-текстуры используются для рендеринга, что означает, что проекторы света на расстоянии будут выглядеть гладкими и резкими при просмотре под косыми углами. Это выглядит лучше по сравнению с изотропными mip-текстурами, но медленнее. Уровень анизотропной фильтрации определяется `ProjectSettings.rendering/textures/default_filters/anisotropic_filtering_level`.

<a id="entry-d8e9fcc6c7c265"></a>

### `LIGHT_DIRECTIONAL`

Значение `0` · Перечисление `LightType`

Направленный (солнечный/лунный) свет (см. [DirectionalLight3D](type-DirectionalLight3D.md)).

<a id="entry-dff16773a6f455"></a>

### `LIGHT_OMNI`

Значение `1` · Перечисление `LightType`

Всенаправленный свет (см. [OmniLight3D](type-OmniLight3D.md)).

<a id="entry-64d9e380187fba"></a>

### `LIGHT_SPOT`

Значение `2` · Перечисление `LightType`

Точечный свет (см. [SpotLight3D](type-SpotLight3D.md)).

<a id="entry-4b8c4cf9f5b58a"></a>

### `LIGHT_AREA`

Значение `3` · Перечисление `LightType`

Областной источник света (см. [AreaLight3D](type-AreaLight3D.md)).

<a id="entry-22825161e76b6f"></a>

### `LIGHT_PARAM_ENERGY`

Значение `0` · Перечисление `LightParam`

Умножитель энергии света.

<a id="entry-a1ea705ef0ab94"></a>

### `LIGHT_PARAM_INDIRECT_ENERGY`

Значение `1` · Перечисление `LightParam`

Множитель косвенной энергии света (окончательная косвенная энергия равна `LIGHT_PARAM_ENERGY` * `LIGHT_PARAM_INDIRECT_ENERGY`).

<a id="entry-5fc5a6eb5011df"></a>

### `LIGHT_PARAM_VOLUMETRIC_FOG_ENERGY`

Значение `2` · Перечисление `LightParam`

Множитель энергии объемного тумана источника света (окончательная энергия объемного тумана равна `LIGHT_PARAM_ENERGY` * `LIGHT_PARAM_VOLUMETRIC_FOG_ENERGY`).

<a id="entry-612d3e85cc0379"></a>

### `LIGHT_PARAM_SPECULAR`

Значение `3` · Перечисление `LightParam`

Влияние света на зеркальность.

<a id="entry-a61be67815a868"></a>

### `LIGHT_PARAM_RANGE`

Значение `4` · Перечисление `LightParam`

Радиус охвата света.

<a id="entry-563469fcb315c6"></a>

### `LIGHT_PARAM_SIZE`

Значение `5` · Перечисление `LightParam`

Размер света при использовании точечного света или всенаправленного света. Угловой размер света при использовании направленного света.

<a id="entry-fa33165051078c"></a>

### `LIGHT_PARAM_ATTENUATION`

Значение `6` · Перечисление `LightParam`

Затухание света.

<a id="entry-983fe6ce1dba80"></a>

### `LIGHT_PARAM_SPOT_ANGLE`

Значение `7` · Перечисление `LightParam`

Угол освещения.

<a id="entry-c3f799b5a050a1"></a>

### `LIGHT_PARAM_SPOT_ATTENUATION`

Значение `8` · Перечисление `LightParam`

Ослабление точечного света.

<a id="entry-d4aa995a1bc251"></a>

### `LIGHT_PARAM_SHADOW_MAX_DISTANCE`

Значение `9` · Перечисление `LightParam`

Максимальное расстояние для разделения теней. Увеличение этого значения сделает направленные тени видимыми с большего расстояния, за счет снижения общей детализации теней и производительности (поскольку больше объектов должны быть включены в рендеринг направленных теней).

<a id="entry-c3721df9e74fea"></a>

### `LIGHT_PARAM_SHADOW_SPLIT_1_OFFSET`

Значение `10` · Перечисление `LightParam`

Доля теневого атласа, занимаемая первым разделением.

<a id="entry-120434f2734746"></a>

### `LIGHT_PARAM_SHADOW_SPLIT_2_OFFSET`

Значение `11` · Перечисление `LightParam`

Доля теневого атласа, занимаемая вторым разделением.

<a id="entry-2c53b8abea2cfb"></a>

### `LIGHT_PARAM_SHADOW_SPLIT_3_OFFSET`

Значение `12` · Перечисление `LightParam`

Часть теневого атласа, занимаемая третьим разрезом. Четвертый разрезом занимает все остальное.

<a id="entry-2deec07bb4d024"></a>

### `LIGHT_PARAM_SHADOW_FADE_START`

Значение `13` · Перечисление `LightParam`

Доля максимального расстояния тени, на котором тень начнет исчезать.

<a id="entry-78d03a3bac8752"></a>

### `LIGHT_PARAM_SHADOW_NORMAL_BIAS`

Значение `14` · Перечисление `LightParam`

Нормальное смещение, используемое для смещения поиска тени по нормали объекта. Может использоваться для исправления артефактов самозатенения.

<a id="entry-65319c09f7e424"></a>

### `LIGHT_PARAM_SHADOW_BIAS`

Значение `15` · Перечисление `LightParam`

Смещение (Bias) для поиска теней с целью устранения артефактов самозатенения.

<a id="entry-b1149710268010"></a>

### `LIGHT_PARAM_SHADOW_PANCAKE_SIZE`

Значение `16` · Перечисление `LightParam`

Устанавливает размер направленного блина тени. Блин смещает начало усеченной пирамиды тени, чтобы обеспечить более высокое эффективное разрешение глубины для тени. Однако большой размер блина может привести к появлению артефактов в тенях крупных объектов, которые находятся близко к краю пирамиды. Уменьшение размера блина может помочь. Установка размера на `0` отключает эффект блина.

<a id="entry-ce38a8999c1c02"></a>

### `LIGHT_PARAM_SHADOW_OPACITY`

Значение `17` · Перечисление `LightParam`

Непрозрачность тени света. Значения ниже `1.0` заставляют свет проявляться сквозь тени. Это можно использовать для имитации глобального освещения с низкими затратами производительности.

<a id="entry-4c2f22b1a4bac1"></a>

### `LIGHT_PARAM_SHADOW_BLUR`

Значение `18` · Перечисление `LightParam`

Размывает края тени. Может использоваться для скрытия пиксельных артефактов в картах теней с низким разрешением. Высокое значение может сделать тени зернистыми и вызвать другие нежелательные артефакты. Постарайтесь сохранить значение как можно ближе к значению по умолчанию.

<a id="entry-3b804b27e05277"></a>

### `LIGHT_PARAM_TRANSMITTANCE_BIAS`

Значение `19` · Перечисление `LightParam`

Выбирает смещение для расчёта прохождения света через материал.

<a id="entry-77c6e03c7ab159"></a>

### `LIGHT_PARAM_INTENSITY`

Значение `20` · Перечисление `LightParam`

Константа, представляющая интенсивность света, измеряемая в люменах при работе с [SpotLight3D](type-SpotLight3D.md) или [OmniLight3D](type-OmniLight3D.md), или измеряемая в люксах с [DirectionalLight3D](type-DirectionalLight3D.md). Используется только тогда, когда `ProjectSettings.rendering/lights_and_shadows/use_physical_light_units` имеет значение `true`.

<a id="entry-58bb2aa96e10c0"></a>

### `LIGHT_PARAM_MAX`

Значение `21` · Перечисление `LightParam`

Представляет размер перечисления `LightParam`.

<a id="entry-a3171e4247aa18"></a>

### `LIGHT_BAKE_DISABLED`

Значение `0` · Перечисление `LightBakeMode`

При запекании свет игнорируется. Это самый быстрый режим, но свет будет учитываться при запекании глобального освещения. Этот режим обычно следует использовать для динамических источников света, которые быстро меняются, так как эффект глобального освещения на таких источниках света менее заметен.

<a id="entry-eb7404deef4913"></a>

### `LIGHT_BAKE_STATIC`

Значение `1` · Перечисление `LightBakeMode`

Свет учитывается при статическом запекании ([VoxelGI](type-VoxelGI.md), [LightmapGI](type-LightmapGI.md), SDFGI (`Environment.sdfgi_enabled`)). Свет можно перемещать или изменять, но его глобальное освещение не будет обновляться в реальном времени. Это подходит для незначительных изменений (например, мерцающих факелов), но, как правило, не для больших изменений, таких как включение и выключение света.

<a id="entry-bbf0fa9eb9f312"></a>

### `LIGHT_BAKE_DYNAMIC`

Значение `2` · Перечисление `LightBakeMode`

Свет учитывается при динамическом запекании (только [VoxelGI](type-VoxelGI.md) и SDFGI (`Environment.sdfgi_enabled`)). Свет можно перемещать или изменять с обновлением глобального освещения в реальном времени. Внешний вид глобального освещения света будет немного отличаться по сравнению с `LIGHT_BAKE_STATIC`. Это приводит к большим затратам производительности по сравнению с `LIGHT_BAKE_STATIC`. При использовании SDFGI скорость обновления динамического освещения зависит от `ProjectSettings.rendering/global_illumination/sdfgi/frames_to_update_lights`.

<a id="entry-afca40aba6620b"></a>

### `LIGHT_OMNI_SHADOW_DUAL_PARABOLOID`

Значение `0` · Перечисление `LightOmniShadowMode`

Используйте двойную параболоидную карту теней для всенаправленных источников света.

<a id="entry-233731219363f3"></a>

### `LIGHT_OMNI_SHADOW_CUBE`

Значение `1` · Перечисление `LightOmniShadowMode`

Используйте кубическую карту теней для всенаправленного света. Медленнее, но лучше по качеству, чем двойной параболоид.

<a id="entry-d17185dd6d09f4"></a>

### `LIGHT_DIRECTIONAL_SHADOW_ORTHOGONAL`

Значение `0` · Перечисление `LightDirectionalShadowMode`

Использует ортогональную теневую проекцию для направленного света.

<a id="entry-2d5fe4eadc69a2"></a>

### `LIGHT_DIRECTIONAL_SHADOW_PARALLEL_2_SPLITS`

Значение `1` · Перечисление `LightDirectionalShadowMode`

При использовании направленного света использует 2 прожектора для проецирования тени.

<a id="entry-d42f4637a6babe"></a>

### `LIGHT_DIRECTIONAL_SHADOW_PARALLEL_4_SPLITS`

Значение `2` · Перечисление `LightDirectionalShadowMode`

При использовании направленного света использует 4 прожектора для проекции тени.

<a id="entry-042c70f4aa32d3"></a>

### `LIGHT_DIRECTIONAL_SKY_MODE_LIGHT_AND_SKY`

Значение `0` · Перечисление `LightDirectionalSkyMode`

Использует DirectionalLight3D как для рендеринга неба, так и для освещения сцены.

<a id="entry-1a7dd602efcfb6"></a>

### `LIGHT_DIRECTIONAL_SKY_MODE_LIGHT_ONLY`

Значение `1` · Перечисление `LightDirectionalSkyMode`

Используйте DirectionalLight3D только для освещения сцены.

<a id="entry-36056bd542f21c"></a>

### `LIGHT_DIRECTIONAL_SKY_MODE_SKY_ONLY`

Значение `2` · Перечисление `LightDirectionalSkyMode`

Использует DirectionalLight3D только при рендеринге неба.

<a id="entry-c863606072d78a"></a>

### `SHADOW_QUALITY_HARD`

Значение `0` · Перечисление `ShadowQuality`

Самое низкое качество фильтрации теней (самое быстрое). Мягкие тени недоступны с этой настройкой качества, что означает, что свойство `Light3D.shadow_blur` игнорируется, если `Light3D.light_size` и `Light3D.light_angular_distance` равны `0.0`.
**Примечание:** Переменное размытие тени, выполняемое `Light3D.light_size` и `Light3D.light_angular_distance`, по-прежнему эффективно при использовании жесткой фильтрации теней. В этом случае `Light3D.shadow_blur` ** учитывается. Однако результаты не будут размыты, вместо этого величина размытия рассматривается как максимальный радиус полутени.

<a id="entry-3bd413fbc732c9"></a>

### `SHADOW_QUALITY_SOFT_VERY_LOW`

Значение `1` · Перечисление `ShadowQuality`

Очень низкое качество фильтрации теней (быстрее). При использовании этой настройки качества `Light3D.shadow_blur` автоматически умножается на 0,75×, чтобы избежать появления слишком большого шума. Это деление применяется только к источникам света, у которых `Light3D.light_size` или `Light3D.light_angular_distance` равен `0.0`).

<a id="entry-683a1eef47d1c5"></a>

### `SHADOW_QUALITY_SOFT_LOW`

Значение `2` · Перечисление `ShadowQuality`

Низкое качество фильтрации теней (быстро).

<a id="entry-af452d15d30294"></a>

### `SHADOW_QUALITY_SOFT_MEDIUM`

Значение `3` · Перечисление `ShadowQuality`

Среднее качество фильтрации теней.

<a id="entry-051fd10f9aab4b"></a>

### `SHADOW_QUALITY_SOFT_HIGH`

Значение `4` · Перечисление `ShadowQuality`

Высокое низкое качество фильтрации теней (медленно). При использовании этой настройки качества `Light3D.shadow_blur` автоматически умножается на 1,5×, чтобы лучше использовать большое количество образцов. Это повышенное размытие также улучшает стабильность динамических теней объектов. Этот множитель применяется только к источникам света, у которых `Light3D.light_size` или `Light3D.light_angular_distance` равен `0.0`).

<a id="entry-7ba31c66b27b9e"></a>

### `SHADOW_QUALITY_SOFT_ULTRA`

Значение `5` · Перечисление `ShadowQuality`

Самое высокое низкое качество фильтрации теней (самое медленное). При использовании этой настройки качества `Light3D.shadow_blur` автоматически умножается на 2×, чтобы лучше использовать большое количество образцов. Это повышенное размытие также улучшает стабильность динамических теней объектов. Этот множитель применяется только к источникам света, у которых `Light3D.light_size` или `Light3D.light_angular_distance` равен `0.0`).

<a id="entry-9e0754ae09dcc7"></a>

### `SHADOW_QUALITY_MAX`

Значение `6` · Перечисление `ShadowQuality`

Представляет размер перечисления `ShadowQuality`.

<a id="entry-a929f91a3420f1"></a>

### `REFLECTION_PROBE_UPDATE_ONCE`

Значение `0` · Перечисление `ReflectionProbeUpdateMode`

Зонд отражения обновит отражения один раз, а затем остановится.

<a id="entry-b5629d67faf840"></a>

### `REFLECTION_PROBE_UPDATE_ALWAYS`

Значение `1` · Перечисление `ReflectionProbeUpdateMode`

Зонд отражения будет обновлять каждый кадр. Этот режим необходим для захвата движущихся объектов.

<a id="entry-c797bee9eabaad"></a>

### `REFLECTION_PROBE_AMBIENT_DISABLED`

Значение `0` · Перечисление `ReflectionProbeAmbientMode`

Не допускайте попадания внешнего освещения внутрь корпуса отражательного зонда, размер которого определяется его размерами.

<a id="entry-479803082b8e88"></a>

### `REFLECTION_PROBE_AMBIENT_ENVIRONMENT`

Значение `1` · Перечисление `ReflectionProbeAmbientMode`

Примените автоматически источник окружающего освещения внутри корпуса отражательного зонда, определяемого его размером.

<a id="entry-b49e5b7ef28434"></a>

### `REFLECTION_PROBE_AMBIENT_COLOR`

Значение `2` · Перечисление `ReflectionProbeAmbientMode`

Применить пользовательское окружающее освещение внутри поля зонда отражения, определяемого его размером. См. `reflect_probe_set_ambient_color` и `reflect_probe_set_ambient_energy`.

<a id="entry-fb1689c29f912f"></a>

### `DECAL_TEXTURE_ALBEDO`

Значение `0` · Перечисление `DecalTexture`

Слот текстуры альбедо в декали (`Decal.texture_albedo`).

<a id="entry-4892fdb94894d2"></a>

### `DECAL_TEXTURE_NORMAL`

Значение `1` · Перечисление `DecalTexture`

Слот текстуры карты нормалей в декале (`Decal.texture_normal`).

<a id="entry-a55203edd3de19"></a>

### `DECAL_TEXTURE_ORM`

Значение `2` · Перечисление `DecalTexture`

Слот текстуры окклюзии/шероховатости/металла в декали (`Decal.texture_orm`).

<a id="entry-ee5cd84efd8a53"></a>

### `DECAL_TEXTURE_EMISSION`

Значение `3` · Перечисление `DecalTexture`

Слот текстуры излучения в декале (`Decal.texture_emission`).

<a id="entry-52638c61e4100b"></a>

### `DECAL_TEXTURE_MAX`

Значение `4` · Перечисление `DecalTexture`

Представляет размер перечисления `DecalTexture`.

<a id="entry-cff48b7d2537cd"></a>

### `DECAL_FILTER_NEAREST`

Значение `0` · Перечисление `DecalFilter`

Фильтр ближайшего соседа для декалей (используется для декалей пиксельной графики). Для рендеринга не используются mip-карты, что означает, что декали на расстоянии будут выглядеть резкими, но зернистыми. Это примерно равно затратам на производительность, как и использование mip-карт.

<a id="entry-80a73af33298a4"></a>

### `DECAL_FILTER_LINEAR`

Значение `1` · Перечисление `DecalFilter`

Линейный фильтр для декалей (используется для декалей не пиксельной графики). Для рендеринга не используются mipmaps, что означает, что декали на расстоянии будут выглядеть гладкими, но размытыми. Это примерно равно затратам на производительность, как и использование mipmaps.

<a id="entry-1490fa4828baf3"></a>

### `DECAL_FILTER_NEAREST_MIPMAPS`

Значение `2` · Перечисление `DecalFilter`

Фильтр ближайшего соседа для декалей (используется для декалей пиксельной графики). Для рендеринга используются изотропные MIP-карты, что означает, что декали на расстоянии будут выглядеть гладкими, но размытыми. Это примерно равно затратам на производительность, как и без использования MIP-карты.

<a id="entry-57b45748f1f761"></a>

### `DECAL_FILTER_LINEAR_MIPMAPS`

Значение `3` · Перечисление `DecalFilter`

Линейный фильтр для декалей (используется для декалей не пиксельного искусства). Для рендеринга используются изотропные mip-карты, что означает, что декали на расстоянии будут выглядеть гладкими, но размытыми. Это примерно равно затратам на производительность, как и без использования mip-карт.

<a id="entry-2c69b6f26c4738"></a>

### `DECAL_FILTER_NEAREST_MIPMAPS_ANISOTROPIC`

Значение `4` · Перечисление `DecalFilter`

Фильтр ближайшего соседа для декалей (используется для декалей пиксельной графики). Анизотропные MIP-карты используются для рендеринга, что означает, что декали на расстоянии будут выглядеть гладкими и резкими при просмотре под косыми углами. Это выглядит лучше по сравнению с изотропными MIP-картами, но медленнее. Уровень анизотропной фильтрации определяется `ProjectSettings.rendering/textures/default_filters/anisotropic_filtering_level`.

<a id="entry-50d890e0424386"></a>

### `DECAL_FILTER_LINEAR_MIPMAPS_ANISOTROPIC`

Значение `5` · Перечисление `DecalFilter`

Линейный фильтр для декалей (используется для декалей не пиксельной графики). Анизотропные mip-карты используются для рендеринга, что означает, что декали на расстоянии будут выглядеть гладкими и резкими при просмотре под косыми углами. Это выглядит лучше по сравнению с изотропными mip-картами, но медленнее. Уровень анизотропной фильтрации определяется `ProjectSettings.rendering/textures/default_filters/anisotropic_filtering_level`.

<a id="entry-dc1b4c1218d11a"></a>

### `VOXEL_GI_QUALITY_LOW`

Значение `0` · Перечисление `VoxelGIQuality`

Низкое качество рендеринга [VoxelGI](type-VoxelGI.md) при использовании 4 конусов.

<a id="entry-200f0cee7ae19d"></a>

### `VOXEL_GI_QUALITY_HIGH`

Значение `1` · Перечисление `VoxelGIQuality`

Высокое качество рендеринга [VoxelGI](type-VoxelGI.md) с использованием 6 конусов.

<a id="entry-9838b453f86678"></a>

### `PARTICLES_MODE_2D`

Значение `0` · Перечисление `ParticlesMode`

2D частицы.

<a id="entry-d569fa782f6765"></a>

### `PARTICLES_MODE_3D`

Значение `1` · Перечисление `ParticlesMode`

3D частицы.

<a id="entry-e552990c700942"></a>

### `PARTICLES_TRANSFORM_ALIGN_DISABLED`

Значение `0` · Перечисление `ParticlesTransformAlign`

Не следует выравнивать преобразования частиц относительно камеры или скорости.

<a id="entry-b0c61670f4df51"></a>

### `PARTICLES_TRANSFORM_ALIGN_Z_BILLBOARD`

Значение `1` · Перечисление `ParticlesTransformAlign`

Расположите ось Z каждой частицы так, чтобы она была направлена в сторону камеры.

<a id="entry-19a2b5a49fe5ab"></a>

### `PARTICLES_TRANSFORM_ALIGN_Y_TO_VELOCITY`

Значение `2` · Перечисление `ParticlesTransformAlign`

Выровняйте ось Y каждой частицы по вектору скорости.

<a id="entry-3b0551c929a361"></a>

### `PARTICLES_TRANSFORM_ALIGN_Z_BILLBOARD_Y_TO_VELOCITY`

Значение `3` · Перечисление `ParticlesTransformAlign`

Расположите ось Z каждой частицы напротив камеры, а ось Y — относительно вектора скорости.

<a id="entry-5c2eaeaf31bec5"></a>

### `PARTICLES_TRANSFORM_ALIGN_LOCAL_BILLBOARD`

Значение `4` · Перечисление `ParticlesTransformAlign`

На рекламном щите (Billboard) каждая частица вращается вокруг локальной оси.

<a id="entry-ccbb77ea490f19"></a>

### `PARTICLES_ALIGN_CHANNEL_FILTER_DISABLED`

Значение `0` · Перечисление `ParticlesTransformAlignCustomSrc`

При размещении рекламных щитов не используйте пользовательские настройки (CUSTOM).

<a id="entry-8fd294fede47c3"></a>

### `PARTICLES_ALIGN_CHANNEL_FILTER_X`

Значение `1` · Перечисление `ParticlesTransformAlignCustomSrc`

При выполнении билбординга считывайте данные из `CUSTOM.x` и используйте их в качестве угла в радианах.

<a id="entry-2461fb456c7932"></a>

### `PARTICLES_ALIGN_CHANNEL_FILTER_Y`

Значение `2` · Перечисление `ParticlesTransformAlignCustomSrc`

При выполнении билбординга считывайте данные из файла `CUSTOM.y` и используйте их в качестве угла в радианах.

<a id="entry-7ad9b614231b91"></a>

### `PARTICLES_ALIGN_CHANNEL_FILTER_Z`

Значение `3` · Перечисление `ParticlesTransformAlignCustomSrc`

При выполнении билбординга считывайте данные из файла `CUSTOM.z` и используйте их в качестве угла в радианах.

<a id="entry-004f51d28a9312"></a>

### `PARTICLES_ALIGN_CHANNEL_FILTER_W`

Значение `4` · Перечисление `ParticlesTransformAlignCustomSrc`

При выполнении билбординга считывайте данные из файла `CUSTOM.w` и используйте их в качестве угла в радианах.

<a id="entry-d71ea939b8a056"></a>

### `PARTICLES_ALIGN_AXIS_X`

Значение `0` · Перечисление `ParticlesTransformAlignAxis`

Используйте ось X для локального билборда.

<a id="entry-ecb62ee8faa19d"></a>

### `PARTICLES_ALIGN_AXIS_Y`

Значение `1` · Перечисление `ParticlesTransformAlignAxis`

Использовать Y Ось для локального билбординга.

<a id="entry-4ad5e633bebd5a"></a>

### `PARTICLES_EMIT_FLAG_POSITION`

Значение `1`

Частица стартует в указанной позиции.

<a id="entry-be31546f3920a0"></a>

### `PARTICLES_EMIT_FLAG_ROTATION_SCALE`

Значение `2`

Частица начинается с указанного поворота и масштаба.

<a id="entry-1718cde6d6aaf7"></a>

### `PARTICLES_EMIT_FLAG_VELOCITY`

Значение `4`

Частица стартует с заданным вектором скорости, который определяет направление и скорость излучения.

<a id="entry-7114f95864bd8d"></a>

### `PARTICLES_EMIT_FLAG_COLOR`

Значение `8`

Частица начинается с указанного цвета.

<a id="entry-194151911c9cea"></a>

### `PARTICLES_EMIT_FLAG_CUSTOM`

Значение `16`

Частица начинается с указанных данных `CUSTOM`.

<a id="entry-d5158548602af5"></a>

### `PARTICLES_DRAW_ORDER_INDEX`

Значение `0` · Перечисление `ParticlesDrawOrder`

Рисуйте частицы в том порядке, в котором они появляются в массиве частиц.

<a id="entry-5f682260fefffe"></a>

### `PARTICLES_DRAW_ORDER_LIFETIME`

Значение `1` · Перечисление `ParticlesDrawOrder`

Сортировать частицы по времени их жизни. Другими словами, частица с наибольшим временем жизни вытягивается вперед.

<a id="entry-7cfd2a2545734a"></a>

### `PARTICLES_DRAW_ORDER_REVERSE_LIFETIME`

Значение `2` · Перечисление `ParticlesDrawOrder`

Сортировать частицы по обратному времени их жизни. Другими словами, частица с наименьшим временем жизни вытягивается вперед.

<a id="entry-fbd6a4384967dc"></a>

### `PARTICLES_DRAW_ORDER_VIEW_DEPTH`

Значение `3` · Перечисление `ParticlesDrawOrder`

Сортировать частицы по их расстоянию до камеры.

<a id="entry-6950dde4868de8"></a>

### `PARTICLES_COLLISION_TYPE_SPHERE_ATTRACT`

Значение `0` · Перечисление `ParticlesCollisionType`

Тип аттрактора «Сфера» для [GPUParticles3D](type-GPUParticles3D.md) (см. [GPUParticlesAttractorSphere3D](type-GPUParticlesAttractorSphere3D.md)).

<a id="entry-7ed7a21aa61a9d"></a>

### `PARTICLES_COLLISION_TYPE_BOX_ATTRACT`

Значение `1` · Перечисление `ParticlesCollisionType`

Тип аттрактора Box для [GPUParticles3D](type-GPUParticles3D.md) (см. [GPUParticlesAttractorBox3D](type-GPUParticlesAttractorBox3D.md)).

<a id="entry-61301082cd2621"></a>

### `PARTICLES_COLLISION_TYPE_VECTOR_FIELD_ATTRACT`

Значение `2` · Перечисление `ParticlesCollisionType`

Тип аттрактора векторного поля для [GPUParticles3D](type-GPUParticles3D.md) (см. [GPUParticlesAttractorVectorField3D](type-GPUParticlesAttractorVectorField3D.md)).

<a id="entry-74d871a9ca2141"></a>

### `PARTICLES_COLLISION_TYPE_SPHERE_COLLIDE`

Значение `3` · Перечисление `ParticlesCollisionType`

Тип столкновения сфер для [GPUParticles3D](type-GPUParticles3D.md) (см. [GPUParticlesCollisionSphere3D](type-GPUParticlesCollisionSphere3D.md)).

<a id="entry-15c3ab044ba765"></a>

### `PARTICLES_COLLISION_TYPE_BOX_COLLIDE`

Значение `4` · Перечисление `ParticlesCollisionType`

Тип столкновения Box для [GPUParticles3D](type-GPUParticles3D.md) (см. [GPUParticlesCollisionBox3D](type-GPUParticlesCollisionBox3D.md)).

<a id="entry-676b2b6764c7b0"></a>

### `PARTICLES_COLLISION_TYPE_SDF_COLLIDE`

Значение `5` · Перечисление `ParticlesCollisionType`

Тип столкновения по полю знаковых расстояний для [GPUParticles3D](type-GPUParticles3D.md) (см. [GPUParticlesCollisionSDF3D](type-GPUParticlesCollisionSDF3D.md)).

<a id="entry-ffd6ad648a56ee"></a>

### `PARTICLES_COLLISION_TYPE_HEIGHTFIELD_COLLIDE`

Значение `6` · Перечисление `ParticlesCollisionType`

Тип столкновения по высотному полю для [GPUParticles3D](type-GPUParticles3D.md) (см. [GPUParticlesCollisionHeightField3D](type-GPUParticlesCollisionHeightField3D.md)).

<a id="entry-31b2fa734c2478"></a>

### `PARTICLES_COLLISION_HEIGHTFIELD_RESOLUTION_256`

Значение `0` · Перечисление `ParticlesCollisionHeightfieldResolution`

разрешение карты высот 256×256 для [GPUParticlesCollisionHeightField3D](type-GPUParticlesCollisionHeightField3D.md).

<a id="entry-6649d51f1dbe0b"></a>

### `PARTICLES_COLLISION_HEIGHTFIELD_RESOLUTION_512`

Значение `1` · Перечисление `ParticlesCollisionHeightfieldResolution`

разрешение карты высот 512×512 для [GPUParticlesCollisionHeightField3D](type-GPUParticlesCollisionHeightField3D.md).

<a id="entry-0df18ed235ea0a"></a>

### `PARTICLES_COLLISION_HEIGHTFIELD_RESOLUTION_1024`

Значение `2` · Перечисление `ParticlesCollisionHeightfieldResolution`

Разрешение поля высот 1024×1024 для [GPUParticlesCollisionHeightField3D](type-GPUParticlesCollisionHeightField3D.md).

<a id="entry-b1cb2aed4c920a"></a>

### `PARTICLES_COLLISION_HEIGHTFIELD_RESOLUTION_2048`

Значение `3` · Перечисление `ParticlesCollisionHeightfieldResolution`

Разрешение карты высот 2048×2048 для [GPUParticlesCollisionHeightField3D](type-GPUParticlesCollisionHeightField3D.md).

<a id="entry-88e0bfdb6300de"></a>

### `PARTICLES_COLLISION_HEIGHTFIELD_RESOLUTION_4096`

Значение `4` · Перечисление `ParticlesCollisionHeightfieldResolution`

Разрешение поля высот 4096×4096 для [GPUParticlesCollisionHeightField3D](type-GPUParticlesCollisionHeightField3D.md).

<a id="entry-4cba4294b3044c"></a>

### `PARTICLES_COLLISION_HEIGHTFIELD_RESOLUTION_8192`

Значение `5` · Перечисление `ParticlesCollisionHeightfieldResolution`

Разрешение поля высот 8192×8192 для [GPUParticlesCollisionHeightField3D](type-GPUParticlesCollisionHeightField3D.md).

<a id="entry-45a50b61c9d7e3"></a>

### `PARTICLES_COLLISION_HEIGHTFIELD_RESOLUTION_MAX`

Значение `6` · Перечисление `ParticlesCollisionHeightfieldResolution`

Представляет размер перечисления `ParticlesCollisionHeightfieldResolution`.

<a id="entry-5acac08d631bc8"></a>

### `FOG_VOLUME_SHAPE_ELLIPSOID`

Значение `0` · Перечисление `FogVolumeShape`

[FogVolume](type-FogVolume.md) будет иметь форму эллипсоида (вытянутой сферы).

<a id="entry-cc7ba1de85e3df"></a>

### `FOG_VOLUME_SHAPE_CONE`

Значение `1` · Перечисление `FogVolumeShape`

[FogVolume](type-FogVolume.md) будет иметь форму конуса, направленного вверх (в локальных координатах). Угол конуса устанавливается автоматически для заполнения размера. Конус будет скорректирован для соответствия размеру. Поверните узел [FogVolume](type-FogVolume.md), чтобы переориентировать конус. Неравномерное масштабирование по размеру не поддерживается (вместо этого масштабируйте узел [FogVolume](type-FogVolume.md)).

<a id="entry-1a973393e3512a"></a>

### `FOG_VOLUME_SHAPE_CYLINDER`

Значение `2` · Перечисление `FogVolumeShape`

[FogVolume](type-FogVolume.md) будет иметь форму вертикального цилиндра (в локальных координатах). Поверните узел [FogVolume](type-FogVolume.md), чтобы переориентировать цилиндр. Цилиндр будет скорректирован, чтобы соответствовать размеру. Неравномерное масштабирование по размеру не поддерживается (вместо этого масштабируйте узел [FogVolume](type-FogVolume.md)).

<a id="entry-83f9c24bb53997"></a>

### `FOG_VOLUME_SHAPE_BOX`

Значение `3` · Перечисление `FogVolumeShape`

[FogVolume](type-FogVolume.md) будет иметь форму коробки.

<a id="entry-b20f366b8816fb"></a>

### `FOG_VOLUME_SHAPE_WORLD`

Значение `4` · Перечисление `FogVolumeShape`

[FogVolume](type-FogVolume.md) не будет иметь формы, покроет весь мир и не будет уничтожен.

<a id="entry-8c124e052802d8"></a>

### `FOG_VOLUME_SHAPE_MAX`

Значение `5` · Перечисление `FogVolumeShape`

Представляет размер перечисления `FogVolumeShape`.

<a id="entry-6c9ece8210c8ca"></a>

### `VIEWPORT_SCALING_3D_MODE_BILINEAR`

Значение `0` · Перечисление `ViewportScaling3DMode`

Используйте билинейное масштабирование для 3D-буфера области просмотра. Величину масштабирования можно задать с помощью `Viewport.scaling_3d_scale`. Значения меньше `1.0` приведут к недостаточной выборке, а значения больше `1.0` приведут к избыточной выборке. Значение `1.0` отключает масштабирование.

<a id="entry-048bdbd34deafc"></a>

### `VIEWPORT_SCALING_3D_MODE_FSR`

Значение `1` · Перечисление `ViewportScaling3DMode`

Используйте upscaling - AMD FidelityFX Super Resolution 1.0 для 3D-буфера области просмотра. Величину масштабирования можно задать с помощью `Viewport.scaling_3d_scale`. Значения меньше `1.0` приведут к масштабированию области просмотра с использованием FSR. Значения больше `1.0` не поддерживаются, и вместо этого будет использоваться билинейная понижающая дискретизация. Значение `1.0` отключает масштабирование.

<a id="entry-b110e24ba1095a"></a>

### `VIEWPORT_SCALING_3D_MODE_FSR2`

Значение `2` · Перечисление `ViewportScaling3DMode`

Используйте масштабирование AMD FidelityFX Super Resolution 2.2 для 3D-буфера области просмотра. Величину масштабирования можно задать с помощью `Viewport.scaling_3d_scale`. Значения меньше `1.0` приведут к масштабированию области просмотра с использованием FSR2. Значения больше `1.0` не поддерживаются, и вместо этого будет использоваться билинейная понижающая дискретизация. Значение `1.0` будет использовать FSR2 при собственном разрешении в качестве решения TAA.

<a id="entry-c63ba4f50cd6d4"></a>

### `VIEWPORT_SCALING_3D_MODE_METALFX_SPATIAL`

Значение `3` · Перечисление `ViewportScaling3DMode`

Используйте пространственное масштабирование MetalFX для 3D-буфера области просмотра. Величину масштабирования можно задать с помощью `Viewport.scaling_3d_scale`. Значения меньше `1.0` приведут к масштабированию области просмотра с помощью MetalFX. Значения больше `1.0` не поддерживаются, и вместо них будет использоваться билинейная понижающая дискретизация. Значение `1.0` отключает масштабирование.
**Примечание:** Поддерживается только при использовании драйвера рендеринга Metal, что ограничивает этот режим масштабирования macOS и iOS.

<a id="entry-a2c94850d07346"></a>

### `VIEWPORT_SCALING_3D_MODE_METALFX_TEMPORAL`

Значение `4` · Перечисление `ViewportScaling3DMode`

Используйте временное масштабирование MetalFX для 3D-буфера области просмотра. Величину масштабирования можно задать с помощью `Viewport.scaling_3d_scale`. Значения меньше `1.0` приведут к масштабированию области просмотра с помощью MetalFX. Значения больше `1.0` не поддерживаются, и вместо них будет использоваться билинейная понижающая дискретизация. Значение `1.0` будет использовать MetalFX в собственном разрешении в качестве решения TAA.
**Примечание:** Поддерживается только при использовании драйвера рендеринга Metal, что ограничивает этот режим масштабирования macOS и iOS.

<a id="entry-4b01ba095f0a47"></a>

### `VIEWPORT_SCALING_3D_MODE_NEAREST`

Значение `5` · Перечисление `ViewportScaling3DMode`

Используйте фильтрацию ближайших соседей для 3D-буфера видового окна. Это обеспечивает более четкое изображение, чем при использовании `VIEWPORT_SCALING_3D_MODE_BILINEAR`, и не влечет дополнительных затрат на рендеринг. Величину масштабирования можно задать с помощью `Viewport.scaling_3d_scale`. Значения больше `1.0` не поддерживаются, вместо них будет использоваться билинейное уменьшение разрешения. Значение `1.0` отключает масштабирование.
**Примечание:** При использовании режима масштабирования **Nearest** во избежание неравномерного масштабирования пикселей настоятельно рекомендуется использовать значение, равное целочисленному делителю с делимым `1`. Например, лучше всего использовать шкалу `0.5` (1/2), `0.3333` (1/3), `0.25` (1/4), `0.2` (1/5) и так далее.

<a id="entry-39bee88b2fcbf0"></a>

### `VIEWPORT_SCALING_3D_MODE_MAX`

Значение `6` · Перечисление `ViewportScaling3DMode`

Представляет размер перечисления `ViewportScaling3DMode`.

<a id="entry-cfc1a19be7d523"></a>

### `VIEWPORT_UPDATE_DISABLED`

Значение `0` · Перечисление `ViewportUpdateMode`

Не обновляет цель рендеринга области просмотра.

<a id="entry-f3ec7089fef449"></a>

### `VIEWPORT_UPDATE_ONCE`

Значение `1` · Перечисление `ViewportUpdateMode`

Обновите цель рендеринга области просмотра один раз, затем переключитесь на `VIEWPORT_UPDATE_DISABLED`.

<a id="entry-1f24c0ab4dfed0"></a>

### `VIEWPORT_UPDATE_WHEN_VISIBLE`

Значение `2` · Перечисление `ViewportUpdateMode`

Обновлять цель рендеринга окна просмотра только тогда, когда она видна. Это значение по умолчанию.

<a id="entry-eb18ed3bf71b0c"></a>

### `VIEWPORT_UPDATE_WHEN_PARENT_VISIBLE`

Значение `3` · Перечисление `ViewportUpdateMode`

Обновляйте цель рендеринга области просмотра только тогда, когда ее родительский элемент виден.

<a id="entry-cc8ae6e92a8339"></a>

### `VIEWPORT_UPDATE_ALWAYS`

Значение `4` · Перечисление `ViewportUpdateMode`

Всегда обновляет цель рендеринга области просмотра.

<a id="entry-b6e95c34ff13a2"></a>

### `VIEWPORT_CLEAR_ALWAYS`

Значение `0` · Перечисление `ViewportClearMode`

Перед отображением всегда очищает цель рендеринга области просмотра.

<a id="entry-fd4f188c2e4ac9"></a>

### `VIEWPORT_CLEAR_NEVER`

Значение `1` · Перечисление `ViewportClearMode`

Никогда не очищайте цель рендеринга области просмотра.

<a id="entry-3fd6548f1d156e"></a>

### `VIEWPORT_CLEAR_ONLY_NEXT_FRAME`

Значение `2` · Перечисление `ViewportClearMode`

Очистите цель рендеринга области просмотра на следующем кадре, затем переключитесь на `VIEWPORT_CLEAR_NEVER`.

<a id="entry-19f52e89e25fea"></a>

### `VIEWPORT_ENVIRONMENT_DISABLED`

Значение `0` · Перечисление `ViewportEnvironmentMode`

Отключить рендеринг 3D-среды на 2D-холсте.

<a id="entry-907b7d03017322"></a>

### `VIEWPORT_ENVIRONMENT_ENABLED`

Значение `1` · Перечисление `ViewportEnvironmentMode`

Включить рендеринг 3D-среды на 2D-холсте.

<a id="entry-200f5cccbcf323"></a>

### `VIEWPORT_ENVIRONMENT_INHERIT`

Значение `2` · Перечисление `ViewportEnvironmentMode`

Наследовать значение включения/выключения от родителя. Если самый верхний родитель также установлен на `VIEWPORT_ENVIRONMENT_INHERIT`, то это имеет то же поведение, что и `VIEWPORT_ENVIRONMENT_ENABLED`.

<a id="entry-bd8deae929f2e9"></a>

### `VIEWPORT_ENVIRONMENT_MAX`

Значение `3` · Перечисление `ViewportEnvironmentMode`

Представляет размер перечисления `ViewportEnvironmentMode`.

<a id="entry-888b57466484a3"></a>

### `VIEWPORT_SDF_OVERSIZE_100_PERCENT`

Значение `0` · Перечисление `ViewportSDFOversize`

Не превышайте размер поля расстояния со знаком 2D. Окклюдеры могут исчезнуть при касании краев области просмотра, а столкновение [GPUParticles3D](type-GPUParticles3D.md) может перестать работать раньше, чем предполагалось. Это имеет самые низкие требования к графическому процессору.

<a id="entry-a0db8b9795cb05"></a>

### `VIEWPORT_SDF_OVERSIZE_120_PERCENT`

Значение `1` · Перечисление `ViewportSDFOversize`

Двумерное знаковое поле расстояний охватывает 20% размера области просмотра за пределами области просмотра с каждой стороны (сверху, справа, снизу, слева).

<a id="entry-10fa12a682180e"></a>

### `VIEWPORT_SDF_OVERSIZE_150_PERCENT`

Значение `2` · Перечисление `ViewportSDFOversize`

Двумерное поле расстояний со знаком покрывает 50% размера области просмотра за пределами области просмотра с каждой стороны (сверху, справа, снизу, слева).

<a id="entry-6d0f12cddd355b"></a>

### `VIEWPORT_SDF_OVERSIZE_200_PERCENT`

Значение `3` · Перечисление `ViewportSDFOversize`

2D подписанное поле расстояний покрывает 100% размера области просмотра за пределами области просмотра с каждой стороны (сверху, справа, снизу, слева). Это имеет самые высокие требования к графическому процессору.

<a id="entry-a588538b44be41"></a>

### `VIEWPORT_SDF_OVERSIZE_MAX`

Значение `4` · Перечисление `ViewportSDFOversize`

Представляет размер перечисления `ViewportSDFOversize`.

<a id="entry-e0b6e9cce27b9b"></a>

### `VIEWPORT_SDF_SCALE_100_PERCENT`

Значение `0` · Перечисление `ViewportSDFScale`

Полное разрешение 2D знаковой шкалы расстояний поля. Это имеет самые высокие требования к графическому процессору.

<a id="entry-05b340ced981ba"></a>

### `VIEWPORT_SDF_SCALE_50_PERCENT`

Значение `1` · Перечисление `ViewportSDFScale`

Двумерная шкала поля расстояний со знаком и половинным разрешением по каждой оси (25% от количества пикселей в области просмотра).

<a id="entry-b8734c1ae3690d"></a>

### `VIEWPORT_SDF_SCALE_25_PERCENT`

Значение `2` · Перечисление `ViewportSDFScale`

Разрешение четверти, шкала поля расстояний со знаком 2D на каждой оси (6,25% от количества пикселей окна просмотра). Это имеет самые низкие требования к графическому процессору.

<a id="entry-a236129bffddf0"></a>

### `VIEWPORT_SDF_SCALE_MAX`

Значение `3` · Перечисление `ViewportSDFScale`

Представляет размер перечисления `ViewportSDFScale`.

<a id="entry-767794599cb28f"></a>

### `VIEWPORT_MSAA_DISABLED`

Значение `0` · Перечисление `ViewportMSAA`

Мульти-образец сглаживание для 3D отключено. Это значение по умолчанию, а также самая быстрая настройка.

<a id="entry-854a9d643db87e"></a>

### `VIEWPORT_MSAA_2X`

Значение `1` · Перечисление `ViewportMSAA`

Мультисэмпл сглаживание использует 2 сэмпла на пиксель для 3D. Это оказывает умеренное влияние на производительность.

<a id="entry-cefb153df7615d"></a>

### `VIEWPORT_MSAA_4X`

Значение `2` · Перечисление `ViewportMSAA`

Мультисэмпл сглаживание использует 4 сэмпла на пиксель для 3D. Это сильно влияет на производительность.

<a id="entry-18cb2c14b79de6"></a>

### `VIEWPORT_MSAA_8X`

Значение `3` · Перечисление `ViewportMSAA`

Мультисэмпл сглаживание использует 8 сэмплов на пиксель для 3D. Это очень сильно влияет на производительность. Вероятно, не поддерживается на низкопроизводительном и старом оборудовании.

<a id="entry-55f24539636b04"></a>

### `VIEWPORT_MSAA_MAX`

Значение `4` · Перечисление `ViewportMSAA`

Представляет размер перечисления `ViewportMSAA`.

<a id="entry-4a082ef9301a79"></a>

### `VIEWPORT_ANISOTROPY_DISABLED`

Значение `0` · Перечисление `ViewportAnisotropicFiltering`

Анизотропная фильтрация отключена.

<a id="entry-a083ac0de53535"></a>

### `VIEWPORT_ANISOTROPY_2X`

Значение `1` · Перечисление `ViewportAnisotropicFiltering`

Используйте 2-кратную анизотропную фильтрацию.

<a id="entry-d4f6aabad8e3f7"></a>

### `VIEWPORT_ANISOTROPY_4X`

Значение `2` · Перечисление `ViewportAnisotropicFiltering`

Использовать 4× анизотропную фильтрацию. Это значение по умолчанию.

<a id="entry-7c8511bf98b514"></a>

### `VIEWPORT_ANISOTROPY_8X`

Значение `3` · Перечисление `ViewportAnisotropicFiltering`

Используйте 8-кратную анизотропную фильтрацию.

<a id="entry-d47c568568c99f"></a>

### `VIEWPORT_ANISOTROPY_16X`

Значение `4` · Перечисление `ViewportAnisotropicFiltering`

Используйте 16-кратную анизотропную фильтрацию.

<a id="entry-cdc1a2fe4c955c"></a>

### `VIEWPORT_ANISOTROPY_MAX`

Значение `5` · Перечисление `ViewportAnisotropicFiltering`

Представляет размер перечисления `ViewportAnisotropicFiltering`.

<a id="entry-2c868e6612e8d1"></a>

### `VIEWPORT_SCREEN_SPACE_AA_DISABLED`

Значение `0` · Перечисление `ViewportScreenSpaceAA`

Не выполняйте сглаживание при полноэкранной постобработке.

<a id="entry-1616c47acdd619"></a>

### `VIEWPORT_SCREEN_SPACE_AA_FXAA`

Значение `1` · Перечисление `ViewportScreenSpaceAA`

Использует быстрое приблизительное сглаживание. FXAA — популярный метод сглаживания в экранном пространстве, который быстр, но делает изображение размытым, особенно при низком разрешении. Он может работать относительно хорошо при больших разрешениях, таких как 1440p и 4K.

<a id="entry-2e9f8a32941608"></a>

### `VIEWPORT_SCREEN_SPACE_AA_SMAA`

Значение `2` · Перечисление `ViewportScreenSpaceAA`

Использовать субпиксельное морфологическое сглаживание (SMAA). SMAA может давать более чёткие результаты, чем FXAA, но требует несколько больших затрат производительности.

<a id="entry-b42847da2fd7f9"></a>

### `VIEWPORT_SCREEN_SPACE_AA_MAX`

Значение `3` · Перечисление `ViewportScreenSpaceAA`

Представляет размер перечисления `ViewportScreenSpaceAA`.

<a id="entry-563c2c6921daeb"></a>

### `VIEWPORT_OCCLUSION_BUILD_QUALITY_LOW`

Значение `0` · Перечисление `ViewportOcclusionCullingBuildQuality`

Низкое качество сборки occlusion culling BVH (согласно определению Embree). Приводит к наименьшему использованию ЦП, но наименее эффективному culling.

<a id="entry-a76cf21db3f2ab"></a>

### `VIEWPORT_OCCLUSION_BUILD_QUALITY_MEDIUM`

Значение `1` · Перечисление `ViewportOcclusionCullingBuildQuality`

Среднее качество сборки BVH с отбраковкой окклюзии (согласно определению Embree).

<a id="entry-ecc79097b65ba7"></a>

### `VIEWPORT_OCCLUSION_BUILD_QUALITY_HIGH`

Значение `2` · Перечисление `ViewportOcclusionCullingBuildQuality`

Высокое качество сборки occlusion culling BVH (согласно определению Embree). Приводит к наибольшей загрузке ЦП, но наиболее эффективному culling.

<a id="entry-c126c2944938d0"></a>

### `VIEWPORT_RENDER_INFO_OBJECTS_IN_FRAME`

Значение `0` · Перечисление `ViewportRenderInfo`

Количество объектов, нарисованных в одном кадре.

<a id="entry-02b552dd0d8d1f"></a>

### `VIEWPORT_RENDER_INFO_PRIMITIVES_IN_FRAME`

Значение `1` · Перечисление `ViewportRenderInfo`

Количество точек, линий или треугольников, нарисованных в одном кадре.

<a id="entry-6fb41c1157e8a9"></a>

### `VIEWPORT_RENDER_INFO_DRAW_CALLS_IN_FRAME`

Значение `2` · Перечисление `ViewportRenderInfo`

Количество вызовов отрисовки в этом кадре.

<a id="entry-9925eb895466fc"></a>

### `VIEWPORT_RENDER_INFO_MAX`

Значение `3` · Перечисление `ViewportRenderInfo`

Представляет размер перечисления `ViewportRenderInfo`.

<a id="entry-2158cd073a9738"></a>

### `VIEWPORT_RENDER_INFO_TYPE_VISIBLE`

Значение `0` · Перечисление `ViewportRenderInfoType`

Видимый проход рендеринга (без теней).

<a id="entry-2cd9e4a479717a"></a>

### `VIEWPORT_RENDER_INFO_TYPE_SHADOW`

Значение `1` · Перечисление `ViewportRenderInfoType`

Проход рендеринга теней. Объекты будут рендериться несколько раз в зависимости от количества источников света с тенями и количества направленных теневых разделений.

<a id="entry-d55ed1020b4ae9"></a>

### `VIEWPORT_RENDER_INFO_TYPE_CANVAS`

Значение `2` · Перечисление `ViewportRenderInfoType`

Рендеринг элемента Canvas (холст). Сюда входит весь 2D-рендеринг.

<a id="entry-3289ba9bef09f2"></a>

### `VIEWPORT_RENDER_INFO_TYPE_MAX`

Значение `3` · Перечисление `ViewportRenderInfoType`

Представляет размер перечисления `ViewportRenderInfoType`.

<a id="entry-3d78d618031953"></a>

### `VIEWPORT_DEBUG_DRAW_DISABLED`

Значение `0` · Перечисление `ViewportDebugDraw`

Отладочная отрисовка отключена. Настройка по умолчанию.

<a id="entry-dbd34e1331c381"></a>

### `VIEWPORT_DEBUG_DRAW_UNSHADED`

Значение `1` · Перечисление `ViewportDebugDraw`

Объекты отображаются без световой информации.

<a id="entry-87ff4d3df357a4"></a>

### `VIEWPORT_DEBUG_DRAW_LIGHTING`

Значение `2` · Перечисление `ViewportDebugDraw`

Объекты отображаются только с информацией об освещении.
**Примечание:** В этом режиме отладки пользовательские шейдеры игнорируются, поскольку все материалы в сцене временно используют отладочный материал. Это означает, что результаты пользовательских шейдерных функций (например, смещения вершин) не будут отображаться в данном режиме отладки.

<a id="entry-e4d1771d727935"></a>

### `VIEWPORT_DEBUG_DRAW_OVERDRAW`

Значение `3` · Перечисление `ViewportDebugDraw`

Объекты отображаются полупрозрачными с аддитивным смешиванием, так что вы можете видеть, где они рисуются друг над другом. Более высокая перерисовка (представленная более яркими цветами) означает, что вы тратите производительность на рисование пикселей, которые скрыты за другими.
**Примечание:** При использовании этого режима отладки отрисовки, пользовательские шейдеры игнорируются, поскольку все материалы в сцене временно используют отладочный материал. Это означает, что результат функций пользовательских шейдеров (например, смещение вершин) больше не будет виден при использовании этого режима отладки отрисовки.

<a id="entry-2c3f47152f7f62"></a>

### `VIEWPORT_DEBUG_DRAW_WIREFRAME`

Значение `4` · Перечисление `ViewportDebugDraw`

Отладочная отрисовка отображает объекты в каркасном режиме.
**Примечание:** Метод `set_debug_generate_wireframes` необходимо вызвать перед загрузкой любых мешей, чтобы каркасные структуры были видны при использовании рендерера совместимости.
**Примечание:** В рендерере совместимости задние грани всегда видны при использовании каркасной отрисовки. В рендерерах Forward+ и Mobile каркасные структуры следуют свойствам отсечения задних граней материала.

<a id="entry-3cec360cb35319"></a>

### `VIEWPORT_DEBUG_DRAW_NORMAL_BUFFER`

Значение `5` · Перечисление `ViewportDebugDraw`

Вместо обычной сцены отрисовывается обычный буфер, чтобы вы могли видеть попиксельные нормали, которые будут использоваться эффектами постобработки.

<a id="entry-23a2a47cbf9ffd"></a>

### `VIEWPORT_DEBUG_DRAW_VOXEL_GI_ALBEDO`

Значение `6` · Перечисление `ViewportDebugDraw`

Объекты отображаются только со значением альбедо из [VoxelGI](type-VoxelGI.md). Требуется как минимум один видимый узел [VoxelGI](type-VoxelGI.md), который был запечен для получения видимого эффекта.
**Примечание:** Поддерживается только при использовании метода рендеринга Forward+.

<a id="entry-e76262ec2c33ec"></a>

### `VIEWPORT_DEBUG_DRAW_VOXEL_GI_LIGHTING`

Значение `7` · Перечисление `ViewportDebugDraw`

Объекты отображаются только со значением освещения из [VoxelGI](type-VoxelGI.md). Требуется как минимум один видимый узел [VoxelGI](type-VoxelGI.md), который был запечен для получения видимого эффекта.
**Примечание:** Поддерживается только при использовании метода рендеринга Forward+.

<a id="entry-0cbd89c85305ce"></a>

### `VIEWPORT_DEBUG_DRAW_VOXEL_GI_EMISSION`

Значение `8` · Перечисление `ViewportDebugDraw`

Объекты отображаются только с цветом излучения (emission) от [VoxelGI](type-VoxelGI.md). Требуется как минимум один видимый узел [VoxelGI](type-VoxelGI.md), который был запечен для получения видимого эффекта.
**Примечание:** Поддерживается только при использовании метода рендеринга Forward+.

<a id="entry-c08854614fcbde"></a>

### `VIEWPORT_DEBUG_DRAW_SHADOW_ATLAS`

Значение `9` · Перечисление `ViewportDebugDraw`

Рисует атлас теней, в котором хранятся тени от [OmniLight3D](type-OmniLight3D.md)-ов и [SpotLight3D](type-SpotLight3D.md)-ов в верхнем левом квадранте [Viewport](type-Viewport.md).

<a id="entry-8824ccbbede5c1"></a>

### `VIEWPORT_DEBUG_DRAW_DIRECTIONAL_SHADOW_ATLAS`

Значение `10` · Перечисление `ViewportDebugDraw`

Рисует атлас теней, в котором хранятся тени от [DirectionalLight3D](type-DirectionalLight3D.md) в верхнем левом квадранте [Viewport](type-Viewport.md).
Срез усеченной пирамиды камеры, связанный с каскадом карты теней, накладывается для визуализации покрытия. Цвет каждого среза соответствует цветам, используемым для `VIEWPORT_DEBUG_DRAW_PSSM_SPLITS`. Когда каскады теней смешиваются, перекрытие учитывается при рисовании срезов пирамиды.
Последний каскад показывает все срезы пирамиды для иллюстрации покрытия всех срезов.

<a id="entry-5c0442d8b438a6"></a>

### `VIEWPORT_DEBUG_DRAW_SCENE_LUMINANCE`

Значение `11` · Перечисление `ViewportDebugDraw`

Рисует предполагаемую яркость сцены. Это текстура 1×1, которая генерируется при включении автоэкспозиции для управления экспозицией сцены.
**Примечание:** Поддерживается только при использовании методов рендеринга Forward+ или Mobile.

<a id="entry-d420d0a31474d6"></a>

### `VIEWPORT_DEBUG_DRAW_SSAO`

Значение `12` · Перечисление `ViewportDebugDraw`

Рисует текстуру экранного пространства Ambient Occlusion вместо сцены, чтобы вы могли четко видеть, как она влияет на объекты. Чтобы этот режим отображения работал, необходимо установить `Environment.ssao_enabled` в вашем [WorldEnvironment](type-WorldEnvironment.md).
**Примечание:** Поддерживается только при использовании метода рендеринга Forward+.

<a id="entry-9d712b7f5f93d5"></a>

### `VIEWPORT_DEBUG_DRAW_SSIL`

Значение `13` · Перечисление `ViewportDebugDraw`

Рисует текстуру непрямого освещения экранного пространства вместо сцены, чтобы вы могли четко видеть, как она влияет на объекты. Чтобы этот режим отображения работал, необходимо установить `Environment.ssil_enabled` в вашем [WorldEnvironment](type-WorldEnvironment.md).
**Примечание:** Поддерживается только при использовании метода рендеринга Forward+.

<a id="entry-73ab634885cbcf"></a>

### `VIEWPORT_DEBUG_DRAW_PSSM_SPLITS`

Значение `14` · Перечисление `ViewportDebugDraw`

Окрашивает каждое разделение PSSM для [DirectionalLight3D](type-DirectionalLight3D.md) в сцене в другой цвет, чтобы вы могли видеть, где находятся разделения. По порядку (от самого близкого к самому дальнему от камеры) они окрашены в красный, зеленый, синий и желтый цвет.
**Примечание:** При использовании этого режима отладки отрисовки, пользовательские шейдеры игнорируются, поскольку все материалы в сцене временно используют отладочный материал. Это означает, что результат функций пользовательских шейдеров (например, смещение вершин) больше не будет виден при использовании этого режима отладки отрисовки.
**Примечание:** Поддерживается только при использовании методов рендеринга Forward+ или Mobile.

<a id="entry-841246493fe82b"></a>

### `VIEWPORT_DEBUG_DRAW_DECAL_ATLAS`

Значение `15` · Перечисление `ViewportDebugDraw`

Рисует атлас декалей, в котором хранятся текстуры декалей из [Decal](type-Decal.md).
**Примечание:** Поддерживается только при использовании методов рендеринга Forward+ или Mobile.

<a id="entry-32e70ec8b6a2a2"></a>

### `VIEWPORT_DEBUG_DRAW_SDFGI`

Значение `16` · Перечисление `ViewportDebugDraw`

Рисует каскадные данные SDFGI. Это структура данных, которая используется для отражения света и создания отражений.
**Примечание:** Поддерживается только при использовании метода рендеринга Forward+.

<a id="entry-f087cc825857a3"></a>

### `VIEWPORT_DEBUG_DRAW_SDFGI_PROBES`

Значение `17` · Перечисление `ViewportDebugDraw`

Отображает данные зонда SDFGI. Это структура данных, используемая для динамического освещения движущихся объектов в сцене.
В редакторе, щелчок левой кнопкой мыши по зонду отобразит дополнительные яркие точки, показывающие информацию о его окклюзии. Белая точка означает, что источник света в точке не перекрыт, а красная точка означает, что источник света полностью перекрыт. Возможны промежуточные значения.
**Примечание:** Поддерживается только при использовании метода рендеринга Forward+.

<a id="entry-d5d410f6b08168"></a>

### `VIEWPORT_DEBUG_DRAW_GI_BUFFER`

Значение `18` · Перечисление `ViewportDebugDraw`

Рисует глобальный буфер освещения из [VoxelGI](type-VoxelGI.md) или SDFGI. Требует включения [VoxelGI](type-VoxelGI.md) (по крайней мере одного видимого запеченного узла VoxelGI) или SDFGI (`Environment.sdfgi_enabled`) для видимого эффекта.
**Примечание:** Поддерживается только при использовании метода рендеринга Forward+.

<a id="entry-6a4f4c1d2d5b6d"></a>

### `VIEWPORT_DEBUG_DRAW_DISABLE_LOD`

Значение `19` · Перечисление `ViewportDebugDraw`

Отключить LOD сетки. Все сетки прорисованы с полной детализацией, что можно использовать для сравнения производительности.

<a id="entry-ff110c8fa5159e"></a>

### `VIEWPORT_DEBUG_DRAW_CLUSTER_OMNI_LIGHTS`

Значение `20` · Перечисление `ViewportDebugDraw`

Рисует кластер [OmniLight3D](type-OmniLight3D.md). Кластеризация определяет, где в экранном пространстве располагаются источники света, что позволяет движку обрабатывать только эти части экрана для освещения.
**Примечание:** Поддерживается только при использовании метода рендеринга Forward+.

<a id="entry-b1c6d2be7551ac"></a>

### `VIEWPORT_DEBUG_DRAW_CLUSTER_SPOT_LIGHTS`

Значение `21` · Перечисление `ViewportDebugDraw`

Рисует кластер [SpotLight3D](type-SpotLight3D.md). Кластеризация определяет, где в экранном пространстве располагаются источники света, что позволяет движку обрабатывать только эти части экрана для освещения.
**Примечание:** Поддерживается только при использовании метода рендеринга Forward+.

<a id="entry-2ffb65e9fb0ecb"></a>

### `VIEWPORT_DEBUG_DRAW_CLUSTER_DECALS`

Значение `22` · Перечисление `ViewportDebugDraw`

Рисует кластер [Decal](type-Decal.md). Кластеризация определяет, где декали располагаются в пространстве экрана, что позволяет движку обрабатывать только эти части экрана для декалей.
**Примечание:** Поддерживается только при использовании метода рендеринга Forward+.

<a id="entry-8076419cb6f092"></a>

### `VIEWPORT_DEBUG_DRAW_CLUSTER_REFLECTION_PROBES`

Значение `23` · Перечисление `ViewportDebugDraw`

Рисует кластер [ReflectionProbe](type-ReflectionProbe.md). Кластеризация определяет, где зонды отражения располагаются в пространстве экрана, что позволяет движку обрабатывать только эти части экрана для зондов отражения.
**Примечание:** Поддерживается только при использовании метода рендеринга Forward+.

<a id="entry-27e2de189f992e"></a>

### `VIEWPORT_DEBUG_DRAW_OCCLUDERS`

Значение `24` · Перечисление `ViewportDebugDraw`

Рисует буфер отсечения окклюзии. Этот буфер отсечения окклюзии низкого разрешения растеризуется на CPU и используется для проверки того, перекрыты ли экземпляры другими объектами.
**Примечание:** Поддерживается только при использовании методов рендеринга Forward+ или Mobile.

<a id="entry-ec83b370e1e6ac"></a>

### `VIEWPORT_DEBUG_DRAW_MOTION_VECTORS`

Значение `25` · Перечисление `ViewportDebugDraw`

Рисует буфер векторов движения. Используется временным сглаживанием для коррекции движения, которое происходит во время игры.
**Примечание:** Поддерживается только при использовании метода рендеринга Forward+.

<a id="entry-a683a470b5d219"></a>

### `VIEWPORT_DEBUG_DRAW_INTERNAL_BUFFER`

Значение `26` · Перечисление `ViewportDebugDraw`

Вместо обычной сцены рисуется внутренний буфер, поэтому вы можете видеть попиксельный вывод, который будет использоваться эффектами постобработки.
**Примечание:** Поддерживается только при использовании методов рендеринга Forward+ или Mobile.

<a id="entry-7ade7191818416"></a>

### `VIEWPORT_VRS_DISABLED`

Значение `0` · Перечисление `ViewportVRSMode`

Затенение с переменной скоростью отключено.

<a id="entry-a12f3a40b7ad48"></a>

### `VIEWPORT_VRS_TEXTURE`

Значение `1` · Перечисление `ViewportVRSMode`

Вариативная скорость затенения использует текстуру. Обратите внимание, для стереоскопического используйте текстурный атлас с текстурой для каждого вида.

<a id="entry-0eab70be8b8e67"></a>

### `VIEWPORT_VRS_XR`

Значение `2` · Перечисление `ViewportVRSMode`

Текстура затенения с переменной скоростью предоставляется первичным [XRInterface](type-XRInterface.md). Обратите внимание, что это может переопределить режим обновления.

<a id="entry-7727c73cb40a54"></a>

### `VIEWPORT_VRS_MAX`

Значение `3` · Перечисление `ViewportVRSMode`

Представляет размер перечисления `ViewportVRSMode`.

<a id="entry-91bc861b6e76d8"></a>

### `VIEWPORT_VRS_UPDATE_DISABLED`

Значение `0` · Перечисление `ViewportVRSUpdateMode`

Входная текстура для затенения с переменной скоростью не будет обработана.

<a id="entry-b1a41eca7ae17d"></a>

### `VIEWPORT_VRS_UPDATE_ONCE`

Значение `1` · Перечисление `ViewportVRSUpdateMode`

Входная текстура для затенения с переменной скоростью будет обработана один раз.

<a id="entry-fb80fab2900de9"></a>

### `VIEWPORT_VRS_UPDATE_ALWAYS`

Значение `2` · Перечисление `ViewportVRSUpdateMode`

Входная текстура для затенения с переменной скоростью будет обрабатываться в каждом кадре.

<a id="entry-da990504ca4b7f"></a>

### `VIEWPORT_VRS_UPDATE_MAX`

Значение `3` · Перечисление `ViewportVRSUpdateMode`

Представляет размер перечисления `ViewportVRSUpdateMode`.

<a id="entry-deeb99b72e78e6"></a>

### `SKY_MODE_AUTOMATIC`

Значение `0` · Перечисление `SkyMode`

Автоматически выбирает подходящий режим обработки на основе вашего шейдера неба. Если ваш шейдер использует `TIME` или `POSITION`, это будет использовать `SKY_MODE_REALTIME`. Если ваш шейдер использует любую из переменных `LIGHT_*` или любые пользовательские униформы, это будет использовать `SKY_MODE_INCREMENTAL`. В противном случае это по умолчанию `SKY_MODE_QUALITY`.

<a id="entry-1ec9ab40e37f9f"></a>

### `SKY_MODE_QUALITY`

Значение `1` · Перечисление `SkyMode`

Использует выборку важности высокого качества для обработки карты сияния. В целом, это приводит к гораздо более высокому качеству, чем `SKY_MODE_REALTIME`, но генерация занимает гораздо больше времени. Это не следует использовать, если вы планируете изменять небо во время выполнения. Если вы обнаружите, что отражение недостаточно размыто и показывает искры или светлячков, попробуйте увеличить `ProjectSettings.rendering/reflections/sky_reflections/ggx_samples`.

<a id="entry-f84eeb6c86b4f7"></a>

### `SKY_MODE_INCREMENTAL`

Значение `2` · Перечисление `SkyMode`

Использует ту же выборку высокого качества для обработки карты сияния, что и `SKY_MODE_QUALITY`, но обновляет в течение нескольких кадров. Количество кадров определяется `ProjectSettings.rendering/reflections/sky_reflections/roughness_layers`. Используйте это, когда вам нужны карты сияния самого высокого качества, но у вас есть небо, которое обновляется медленно.

<a id="entry-00ed60b990fcc8"></a>

### `SKY_MODE_REALTIME`

Значение `3` · Перечисление `SkyMode`

Использует алгоритм быстрой фильтрации для обработки карты сияния. В целом это приводит к снижению качества, но существенному ускорению времени выполнения. Если вам нужно лучшее качество, но при этом необходимо обновлять небо в каждом кадре, рассмотрите возможность включения `ProjectSettings.rendering/reflections/sky_reflections/fast_filter_high_quality`.
**Примечание:** Алгоритм быстрой фильтрации ограничен кубическими картами 256×256, поэтому `sky_set_radiance_size` должен быть установлен на `256`. В противном случае выводится предупреждение, а переопределенный размер сияния игнорируется.

<a id="entry-6bcc3738943aa1"></a>

### `COMPOSITOR_EFFECT_FLAG_ACCESS_RESOLVED_COLOR`

Значение `1` · Перечисление `CompositorEffectFlags`

Эффект рендеринга требует разрешения цветового буфера, если включен MSAA.

<a id="entry-678525eabe2682"></a>

### `COMPOSITOR_EFFECT_FLAG_ACCESS_RESOLVED_DEPTH`

Значение `2` · Перечисление `CompositorEffectFlags`

Эффект рендеринга требует разрешения буфера глубины, если включен MSAA.

<a id="entry-21f79bef0b8ec4"></a>

### `COMPOSITOR_EFFECT_FLAG_NEEDS_MOTION_VECTORS`

Значение `4` · Перечисление `CompositorEffectFlags`

Эффект рендеринга требует создания векторов движения.

<a id="entry-a0951be3d3ea64"></a>

### `COMPOSITOR_EFFECT_FLAG_NEEDS_ROUGHNESS`

Значение `8` · Перечисление `CompositorEffectFlags`

Эффект рендеринга требует создания нормалей и g-буфера шероховатости (только Forward+).

<a id="entry-a05a9fb7b629a7"></a>

### `COMPOSITOR_EFFECT_FLAG_NEEDS_SEPARATE_SPECULAR`

Значение `16` · Перечисление `CompositorEffectFlags`

Эффект рендеринга требует разделения зеркальных данных (только Forward+).

<a id="entry-036d416afe6017"></a>

### `COMPOSITOR_EFFECT_CALLBACK_TYPE_PRE_OPAQUE`

Значение `0` · Перечисление `CompositorEffectCallbackType`

Обратный вызов выполняется перед нашим проходом рендеринга непрозрачности, но после предварительного прохода глубины (если применимо).

<a id="entry-0212379e3967d3"></a>

### `COMPOSITOR_EFFECT_CALLBACK_TYPE_POST_OPAQUE`

Значение `1` · Перечисление `CompositorEffectCallbackType`

Обратный вызов выполняется после прохода рендеринга непрозрачности, но до рендеринга неба.

<a id="entry-521c0cce2f35b7"></a>

### `COMPOSITOR_EFFECT_CALLBACK_TYPE_POST_SKY`

Значение `2` · Перечисление `CompositorEffectCallbackType`

Обратный вызов вызывается после того, как наше небо отрисовано, но до создания наших обратных буферов (и, если они включены, до подповерхностного рассеивания и/или отражений в пространстве экрана).

<a id="entry-03c453712c60fa"></a>

### `COMPOSITOR_EFFECT_CALLBACK_TYPE_PRE_TRANSPARENT`

Значение `3` · Перечисление `CompositorEffectCallbackType`

Обратный вызов выполняется до прохода прозрачного рендеринга, но после того, как небо отрисовано и мы создали обратные буферы.

<a id="entry-90e907ae24824b"></a>

### `COMPOSITOR_EFFECT_CALLBACK_TYPE_POST_TRANSPARENT`

Значение `4` · Перечисление `CompositorEffectCallbackType`

Обратный вызов выполняется после прохода прозрачного рендеринга, но до любых встроенных эффектов постобработки и вывода на нашу цель рендеринга.

<a id="entry-bba148d5422c79"></a>

### `COMPOSITOR_EFFECT_CALLBACK_TYPE_ANY`

Значение `-1` · Перечисление `CompositorEffectCallbackType`

Обозначает любой тип обратного вызова эффекта композитора.

<a id="entry-65a6f7393243ca"></a>

### `ENV_BG_CLEAR_COLOR`

Значение `0` · Перечисление `EnvironmentBG`

Используйте прозрачный цвет в качестве фона.

<a id="entry-c4264068338dc4"></a>

### `ENV_BG_COLOR`

Значение `1` · Перечисление `EnvironmentBG`

Использует указанный цвет в качестве фона.

<a id="entry-a5e983ee09848b"></a>

### `ENV_BG_SKY`

Значение `2` · Перечисление `EnvironmentBG`

Использует в качестве фона изображение неба.

<a id="entry-a282d2536687e5"></a>

### `ENV_BG_CANVAS`

Значение `3` · Перечисление `EnvironmentBG`

Использовать указанный слой холста в качестве фона. Это может быть полезно для создания 2D-сцены в 3D-мире.

<a id="entry-b73bce4e35c2ac"></a>

### `ENV_BG_KEEP`

Значение `4` · Перечисление `EnvironmentBG`

Не очищает фон, использует в качестве фона то, что было отрендерено в последнем кадре.

<a id="entry-61aae73cefdc7f"></a>

### `ENV_BG_CAMERA_FEED`

Значение `5` · Перечисление `EnvironmentBG`

Отображает изображение с камеры в фоновом режиме.

<a id="entry-a74695a00df42c"></a>

### `ENV_BG_MAX`

Значение `6` · Перечисление `EnvironmentBG`

Представляет размер перечисления `EnvironmentBG`.

<a id="entry-0ce74531c2fea6"></a>

### `ENV_AMBIENT_SOURCE_BG`

Значение `0` · Перечисление `EnvironmentAmbientSource`

Соберите окружающий свет из любого источника, указанного в качестве фона.

<a id="entry-bcc78bb0232e8d"></a>

### `ENV_AMBIENT_SOURCE_DISABLED`

Значение `1` · Перечисление `EnvironmentAmbientSource`

Отключить внешнее освещение.

<a id="entry-0018d6d509e89b"></a>

### `ENV_AMBIENT_SOURCE_COLOR`

Значение `2` · Перечисление `EnvironmentAmbientSource`

Укажите определенный [Color](type-Color.md) для окружающего освещения.

<a id="entry-ee9cfa85bd79b9"></a>

### `ENV_AMBIENT_SOURCE_SKY`

Значение `3` · Перечисление `EnvironmentAmbientSource`

Собирает окружающий свет с [Sky](type-Sky.md) независимо от фона.

<a id="entry-711cb8ba2e5921"></a>

### `ENV_REFLECTION_SOURCE_BG`

Значение `0` · Перечисление `EnvironmentReflectionSource`

Использует фон для отражений.

<a id="entry-b727a9a9531b34"></a>

### `ENV_REFLECTION_SOURCE_DISABLED`

Значение `1` · Перечисление `EnvironmentReflectionSource`

Отключить отражение.

<a id="entry-ff9ae64453e7f7"></a>

### `ENV_REFLECTION_SOURCE_SKY`

Значение `2` · Перечисление `EnvironmentReflectionSource`

Использует [Sky](type-Sky.md) для отражений независимо от фона.

<a id="entry-1c379014716e0e"></a>

### `ENV_GLOW_BLEND_MODE_ADDITIVE`

Значение `0` · Перечисление `EnvironmentGlowBlendMode`

Добавляет эффект свечения в сцену.

<a id="entry-efb13f50f70b0d"></a>

### `ENV_GLOW_BLEND_MODE_SCREEN`

Значение `1` · Перечисление `EnvironmentGlowBlendMode`

Добавляет эффект свечения к сцене после изменения влияния свечения в зависимости от значения сцены; темные значения будут сильно подвержены влиянию свечения, а светлые — нет. Такой подход позволяет избежать чрезмерного усиления ярких значений из-за эффекта свечения. `Environment.tonemap_white` используется для определения максимального значения сцены, при котором свечение не должно оказывать никакого влияния. Если `Environment.tonemap_mode` установлен в `Environment.TONE_MAPPER_LINEAR`, а `Viewport.use_hdr_2d` имеет значение `true`, то в качестве максимального значения сцены будет использоваться `Window.get_output_max_linear_value` родительского окна.

<a id="entry-667d256a9619ba"></a>

### `ENV_GLOW_BLEND_MODE_SOFTLIGHT`

Значение `2` · Перечисление `EnvironmentGlowBlendMode`

Добавляет эффект свечения к тонированному изображению после изменения влияния свечения в зависимости от значения изображения; темные и светлые значения не будут подвержены влиянию свечения, а средние значения будут сильно подвержены его влиянию. Такой подход позволяет избежать чрезмерного увеличения яркости ярких значений из-за эффекта свечения. Свечение будет оказывать наибольшее влияние на значения изображения `0.25` и не будет оказывать никакого влияния при применении к значениям изображения больше `1.0`.
**Примечание:** Этот режим наложения не поддерживает вывод HDR, поскольку ожидает максимальное значение вывода `1.0`. Рекомендуется использовать другой режим наложения при рендеринге на HDR-экран.

<a id="entry-8e983e350969fd"></a>

### `ENV_GLOW_BLEND_MODE_REPLACE`

Значение `3` · Перечисление `EnvironmentGlowBlendMode`

Заменяет цвет всех пикселей эффектом свечения. Это можно использовать для имитации эффекта размытия на весь экран, настроив параметры свечения так, чтобы они соответствовали яркости исходного изображения, или для предварительного просмотра конфигурации свечения в редакторе.

<a id="entry-1902853cff4c25"></a>

### `ENV_GLOW_BLEND_MODE_MIX`

Значение `4` · Перечисление `EnvironmentGlowBlendMode`

Смешивает изображение свечения с изображением сцены. Лучше всего использовать с `Environment.glow_bloom`, чтобы избежать затемнения сцены.

<a id="entry-3a143575302c35"></a>

### `ENV_FOG_MODE_EXPONENTIAL`

Значение `0` · Перечисление `EnvironmentFogMode`

Используйте физическую модель тумана, определяемую в первую очередь плотностью тумана.

<a id="entry-be74de61449c4e"></a>

### `ENV_FOG_MODE_DEPTH`

Значение `1` · Перечисление `EnvironmentFogMode`

Используйте простую модель тумана, определяемую начальным и конечным положениями и пользовательской кривой. Хотя эта модель не является физически точной, она может быть полезна, когда вам нужен более художественный контроль.

<a id="entry-0e7f0683e14314"></a>

### `ENV_TONE_MAPPER_LINEAR`

Значение `0` · Перечисление `EnvironmentToneMapper`

Не изменяет цветовые данные, что приводит к линейной кривой тональной компрессии, которая неестественно обрезает яркие значения, из-за чего яркое освещение выглядит пересвеченным. Самый простой и быстрый тональный компрессионный фильтр.

<a id="entry-c6f51987a551e7"></a>

### `ENV_TONE_MAPPER_REINHARD`

Значение `1` · Перечисление `EnvironmentToneMapper`

Простая кривая тональной компрессии, которая сглаживает яркие значения, чтобы предотвратить обрезку. Это приводит к изображению, которое может выглядеть тусклым и малоконтрастным. Медленнее, чем `ENV_TONE_MAPPER_LINEAR`.
**Примечание:** Если `Environment.tonemap_white` оставить на значении по умолчанию `1.0`, `ENV_TONE_MAPPER_REINHARD` создает изображение, идентичное `ENV_TONE_MAPPER_LINEAR`.

<a id="entry-959a444fee7209"></a>

### `ENV_TONE_MAPPER_FILMIC`

Значение `2` · Перечисление `EnvironmentToneMapper`

Использует кривую тонального отображения, аналогичную пленочной, чтобы предотвратить обрезку ярких значений и обеспечить лучший контраст, чем `ENV_TONE_MAPPER_REINHARD`. Немного медленнее, чем `ENV_TONE_MAPPER_REINHARD`.
**Примечание:** Этот тональный преобразователь не поддерживает вывод HDR, поскольку он выдает изображение в диапазоне SDR. Рекомендуется использовать другой тональный преобразователь при рендеринге на HDR-экран.

<a id="entry-df91057f9feb29"></a>

### `ENV_TONE_MAPPER_ACES`

Значение `3` · Перечисление `EnvironmentToneMapper`

Использует высококонтрастную кривую тонального отображения, похожую на пленочную, и уменьшает насыщенность ярких значений для более реалистичного вида. Работает немного медленнее, чем `ENV_TONE_MAPPER_FILMIC`.
**Примечание:** Этот оператор тонального отображения называется "ACES Fitted" в Godot 3.x.
**Примечание:** Этот тональный преобразователь не поддерживает вывод HDR, поскольку он выдает изображение в диапазоне SDR. Рекомендуется использовать другой тональный преобразователь при рендеринге на HDR-экран.

<a id="entry-185b5f1c5859f1"></a>

### `ENV_TONE_MAPPER_AGX`

Значение `4` · Перечисление `EnvironmentToneMapper`

Использует регулируемую кривую тонального отображения, аналогичную пленочной, и снижает насыщенность ярких значений для более реалистичного вида. Лучше других тональных преобразователей сохраняет оттенок цветов при их увеличении яркости. Самый медленный вариант тонального отображения.

<a id="entry-eb480ede982418"></a>

### `ENV_SSR_ROUGHNESS_QUALITY_DISABLED`

Значение `0` · Перечисление `EnvironmentSSRRoughnessQuality`

Самое низкое качество фильтра шероховатости для отражений в пространстве экрана. Грубые материалы не будут иметь более размытых отражений в пространстве экрана по сравнению с гладкими (не шероховатыми) материалами. Это самый быстрый вариант.

<a id="entry-0e60acad718413"></a>

### `ENV_SSR_ROUGHNESS_QUALITY_LOW`

Значение `1` · Перечисление `EnvironmentSSRRoughnessQuality`

Низкое качество фильтра шероховатости для отражений в экранном пространстве.

<a id="entry-3c50c5080a6a7b"></a>

### `ENV_SSR_ROUGHNESS_QUALITY_MEDIUM`

Значение `2` · Перечисление `EnvironmentSSRRoughnessQuality`

Среднее качество фильтра шероховатости для отражений в пространстве экрана.

<a id="entry-5f1fdbee3fddf4"></a>

### `ENV_SSR_ROUGHNESS_QUALITY_HIGH`

Значение `3` · Перечисление `EnvironmentSSRRoughnessQuality`

Высокое качество фильтра шероховатости для отражений в пространстве экрана. Это самый медленный вариант.

<a id="entry-a1ace967b84bd1"></a>

### `ENV_SSAO_QUALITY_VERY_LOW`

Значение `0` · Перечисление `EnvironmentSSAOQuality`

Самое низкое качество окклюзии окружающего пространства экрана.

<a id="entry-5876c425f3476d"></a>

### `ENV_SSAO_QUALITY_LOW`

Значение `1` · Перечисление `EnvironmentSSAOQuality`

Низкое качество окклюзии окружающего пространства экрана.

<a id="entry-142eac4c157984"></a>

### `ENV_SSAO_QUALITY_MEDIUM`

Значение `2` · Перечисление `EnvironmentSSAOQuality`

Окклюзия окружающего пространства на экране среднего качества.

<a id="entry-fcfeab704b0f2f"></a>

### `ENV_SSAO_QUALITY_HIGH`

Значение `3` · Перечисление `EnvironmentSSAOQuality`

Высококачественная окклюзия окружающего пространства экрана.

<a id="entry-ceb1f62f9a625c"></a>

### `ENV_SSAO_QUALITY_ULTRA`

Значение `4` · Перечисление `EnvironmentSSAOQuality`

Окружающая окклюзия экранного пространства высочайшего качества. Использует адаптивную целевую настройку, которую можно динамически настраивать для плавного баланса производительности и визуального качества.

<a id="entry-333c4417410212"></a>

### `ENV_SSIL_QUALITY_VERY_LOW`

Значение `0` · Перечисление `EnvironmentSSILQuality`

Самое низкое качество непрямого освещения экранного пространства.

<a id="entry-14cf1743abbbad"></a>

### `ENV_SSIL_QUALITY_LOW`

Значение `1` · Перечисление `EnvironmentSSILQuality`

Непрямое освещение экранного пространства низкого качества.

<a id="entry-ff8a4bfa8d76cb"></a>

### `ENV_SSIL_QUALITY_MEDIUM`

Значение `2` · Перечисление `EnvironmentSSILQuality`

Высококачественное непрямое освещение экранного пространства.

<a id="entry-220342f116fd0b"></a>

### `ENV_SSIL_QUALITY_HIGH`

Значение `3` · Перечисление `EnvironmentSSILQuality`

Высококачественное непрямое освещение экранного пространства.

<a id="entry-f009232612dac8"></a>

### `ENV_SSIL_QUALITY_ULTRA`

Значение `4` · Перечисление `EnvironmentSSILQuality`

Непрямое освещение экранного пространства высочайшего качества. Использует адаптивную целевую настройку, которую можно динамически регулировать для плавного баланса производительности и визуального качества.

<a id="entry-188b7f67751502"></a>

### `ENV_SDFGI_Y_SCALE_50_PERCENT`

Значение `0` · Перечисление `EnvironmentSDFGIYScale`

Используйте масштаб 50% для SDFGI по оси Y (вертикальной). Ячейки SDFGI будут в два раза короче своей ширины. Это позволяет повысить детализацию GI и уменьшить утечку света при тонких полах и потолках. Обычно это лучший выбор для сцен, в которых не так много вертикальности.

<a id="entry-7845828456dd4e"></a>

### `ENV_SDFGI_Y_SCALE_75_PERCENT`

Значение `1` · Перечисление `EnvironmentSDFGIYScale`

Используйте 75% масштаб для SDFGI на оси Y (вертикальной). Это баланс между 50% и 100% шкалами Y SDFGI.

<a id="entry-5addc1c98efca4"></a>

### `ENV_SDFGI_Y_SCALE_100_PERCENT`

Значение `2` · Перечисление `EnvironmentSDFGIYScale`

Используйте масштаб 100% для SDFGI на оси Y (вертикальной). Ячейки SDFGI будут такими же высокими, как и широкими. Обычно это лучший выбор для сцен с высокой вертикальностью. Недостатком является то, что утечка света может стать более заметной при тонких полах и потолках.

<a id="entry-902b50a497e12b"></a>

### `ENV_SDFGI_RAY_COUNT_4`

Значение `0` · Перечисление `EnvironmentSDFGIRayCount`

Выбрасывать 4 луча на кадр при схождении SDFGI. Это имеет самые низкие требования к GPU, но создает самый шумный результат.

<a id="entry-51481f9309f38a"></a>

### `ENV_SDFGI_RAY_COUNT_8`

Значение `1` · Перечисление `EnvironmentSDFGIRayCount`

При схождении SDFGI отбрасывать 8 лучей на кадр.

<a id="entry-eb13b6ffdc3523"></a>

### `ENV_SDFGI_RAY_COUNT_16`

Значение `2` · Перечисление `EnvironmentSDFGIRayCount`

При схождении SDFGI отбрасывать 16 лучей на кадр.

<a id="entry-b97dbbbe0cd6c2"></a>

### `ENV_SDFGI_RAY_COUNT_32`

Значение `3` · Перечисление `EnvironmentSDFGIRayCount`

При схождении SDFGI отбрасывать 32 луча на кадр.

<a id="entry-a1a36393913b83"></a>

### `ENV_SDFGI_RAY_COUNT_64`

Значение `4` · Перечисление `EnvironmentSDFGIRayCount`

При схождении SDFGI отбрасывать 64 луча на кадр.

<a id="entry-8130bd0dc1d614"></a>

### `ENV_SDFGI_RAY_COUNT_96`

Значение `5` · Перечисление `EnvironmentSDFGIRayCount`

Выбрасывать 96 лучей на кадр при схождении SDFGI. Это предъявляет высокие требования к GPU.

<a id="entry-9a780607f29ed1"></a>

### `ENV_SDFGI_RAY_COUNT_128`

Значение `6` · Перечисление `EnvironmentSDFGIRayCount`

Выбрасывать 128 лучей на кадр при схождении SDFGI. Это имеет очень высокие требования к GPU, но создает наименее шумный результат.

<a id="entry-13f24f6a2009fd"></a>

### `ENV_SDFGI_RAY_COUNT_MAX`

Значение `7` · Перечисление `EnvironmentSDFGIRayCount`

Представляет размер перечисления `EnvironmentSDFGIRayCount`.

<a id="entry-58abd34b5f2fa4"></a>

### `ENV_SDFGI_CONVERGE_IN_5_FRAMES`

Значение `0` · Перечисление `EnvironmentSDFGIFramesToConverge`

Сведение SDFGI по 5 кадрам. Это наиболее отзывчивый вариант, но создает наиболее шумный результат при заданном количестве лучей.

<a id="entry-5b270d43170a5c"></a>

### `ENV_SDFGI_CONVERGE_IN_10_FRAMES`

Значение `1` · Перечисление `EnvironmentSDFGIFramesToConverge`

Настройте SDFGI для полной конвергенции за 10 кадров.

<a id="entry-79029341e689a1"></a>

### `ENV_SDFGI_CONVERGE_IN_15_FRAMES`

Значение `2` · Перечисление `EnvironmentSDFGIFramesToConverge`

Настройте SDFGI для полной конвергенции за 15 кадров.

<a id="entry-1c17b45efbbcef"></a>

### `ENV_SDFGI_CONVERGE_IN_20_FRAMES`

Значение `3` · Перечисление `EnvironmentSDFGIFramesToConverge`

Настройте SDFGI для полной конвергенции более 20 кадров.

<a id="entry-cc44869b694c30"></a>

### `ENV_SDFGI_CONVERGE_IN_25_FRAMES`

Значение `4` · Перечисление `EnvironmentSDFGIFramesToConverge`

Настройте SDFGI для полной конвергенции в течение 25 кадров.

<a id="entry-cb7addc6d91dff"></a>

### `ENV_SDFGI_CONVERGE_IN_30_FRAMES`

Значение `5` · Перечисление `EnvironmentSDFGIFramesToConverge`

Настройте SDFGI для полной сходимости за 30 кадров. Это наименее отзывчивый вариант, но создает наименее шумный результат при заданном количестве лучей.

<a id="entry-b8d96668bbfee2"></a>

### `ENV_SDFGI_CONVERGE_MAX`

Значение `6` · Перечисление `EnvironmentSDFGIFramesToConverge`

Представляет размер перечисления `EnvironmentSDFGIFramesToConverge`.

<a id="entry-537618b37b4588"></a>

### `ENV_SDFGI_UPDATE_LIGHT_IN_1_FRAME`

Значение `0` · Перечисление `EnvironmentSDFGIFramesToUpdateLight`

Обновить непрямой свет от динамического освещения в SDFGI за 1 кадр. Это самый отзывчивый вариант, но имеет самые высокие требования к GPU.

<a id="entry-565477a5420aec"></a>

### `ENV_SDFGI_UPDATE_LIGHT_IN_2_FRAMES`

Значение `1` · Перечисление `EnvironmentSDFGIFramesToUpdateLight`

Обновление непрямого света от динамических источников света в SDFGI на протяжении 2 кадров.

<a id="entry-424ccc0a9f54ee"></a>

### `ENV_SDFGI_UPDATE_LIGHT_IN_4_FRAMES`

Значение `2` · Перечисление `EnvironmentSDFGIFramesToUpdateLight`

Обновление непрямого света от динамических источников света в SDFGI на протяжении 4 кадров.

<a id="entry-15f0ede3395712"></a>

### `ENV_SDFGI_UPDATE_LIGHT_IN_8_FRAMES`

Значение `3` · Перечисление `EnvironmentSDFGIFramesToUpdateLight`

Обновление непрямого света от динамических источников света в SDFGI на протяжении 8 кадров.

<a id="entry-4d39eaaddc589a"></a>

### `ENV_SDFGI_UPDATE_LIGHT_IN_16_FRAMES`

Значение `4` · Перечисление `EnvironmentSDFGIFramesToUpdateLight`

Обновить непрямой свет из динамического освещения в SDFGI более 16 кадров. Это наименее отзывчивый вариант, но имеет самые низкие требования к GPU.

<a id="entry-4b9caedb6603b4"></a>

### `ENV_SDFGI_UPDATE_LIGHT_MAX`

Значение `5` · Перечисление `EnvironmentSDFGIFramesToUpdateLight`

Представляет размер перечисления `EnvironmentSDFGIFramesToUpdateLight`.

<a id="entry-b4fa16032ac3c2"></a>

### `SUB_SURFACE_SCATTERING_QUALITY_DISABLED`

Значение `0` · Перечисление `SubSurfaceScatteringQuality`

Полностью отключает подповерхностное рассеивание, даже для материалов, у которых `BaseMaterial3D.subsurf_scatter_enabled` установлен на `true`. Это имеет самые низкие требования к графическому процессору.

<a id="entry-379b34fba516b9"></a>

### `SUB_SURFACE_SCATTERING_QUALITY_LOW`

Значение `1` · Перечисление `SubSurfaceScatteringQuality`

Низкое качество подповерхностного рассеяния.

<a id="entry-6f70708ef1ef3b"></a>

### `SUB_SURFACE_SCATTERING_QUALITY_MEDIUM`

Значение `2` · Перечисление `SubSurfaceScatteringQuality`

Среднее качество подповерхностного рассеяния.

<a id="entry-8f9cb3a879779d"></a>

### `SUB_SURFACE_SCATTERING_QUALITY_HIGH`

Значение `3` · Перечисление `SubSurfaceScatteringQuality`

Высокое качество подповерхностного рассеивания. Это имеет самые высокие требования к GPU.

<a id="entry-e6847ebff311f9"></a>

### `DOF_BOKEH_BOX`

Значение `0` · Перечисление `DOFBokehShape`

Рассчитайте размытие глубины резкости, используя блочный фильтр. Самый быстрый вариант, но приводит к появлению явных линий в шаблоне размытия.

<a id="entry-9d8ad7cd38b444"></a>

### `DOF_BOKEH_HEXAGON`

Значение `1` · Перечисление `DOFBokehShape`

Вычисляет размытие глубины резкости с помощью фильтра в форме шестиугольника.

<a id="entry-cc6f627c32781c"></a>

### `DOF_BOKEH_CIRCLE`

Значение `2` · Перечисление `DOFBokehShape`

Вычисляет размытие глубины резкости с помощью фильтра в форме круга. Лучшее качество и наиболее реалистичный, но самый медленный. Используйте только для областей, где большая часть производительности может быть выделена на постобработку (например, катсцены).

<a id="entry-e90eb0f7802572"></a>

### `DOF_BLUR_QUALITY_VERY_LOW`

Значение `0` · Перечисление `DOFBlurQuality`

Размытие глубины резкости самого низкого качества. Это самая быстрая настройка, но вы можете увидеть артефакты фильтрации.

<a id="entry-3737f337c8a1ca"></a>

### `DOF_BLUR_QUALITY_LOW`

Значение `1` · Перечисление `DOFBlurQuality`

Низкое качество размытия глубины резкости.

<a id="entry-255d65587f1f1d"></a>

### `DOF_BLUR_QUALITY_MEDIUM`

Значение `2` · Перечисление `DOFBlurQuality`

Среднее качество размытия глубины резкости.

<a id="entry-9798077365870a"></a>

### `DOF_BLUR_QUALITY_HIGH`

Значение `3` · Перечисление `DOFBlurQuality`

Высочайшее качество размытия глубины резкости. Результат — максимально плавное размытие за счет использования наибольшего количества образцов, но также значительно медленнее.

<a id="entry-0f75da675e7575"></a>

### `INSTANCE_NONE`

Значение `0` · Перечисление `InstanceType`

Экземпляр не имеет типа.

<a id="entry-0bb46266a8c884"></a>

### `INSTANCE_MESH`

Значение `1` · Перечисление `InstanceType`

Экземпляр представляет собой сетку.

<a id="entry-4657231bf6a7da"></a>

### `INSTANCE_MULTIMESH`

Значение `2` · Перечисление `InstanceType`

Экземпляр представляет собой многосетку.

<a id="entry-81101bb3e17234"></a>

### `INSTANCE_PARTICLES`

Значение `3` · Перечисление `InstanceType`

Данный экземпляр - источник частиц.

<a id="entry-c4f073baec2e5c"></a>

### `INSTANCE_PARTICLES_COLLISION`

Значение `4` · Перечисление `InstanceType`

Экземпляр представляет собой форму столкновения GPUParticles.

<a id="entry-3817183e584bfc"></a>

### `INSTANCE_LIGHT`

Значение `5` · Перечисление `InstanceType`

Экземпляр представляет собой свет.

<a id="entry-981d12cfd85e0c"></a>

### `INSTANCE_REFLECTION_PROBE`

Значение `6` · Перечисление `InstanceType`

Данный экземпляр - проба отражения.

<a id="entry-a27583fd3ab849"></a>

### `INSTANCE_DECAL`

Значение `7` · Перечисление `InstanceType`

Экземпляр представляет собой декаль.

<a id="entry-58e52075b8494d"></a>

### `INSTANCE_VOXEL_GI`

Значение `8` · Перечисление `InstanceType`

Экземпляр представляет собой VoxelGI.

<a id="entry-27d5cd6ad3a783"></a>

### `INSTANCE_LIGHTMAP`

Значение `9` · Перечисление `InstanceType`

Экземпляр представляет собой карту освещения.

<a id="entry-15a15716e725ea"></a>

### `INSTANCE_OCCLUDER`

Значение `10` · Перечисление `InstanceType`

Экземпляр представляет собой окклюдер, исключающий окклюзию.

<a id="entry-1dee0396935f70"></a>

### `INSTANCE_VISIBLITY_NOTIFIER`

Значение `11` · Перечисление `InstanceType`

Экземпляр представляет собой видимое на экране уведомление.

<a id="entry-8197c8aab0e6b3"></a>

### `INSTANCE_FOG_VOLUME`

Значение `12` · Перечисление `InstanceType`

Экземпляр представляет собой туманный объем.

<a id="entry-6355b7cddf0005"></a>

### `INSTANCE_MAX`

Значение `13` · Перечисление `InstanceType`

Представляет размер перечисления `InstanceType`.

<a id="entry-0161aadec6982d"></a>

### `INSTANCE_GEOMETRY_MASK`

Значение `14` · Перечисление `InstanceType`

Комбинация флагов экземпляров геометрии (сетка, multimesh, immediate и частицы).

<a id="entry-12398cc681a5f6"></a>

### `INSTANCE_FLAG_USE_BAKED_LIGHT`

Значение `0` · Перечисление `InstanceFlags`

Позволяет использовать экземпляр в запеченном освещении.

<a id="entry-9826966cfba097"></a>

### `INSTANCE_FLAG_USE_DYNAMIC_GI`

Значение `1` · Перечисление `InstanceFlags`

Позволяет использовать экземпляр с динамическим глобальным освещением.

<a id="entry-795a62ced80818"></a>

### `INSTANCE_FLAG_DRAW_NEXT_FRAME_IF_VISIBLE`

Значение `2` · Перечисление `InstanceFlags`

Если установлено, вручную запрашивает рисование геометрии в следующем кадре.

<a id="entry-75a145f7d204b4"></a>

### `INSTANCE_FLAG_IGNORE_OCCLUSION_CULLING`

Значение `3` · Перечисление `InstanceFlags`

Всегда рисует, даже если экземпляр будет отбракован в результате исключения окклюзии. Не влияет на отсечение усеченного изображения.

<a id="entry-222c34662cab07"></a>

### `INSTANCE_FLAG_MAX`

Значение `4` · Перечисление `InstanceFlags`

Представляет размер перечисления `InstanceFlags`.

<a id="entry-d5f93c4a3fe24e"></a>

### `SHADOW_CASTING_SETTING_OFF`

Значение `0` · Перечисление `ShadowCastingSetting`

Отключает тени в данном экземпляре.

<a id="entry-e3fa34c009be5f"></a>

### `SHADOW_CASTING_SETTING_ON`

Значение `1` · Перечисление `ShadowCastingSetting`

Отбрасывает тени от этого экземпляра.

<a id="entry-72899bce4e3644"></a>

### `SHADOW_CASTING_SETTING_DOUBLE_SIDED`

Значение `2` · Перечисление `ShadowCastingSetting`

Отключить отбраковку задней поверхности при рендеринге тени объекта. Это немного медленнее, но может привести к более правильным теням.

<a id="entry-ca66a3432353ab"></a>

### `SHADOW_CASTING_SETTING_SHADOWS_ONLY`

Значение `3` · Перечисление `ShadowCastingSetting`

Отрисовывать только тени от объекта. Сам объект не будет отрисован.

<a id="entry-b0e337904441c8"></a>

### `VISIBILITY_RANGE_FADE_DISABLED`

Значение `0` · Перечисление `VisibilityRangeFadeMode` · keywords `LOD_FADE_DISABLED`

Отключить затухание диапазона видимости для данного экземпляра.

<a id="entry-ef04f8398f191b"></a>

### `VISIBILITY_RANGE_FADE_SELF`

Значение `1` · Перечисление `VisibilityRangeFadeMode` · keywords `LOD_FADE_SELF`

Скрыть указанный экземпляр, когда он приближается к границам диапазона видимости.

<a id="entry-aec03b9534fc59"></a>

### `VISIBILITY_RANGE_FADE_DEPENDENCIES`

Значение `2` · Перечисление `VisibilityRangeFadeMode` · keywords `LOD_FADE_DEPENDENCIES`

Показывать зависимости данного экземпляра при достижении пределов его диапазона видимости.

<a id="entry-cb81f7a115fa9b"></a>

### `BAKE_CHANNEL_ALBEDO_ALPHA`

Значение `0` · Перечисление `BakeChannels`

Индекс [Image](type-Image.md) в массиве [Image](type-Image.md)-ов, возвращаемом `bake_render_uv2`. Изображение использует `Image.FORMAT_RGBA8` и содержит цвет альбедо в каналах `.rgb` и альфа в канале `.a`.

<a id="entry-0182355342be07"></a>

### `BAKE_CHANNEL_NORMAL`

Значение `1` · Перечисление `BakeChannels`

Индекс [Image](type-Image.md) в массиве [Image](type-Image.md)-ов, возвращаемом `bake_render_uv2`. Изображение использует `Image.FORMAT_RGBA8` и содержит попиксельную нормаль объекта в каналах `.rgb` и ничего в канале `.a`. Попиксельная нормаль кодируется как `normal * 0.5 + 0.5`.

<a id="entry-66983f586d4645"></a>

### `BAKE_CHANNEL_ORM`

Значение `2` · Перечисление `BakeChannels`

Индекс [Image](type-Image.md) в массиве [Image](type-Image.md)-ов, возвращаемом `bake_render_uv2`. Изображение использует `Image.FORMAT_RGBA8` и содержит окружающее затенение (только из материала и декалей) в канале `.r`, шероховатость в канале `.g`, металлик в канале `.b` и величину подповерхностного рассеивания в канале `.a`.

<a id="entry-95f1e0a122c835"></a>

### `BAKE_CHANNEL_EMISSION`

Значение `3` · Перечисление `BakeChannels`

Индекс [Image](type-Image.md) в массиве [Image](type-Image.md)-ов, возвращаемом `bake_render_uv2`. Изображение использует `Image.FORMAT_RGBAH` и содержит цвет излучения в каналах `.rgb` и ничего в канале `.a`.

<a id="entry-d790988f467660"></a>

### `CANVAS_TEXTURE_CHANNEL_DIFFUSE`

Значение `0` · Перечисление `CanvasTextureChannel`

Рассеянная текстура холста (`CanvasTexture.diffuse_texture`).

<a id="entry-9b7b8d63387887"></a>

### `CANVAS_TEXTURE_CHANNEL_NORMAL`

Значение `1` · Перечисление `CanvasTextureChannel`

Текстура холста карты нормалей (`CanvasTexture.normal_texture`).

<a id="entry-70cbc95869681c"></a>

### `CANVAS_TEXTURE_CHANNEL_SPECULAR`

Значение `2` · Перечисление `CanvasTextureChannel`

Текстура холста карты отражений (`CanvasTexture.specular_texture`).

<a id="entry-aa6c61ccae8a79"></a>

### `NINE_PATCH_STRETCH`

Значение `0` · Перечисление `NinePatchAxisMode`

Девятый патч растягивается там, где это необходимо.

<a id="entry-c4f911099932d2"></a>

### `NINE_PATCH_TILE`

Значение `1` · Перечисление `NinePatchAxisMode`

Девятый патч заполняются тайлами там, где это необходимо.

<a id="entry-8d724ecffa9e31"></a>

### `NINE_PATCH_TILE_FIT`

Значение `2` · Перечисление `NinePatchAxisMode`

Девятый патч заполняется тайлами там, где это необходимо, и при необходимости немного их растягивает.

<a id="entry-cf18a09a2406af"></a>

### `CANVAS_ITEM_TEXTURE_FILTER_DEFAULT`

Значение `0` · Перечисление `CanvasItemTextureFilter`

Использует режим фильтра по умолчанию для этого [Viewport](type-Viewport.md).

<a id="entry-a3cd9e5b7a87a4"></a>

### `CANVAS_ITEM_TEXTURE_FILTER_NEAREST`

Значение `1` · Перечисление `CanvasItemTextureFilter`

Фильтр текстуры считывает только ближайший пиксель. Это делает текстуру пикселизированной вблизи и зернистой на расстоянии (из-за того, что mip-карты не сэмплируются).

<a id="entry-802339b59253b8"></a>

### `CANVAS_ITEM_TEXTURE_FILTER_LINEAR`

Значение `2` · Перечисление `CanvasItemTextureFilter`

Фильтр текстуры смешивает ближайшие 4 пикселя. Это делает текстуру гладкой вблизи и зернистой на расстоянии (из-за того, что mip-карты не сэмплируются).

<a id="entry-918c0f06d4b0f9"></a>

### `CANVAS_ITEM_TEXTURE_FILTER_NEAREST_WITH_MIPMAPS`

Значение `3` · Перечисление `CanvasItemTextureFilter`

Фильтр текстуры считывает данные с ближайшего пикселя и смешивает данные между двумя ближайшими mip-картами (или использует ближайшую mip-карту, если `ProjectSettings.rendering/textures/default_filters/use_nearest_mipmap_filter` имеет значение `true`). Это делает текстуру пикселизированной вблизи и гладкой на расстоянии. 
Используйте это для текстур, не являющихся пиксельным искусством, которые можно просматривать в низком масштабе (например, из-за масштабирования [Camera2D](type-Camera2D.md) или масштабирования спрайтов), поскольку mip-карты важны для сглаживания пикселей, которые меньше пикселей на экране.

<a id="entry-81380985142daa"></a>

### `CANVAS_ITEM_TEXTURE_FILTER_LINEAR_WITH_MIPMAPS`

Значение `4` · Перечисление `CanvasItemTextureFilter`

Фильтр текстуры смешивает ближайшие 4 пикселя и ближайшие 2 mip-карты (или использует ближайшую mip-карту, если `ProjectSettings.rendering/textures/default_filters/use_nearest_mipmap_filter` имеет значение `true`). Это делает текстуру гладкой вблизи и гладкой на расстоянии. 
Используйте это для текстур непиксельной графики, которые можно просматривать в низком масштабе (например, из-за масштабирования [Camera2D](type-Camera2D.md) или масштабирования спрайтов), поскольку mip-карты важны для сглаживания пикселей, которые меньше пикселей на экране.

<a id="entry-f5fe55f389625c"></a>

### `CANVAS_ITEM_TEXTURE_FILTER_NEAREST_WITH_MIPMAPS_ANISOTROPIC`

Значение `5` · Перечисление `CanvasItemTextureFilter`

Текстурный фильтр считывает данные с ближайшего пикселя и смешивает два mip-текстурных отображения (или использует ближайшее mip-текстурное отображение, если `ProjectSettings.rendering/textures/default_filters/use_nearest_mipmap_filter` имеет значение `true`) на основе угла между поверхностью и видом камеры. Это делает текстуру пикселизированной вблизи и гладкой на расстоянии. Анизотропная фильтрация улучшает качество текстуры на поверхностях, которые находятся почти на одной линии с камерой, но работает немного медленнее. Уровень анизотропной фильтрации можно изменить, настроив `ProjectSettings.rendering/textures/default_filters/anisotropic_filtering_level`.
**Примечание:** Этот текстурный фильтр редко бывает полезен в 2D-проектах. `CANVAS_ITEM_TEXTURE_FILTER_NEAREST_WITH_MIPMAPS` обычно более подходит в этом случае.

<a id="entry-be444245a3a1f6"></a>

### `CANVAS_ITEM_TEXTURE_FILTER_LINEAR_WITH_MIPMAPS_ANISOTROPIC`

Значение `6` · Перечисление `CanvasItemTextureFilter`

Фильтр текстуры смешивает ближайшие 4 пикселя и смешивает 2 mip-карты (или использует ближайшую mip-карту, если `ProjectSettings.rendering/textures/default_filters/use_nearest_mipmap_filter` имеет значение `true`) на основе угла между поверхностью и видом камеры. Это делает текстуру гладкой вблизи и гладкой на расстоянии. Анизотропная фильтрация улучшает качество текстуры на поверхностях, которые почти совпадают с камерой, но немного медленнее. Уровень анизотропной фильтрации можно изменить, настроив `ProjectSettings.rendering/textures/default_filters/anisotropic_filtering_level`.
**Примечание:** Этот фильтр текстуры редко полезен в 2D-проектах. `CANVAS_ITEM_TEXTURE_FILTER_LINEAR_WITH_MIPMAPS` обычно более подходит в этом случае.

<a id="entry-872dd95a62725e"></a>

### `CANVAS_ITEM_TEXTURE_FILTER_MAX`

Значение `7` · Перечисление `CanvasItemTextureFilter`

Максимальное значение для перечисления `CanvasItemTextureFilter`.

<a id="entry-a361985b1bbd9e"></a>

### `CANVAS_ITEM_TEXTURE_REPEAT_DEFAULT`

Значение `0` · Перечисление `CanvasItemTextureRepeat`

Использует режим повтора по умолчанию для этого [Viewport](type-Viewport.md).

<a id="entry-d470d431445628"></a>

### `CANVAS_ITEM_TEXTURE_REPEAT_DISABLED`

Значение `1` · Перечисление `CanvasItemTextureRepeat`

Отключает повторение текстур. Вместо этого при считывании UV за пределами диапазона 0-1 значение будет прижато к краю текстуры, что приведет к растянутому виду границ текстуры.

<a id="entry-0a4c4b4d4e1499"></a>

### `CANVAS_ITEM_TEXTURE_REPEAT_ENABLED`

Значение `2` · Перечисление `CanvasItemTextureRepeat`

Позволяет текстуре повторяться, когда координаты UV выходят за пределы диапазона 0-1. При использовании одного из режимов линейной фильтрации это может привести к появлению артефактов на краях текстуры, когда сэмплер фильтрует края текстуры.

<a id="entry-909202e03eb9bf"></a>

### `CANVAS_ITEM_TEXTURE_REPEAT_MIRROR`

Значение `3` · Перечисление `CanvasItemTextureRepeat`

При повторении переворачивайте текстуру так, чтобы края совпадали, а не резко менялись.

<a id="entry-83815162425ed7"></a>

### `CANVAS_ITEM_TEXTURE_REPEAT_MAX`

Значение `4` · Перечисление `CanvasItemTextureRepeat`

Максимальное значение для перечисления `CanvasItemTextureRepeat`.

<a id="entry-e13f5cb7f89480"></a>

### `CANVAS_GROUP_MODE_DISABLED`

Значение `0` · Перечисление `CanvasGroupMode`

Дочерний элемент рисуется поверх родительского и не обрезается.

<a id="entry-5bdd60bbfb0950"></a>

### `CANVAS_GROUP_MODE_CLIP_ONLY`

Значение `1` · Перечисление `CanvasGroupMode`

Parent используется только для обрезки. Child обрезается до видимой области родителя, родитель не рисуется.

<a id="entry-345cab6de8a9b1"></a>

### `CANVAS_GROUP_MODE_CLIP_AND_DRAW`

Значение `2` · Перечисление `CanvasGroupMode`

Родительский элемент используется для обрезки дочернего элемента, но родительский элемент также рисуется под дочерним элементом, как обычно, перед обрезкой дочернего элемента до его видимой области.

<a id="entry-eb56c2fac59c28"></a>

### `CANVAS_GROUP_MODE_TRANSPARENT`

Значение `3` · Перечисление `CanvasGroupMode`

Выбирает прозрачный режим отрисовки группы canvas.

<a id="entry-56c10a5996680c"></a>

### `CANVAS_LIGHT_MODE_POINT`

Значение `0` · Перечисление `CanvasLightMode`

2D точечный источник света (см. [PointLight2D](type-PointLight2D.md)).

<a id="entry-56cabbd24260bb"></a>

### `CANVAS_LIGHT_MODE_DIRECTIONAL`

Значение `1` · Перечисление `CanvasLightMode`

2D направленный (солнце/луна) свет (см. [DirectionalLight2D](type-DirectionalLight2D.md)).

<a id="entry-854c67f722d0a8"></a>

### `CANVAS_LIGHT_BLEND_MODE_ADD`

Значение `0` · Перечисление `CanvasLightBlendMode`

Добавляет легкую цветовую добавку к холсту.

<a id="entry-e3da26965b3cf7"></a>

### `CANVAS_LIGHT_BLEND_MODE_SUB`

Значение `1` · Перечисление `CanvasLightBlendMode`

Добавляет на холст светлый субтрактивный цвет.

<a id="entry-2aec5c1e66d0f1"></a>

### `CANVAS_LIGHT_BLEND_MODE_MIX`

Значение `2` · Перечисление `CanvasLightBlendMode`

Свет добавляет цвет в зависимости от прозрачности.

<a id="entry-1dc6dd0f4cd6cc"></a>

### `CANVAS_LIGHT_FILTER_NONE`

Значение `0` · Перечисление `CanvasLightShadowFilter`

Не применяйте фильтр к светлым теням на холсте.

<a id="entry-6e7014f05c65d9"></a>

### `CANVAS_LIGHT_FILTER_PCF5`

Значение `1` · Перечисление `CanvasLightShadowFilter`

Используйте фильтрацию PCF5 для фильтрации теней от света на холсте.

<a id="entry-4db6eeae9b2433"></a>

### `CANVAS_LIGHT_FILTER_PCF13`

Значение `2` · Перечисление `CanvasLightShadowFilter`

Используйте фильтрацию PCF13 для фильтрации теней на холсте.

<a id="entry-e11e5ccf3e3263"></a>

### `CANVAS_LIGHT_FILTER_MAX`

Значение `3` · Перечисление `CanvasLightShadowFilter`

Максимальное значение перечисления `CanvasLightShadowFilter`.

<a id="entry-641b34a89bf322"></a>

### `CANVAS_OCCLUDER_POLYGON_CULL_DISABLED`

Значение `0` · Перечисление `CanvasOccluderPolygonCullMode`

Отбраковка окклюдера холста отключена.

<a id="entry-3c6f6036bf2461"></a>

### `CANVAS_OCCLUDER_POLYGON_CULL_CLOCKWISE`

Значение `1` · Перечисление `CanvasOccluderPolygonCullMode`

Отбраковка холста-окклюдера производится по часовой стрелке.

<a id="entry-0456aa262eeecd"></a>

### `CANVAS_OCCLUDER_POLYGON_CULL_COUNTER_CLOCKWISE`

Значение `2` · Перечисление `CanvasOccluderPolygonCullMode`

Отбраковка холста-окклюдера производится против часовой стрелки.

<a id="entry-cb343234f10615"></a>

### `GLOBAL_VAR_TYPE_BOOL`

Значение `0` · Перечисление `GlobalShaderParameterType`

Логический глобальный параметр шейдера (`global uniform bool ...`).

<a id="entry-22b47ead873a62"></a>

### `GLOBAL_VAR_TYPE_BVEC2`

Значение `1` · Перечисление `GlobalShaderParameterType`

Глобальный параметр шейдера 2-мерного логического вектора (`global uniform bvec2 ...`).

<a id="entry-24410f4cabde1d"></a>

### `GLOBAL_VAR_TYPE_BVEC3`

Значение `2` · Перечисление `GlobalShaderParameterType`

Глобальный параметр шейдера 3-мерного логического вектора (`global uniform bvec3 ...`).

<a id="entry-d3df4faaacfdd5"></a>

### `GLOBAL_VAR_TYPE_BVEC4`

Значение `3` · Перечисление `GlobalShaderParameterType`

Глобальный параметр шейдера 4-мерного логического вектора (`global uniform bvec4 ...`).

<a id="entry-7147c823159a36"></a>

### `GLOBAL_VAR_TYPE_INT`

Значение `4` · Перечисление `GlobalShaderParameterType`

Целочисленный глобальный параметр шейдера (`global uniform int ...`).

<a id="entry-2567b537677db6"></a>

### `GLOBAL_VAR_TYPE_IVEC2`

Значение `5` · Перечисление `GlobalShaderParameterType`

Глобальный параметр шейдера 2-мерного целочисленного вектора (`global uniform ivec2 ...`).

<a id="entry-d2219c32a264e6"></a>

### `GLOBAL_VAR_TYPE_IVEC3`

Значение `6` · Перечисление `GlobalShaderParameterType`

Глобальный параметр шейдера 3-мерного целочисленного вектора (`global uniform ivec3 ...`).

<a id="entry-702b24fdf48dfe"></a>

### `GLOBAL_VAR_TYPE_IVEC4`

Значение `7` · Перечисление `GlobalShaderParameterType`

Глобальный параметр шейдера 4-мерного целочисленного вектора (`global uniform ivec4 ...`).

<a id="entry-07045effb81056"></a>

### `GLOBAL_VAR_TYPE_RECT2I`

Значение `8` · Перечисление `GlobalShaderParameterType`

Глобальный параметр шейдера 2-мерного целого прямоугольника (`global uniform ivec4 ...`). Эквивалентно `GLOBAL_VAR_TYPE_IVEC4` в коде шейдера, но отображается как [Rect2i](type-Rect2i.md) в пользовательском интерфейсе редактора.

<a id="entry-540e585c40715b"></a>

### `GLOBAL_VAR_TYPE_UINT`

Значение `9` · Перечисление `GlobalShaderParameterType`

Беззнаковый целочисленный глобальный параметр шейдера (`global uniform uint ...`).

<a id="entry-c1c6541fa3a0c9"></a>

### `GLOBAL_VAR_TYPE_UVEC2`

Значение `10` · Перечисление `GlobalShaderParameterType`

Глобальный параметр шейдера — двумерный беззнаковый целочисленный вектор (`global uniform uvec2 ...`).

<a id="entry-f2e5108c55bfef"></a>

### `GLOBAL_VAR_TYPE_UVEC3`

Значение `11` · Перечисление `GlobalShaderParameterType`

Глобальный параметр шейдера — 3-мерный беззнаковый целочисленный вектор (`global uniform uvec3 ...`).

<a id="entry-753148a5fe11b3"></a>

### `GLOBAL_VAR_TYPE_UVEC4`

Значение `12` · Перечисление `GlobalShaderParameterType`

Глобальный параметр шейдера — 4-мерный беззнаковый целочисленный вектор (`global uniform uvec4 ...`).

<a id="entry-81eb1a33d9ebea"></a>

### `GLOBAL_VAR_TYPE_FLOAT`

Значение `13` · Перечисление `GlobalShaderParameterType`

Глобальный параметр шейдера с плавающей точкой одинарной точности (`global uniform float ...`).

<a id="entry-9ed6b5a36c9b53"></a>

### `GLOBAL_VAR_TYPE_VEC2`

Значение `14` · Перечисление `GlobalShaderParameterType`

Глобальный параметр шейдера 2-мерного вектора с плавающей точкой (`global uniform vec2 ...`).

<a id="entry-364981dbdc596e"></a>

### `GLOBAL_VAR_TYPE_VEC3`

Значение `15` · Перечисление `GlobalShaderParameterType`

Глобальный параметр шейдера 3-мерного вектора с плавающей точкой (`global uniform vec3 ...`).

<a id="entry-a56a9bd445ff04"></a>

### `GLOBAL_VAR_TYPE_VEC4`

Значение `16` · Перечисление `GlobalShaderParameterType`

Глобальный параметр шейдера 4-мерного вектора с плавающей точкой (`global uniform vec4 ...`).

<a id="entry-950abf07363a8c"></a>

### `GLOBAL_VAR_TYPE_COLOR`

Значение `17` · Перечисление `GlobalShaderParameterType`

Глобальный параметр шейдера Color (`global uniform vec4 ...`). Эквивалентно `GLOBAL_VAR_TYPE_VEC4` в коде шейдера, но отображается как [Color](type-Color.md) в пользовательском интерфейсе редактора.

<a id="entry-35a81847afb11a"></a>

### `GLOBAL_VAR_TYPE_RECT2`

Значение `18` · Перечисление `GlobalShaderParameterType`

Глобальный параметр шейдера 2-мерного прямоугольника с плавающей точкой (`global uniform vec4 ...`). Эквивалентно `GLOBAL_VAR_TYPE_VEC4` в коде шейдера, но отображается как [Rect2](type-Rect2.md) в пользовательском интерфейсе редактора.

<a id="entry-cef034218e13a4"></a>

### `GLOBAL_VAR_TYPE_MAT2`

Значение `19` · Перечисление `GlobalShaderParameterType`

Параметр глобального шейдера матрицы 2×2 (`global uniform mat2 ...`). Отображается как [PackedInt32Array](type-PackedInt32Array.md) в пользовательском интерфейсе редактора.

<a id="entry-88e32653d53c1b"></a>

### `GLOBAL_VAR_TYPE_MAT3`

Значение `20` · Перечисление `GlobalShaderParameterType`

Параметр глобального шейдера матрицы 3×3 (`global uniform mat3 ...`). Выставлен как [Basis](type-Basis.md) в пользовательском интерфейсе редактора.

<a id="entry-9e3f9cbeccae25"></a>

### `GLOBAL_VAR_TYPE_MAT4`

Значение `21` · Перечисление `GlobalShaderParameterType`

Параметр глобального шейдера матрицы 4×4 (`global uniform mat4 ...`). Отображается как [Projection](type-Projection.md) в пользовательском интерфейсе редактора.

<a id="entry-c65b3b6bb2164a"></a>

### `GLOBAL_VAR_TYPE_TRANSFORM_2D`

Значение `22` · Перечисление `GlobalShaderParameterType`

Параметр глобального шейдера 2-мерного преобразования (`global uniform mat2x3 ...`). Отображается как [Transform2D](type-Transform2D.md) в пользовательском интерфейсе редактора.

<a id="entry-402a718036ab8e"></a>

### `GLOBAL_VAR_TYPE_TRANSFORM`

Значение `23` · Перечисление `GlobalShaderParameterType`

Параметр глобального шейдера 3-мерного преобразования (`global uniform mat3x4 ...`). Отображается как [Transform3D](type-Transform3D.md) в пользовательском интерфейсе редактора.

<a id="entry-b3afd456f2c47b"></a>

### `GLOBAL_VAR_TYPE_SAMPLER2D`

Значение `24` · Перечисление `GlobalShaderParameterType`

Параметр глобального шейдера 2D-сэмплера (`global uniform sampler2D ...`). Отображается как [Texture2D](type-Texture2D.md) в пользовательском интерфейсе редактора.

<a id="entry-bc0542403eed15"></a>

### `GLOBAL_VAR_TYPE_SAMPLER2DARRAY`

Значение `25` · Перечисление `GlobalShaderParameterType`

Параметр глобального шейдера 2D-массива сэмплера (`global uniform sampler2DArray ...`). Отображается как [Texture2DArray](type-Texture2DArray.md) в пользовательском интерфейсе редактора.

<a id="entry-2e35d02d26c99d"></a>

### `GLOBAL_VAR_TYPE_SAMPLER3D`

Значение `26` · Перечисление `GlobalShaderParameterType`

Параметр глобального шейдера 3D-сэмплера (`global uniform sampler3D ...`). Отображается как [Texture3D](type-Texture3D.md) в пользовательском интерфейсе редактора.

<a id="entry-52b790b50fd114"></a>

### `GLOBAL_VAR_TYPE_SAMPLERCUBE`

Значение `27` · Перечисление `GlobalShaderParameterType`

Параметр глобального шейдера сэмплера Cubemap (`global uniform samplerCube ...`). Отображается как [Cubemap](type-Cubemap.md) в пользовательском интерфейсе редактора.

<a id="entry-00143232df5b01"></a>

### `GLOBAL_VAR_TYPE_SAMPLEREXT`

Значение `28` · Перечисление `GlobalShaderParameterType`

Глобальный параметр шейдера внешнего сэмплера (`global uniform samplerExternalOES ...`). Отображается как [ExternalTexture](type-ExternalTexture.md) в интерфейсе редактора.

<a id="entry-fdadc05c76d572"></a>

### `GLOBAL_VAR_TYPE_MAX`

Значение `29` · Перечисление `GlobalShaderParameterType`

Представляет размер перечисления `GlobalShaderParameterType`.

<a id="entry-211423797846ee"></a>

### `RENDERING_INFO_TOTAL_OBJECTS_IN_FRAME`

Значение `0` · Перечисление `RenderingInfo`

Количество объектов, визуализированных в текущей 3D-сцене. Это зависит от положения камеры и поворота.

<a id="entry-df041f906db1d1"></a>

### `RENDERING_INFO_TOTAL_PRIMITIVES_IN_FRAME`

Значение `1` · Перечисление `RenderingInfo`

Количество точек, линий или треугольников, визуализированных в текущей 3D-сцене. Это зависит от положения камеры и поворота.

<a id="entry-3ba21e8cbf660d"></a>

### `RENDERING_INFO_TOTAL_DRAW_CALLS_IN_FRAME`

Значение `2` · Перечисление `RenderingInfo`

Количество вызовов отрисовки, выполненных для рендеринга в текущей 3D-сцене. Это зависит от положения камеры и поворота.

<a id="entry-9460e23a8a5951"></a>

### `RENDERING_INFO_TEXTURE_MEM_USED`

Значение `3` · Перечисление `RenderingInfo`

Используемая память текстур (в байтах).

<a id="entry-125bb2f020df91"></a>

### `RENDERING_INFO_BUFFER_MEM_USED`

Значение `4` · Перечисление `RenderingInfo`

Используемая буферная память (в байтах). Сюда входят данные вершин, однородные буферы и множество различных типов буферов, используемых внутри.

<a id="entry-8ffb72335148d9"></a>

### `RENDERING_INFO_VIDEO_MEM_USED`

Значение `5` · Перечисление `RenderingInfo`

Используемая видеопамять (в байтах). При использовании рендереров Forward+ или Mobile это всегда больше суммы `RENDERING_INFO_TEXTURE_MEM_USED` и `RENDERING_INFO_BUFFER_MEM_USED`, поскольку есть разные данные, не учтенные этими двумя метриками. При использовании рендерера Compatibility это равно сумме `RENDERING_INFO_TEXTURE_MEM_USED` и `RENDERING_INFO_BUFFER_MEM_USED`.

<a id="entry-a9116e4fb9ef3c"></a>

### `RENDERING_INFO_PIPELINE_COMPILATIONS_CANVAS`

Значение `6` · Перечисление `RenderingInfo`

Количество компиляций конвейера, которые были запущены рендерером 2D Canvas.

<a id="entry-79f59878b4c74a"></a>

### `RENDERING_INFO_PIPELINE_COMPILATIONS_MESH`

Значение `7` · Перечисление `RenderingInfo`

Количество компиляций конвейера, которые были вызваны загрузкой сеток. Эти компиляции будут отображаться как более длительное время загрузки при первом запуске игры пользователем, и конвейер требуется.

<a id="entry-a1cfa0243dc818"></a>

### `RENDERING_INFO_PIPELINE_COMPILATIONS_SURFACE`

Значение `8` · Перечисление `RenderingInfo`

Количество компиляций конвейера, запущенных при создании кэша поверхности перед рендерингом сцены. Эти компиляции будут проявляться в виде подтормаживаний при загрузке сцены при первом запуске игры пользователем, когда требуется конвейер.

<a id="entry-35e3e1bcbb5fdf"></a>

### `RENDERING_INFO_PIPELINE_COMPILATIONS_DRAW`

Значение `9` · Перечисление `RenderingInfo`

Количество компиляций конвейера, которые были запущены при отрисовке сцены. Эти компиляции будут отображаться как подтормаживания во время игрового процесса, когда пользователь впервые запускает игру и требуется конвейер.

<a id="entry-725912ab7b12c1"></a>

### `RENDERING_INFO_PIPELINE_COMPILATIONS_SPECIALIZATION`

Значение `10` · Перечисление `RenderingInfo`

Количество компиляций конвейера, которые были запущены для оптимизации текущей сцены. Эти компиляции выполняются в фоновом режиме и не должны вызывать никаких задержек.

<a id="entry-92e10f62903a35"></a>

### `PIPELINE_SOURCE_CANVAS`

Значение `0` · Перечисление `PipelineSource`

Конвейерная компиляция, запущенная рендерером 2D-холста.

<a id="entry-9f3d712dbe8be5"></a>

### `PIPELINE_SOURCE_MESH`

Значение `1` · Перечисление `PipelineSource`

Компиляция конвейера, запущенная загрузкой сетки.

<a id="entry-e314085e888da5"></a>

### `PIPELINE_SOURCE_SURFACE`

Значение `2` · Перечисление `PipelineSource`

Конвейерная компиляция, которая была запущена путем создания кэша поверхности перед рендерингом сцены.

<a id="entry-d3bc3595e73098"></a>

### `PIPELINE_SOURCE_DRAW`

Значение `3` · Перечисление `PipelineSource`

Компиляция конвейера, запущенная во время отрисовки сцены.

<a id="entry-5fd926a0068832"></a>

### `PIPELINE_SOURCE_SPECIALIZATION`

Значение `4` · Перечисление `PipelineSource`

Конвейерная компиляция, запущенная для оптимизации текущей сцены.

<a id="entry-3cdac6e7979d87"></a>

### `PIPELINE_SOURCE_MAX`

Значение `5` · Перечисление `PipelineSource`

Представляет размер перечисления `PipelineSource`.

<a id="entry-8b625864f190bf"></a>

### `SPLASH_STRETCH_MODE_DISABLED`

Значение `0` · Перечисление `SplashStretchMode`

Растяжение не применяется.

<a id="entry-eba532e369cb19"></a>

### `SPLASH_STRETCH_MODE_KEEP`

Значение `1` · Перечисление `SplashStretchMode`

Растягивает изображение на весь экран, сохраняя при этом соотношение сторон.

<a id="entry-8d306ff94d9924"></a>

### `SPLASH_STRETCH_MODE_KEEP_WIDTH`

Значение `2` · Перечисление `SplashStretchMode`

Растягивает высоту изображения в соответствии с шириной экрана.

<a id="entry-22c288ed9a48e0"></a>

### `SPLASH_STRETCH_MODE_KEEP_HEIGHT`

Значение `3` · Перечисление `SplashStretchMode`

Растягивает ширину изображения в соответствии с высотой экрана.

<a id="entry-debac8a9337398"></a>

### `SPLASH_STRETCH_MODE_COVER`

Значение `4` · Перечисление `SplashStretchMode`

Растягивает изображение, чтобы оно покрывало весь экран, сохраняя при этом соотношение сторон.

<a id="entry-bf6c7dc0e6189e"></a>

### `SPLASH_STRETCH_MODE_IGNORE`

Значение `5` · Перечисление `SplashStretchMode`

Растягивает изображение на весь экран, но не сохраняет соотношение сторон.

<a id="entry-c9515f0dd8e29c"></a>

### `FEATURE_SHADERS`

Значение `0` · Перечисление `Features`

**deprecated** Эта константа не использовалась с версии Godot 3.0.

<a id="entry-59eb96f76bde54"></a>

### `FEATURE_MULTITHREADED`

Значение `1` · Перечисление `Features`

**deprecated** Эта константа не использовалась с версии Godot 3.0.

## Дополнительные методы в дампе Windows

<a id="entry-974aba9c4bb9d2"></a>

### `is_render_loop_enabled() → bool`

[rendering_server.cpp, строка 3631](../source/servers/eb18ab7e893397.html#f62)

Возвращает значение свойства `render_loop_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f191576952a088"></a>

### `set_render_loop_enabled(enabled: bool) → void`

[rendering_server.cpp, строка 3635](../source/servers/eb18ab7e893397.html#f63)

Записывает значение свойства `render_loop_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [servers/rendering/rendering_server.compat.inc](../source/servers/10fcef8ca414c2.html)
- [servers/rendering/rendering_server.cpp](../source/servers/eb18ab7e893397.html)
- [servers/rendering/rendering_server.h](../source/servers/5b5e1b99ae7556.html)
