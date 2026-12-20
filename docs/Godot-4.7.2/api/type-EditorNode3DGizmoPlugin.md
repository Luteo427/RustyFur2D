# EditorNode3DGizmoPlugin

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorNode3DGizmoPlugin.xml)

Класс, используемый редактором для определения типов гизмо Node3D.

[EditorNode3DGizmoPlugin](type-EditorNode3DGizmoPlugin.md) позволяет вам определить новый тип Gizmo. Есть два основных способа сделать это: расширение [EditorNode3DGizmoPlugin](type-EditorNode3DGizmoPlugin.md) для более простых gizmo или создание нового типа [EditorNode3DGizmo](type-EditorNode3DGizmo.md). Для получения дополнительной информации см. руководство в документации.
Чтобы использовать [EditorNode3DGizmoPlugin](type-EditorNode3DGizmoPlugin.md), сначала зарегистрируйте его с помощью метода `EditorPlugin.add_node_3d_gizmo_plugin`.

editor · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Node3D gizmo plugins](../manual/tutorials/plugins/editor/3d_gizmos.html)

## Методы

<a id="entry-d3fdc922ba85b0"></a>

### `_begin_handle_action(gizmo: EditorNode3DGizmo, handle_id: int, secondary: bool) → void`

Модификаторы `virtual`

Вызывается в начале редактирования манипулятора 3D-гизмо. Реализация может сохранить исходное состояние перед изменением и последующим подтверждением или отменой.

<a id="entry-ff9c1bd607632c"></a>

### `_can_be_hidden() → bool`

Модификаторы `virtual const`

Переопределите этот метод, чтобы определить, могут ли быть скрыты обрабатываемые этим плагином гизмо. Возвращает `true`, если не переопределено.

<a id="entry-b77303d05014e6"></a>

### `_can_commit_handle_on_click() → bool`

Модификаторы `virtual const`

Переопределите этот метод, чтобы указать, следует ли гизмо-элементам фиксировать изменения, если конечное положение манипулятора совпадает с начальным. Возвращает `false`, если метод не переопределён.

<a id="entry-db0b9617aeb2d3"></a>

### `_commit_handle(gizmo: EditorNode3DGizmo, handle_id: int, secondary: bool, restore: Variant, cancel: bool) → void`

Модификаторы `virtual`

Переопределите этот метод для фиксации редактируемого дескриптора (дескрипторы должны быть ранее добавлены `EditorNode3DGizmo.add_handles` во время `_redraw`). Обычно это означает создание действия [UndoRedo](type-UndoRedo.md) для изменения, используя текущее значение дескриптора как «do» и аргумент `restore` как «undo».
Если аргумент `cancel` равен `true`, значение `restore` должно быть установлено напрямую, без какого-либо действия [UndoRedo](type-UndoRedo.md).
Аргумент `secondary` равен `true`, когда зафиксированный дескриптор является вторичным (см. `EditorNode3DGizmo.add_handles` для получения дополнительной информации).
Вызывается для активных гизмо этого плагина.

<a id="entry-d50f1f3fbbec80"></a>

### `_commit_subgizmos(gizmo: EditorNode3DGizmo, ids: PackedInt32Array, restores: Transform3D[], cancel: bool) → void`

Модификаторы `virtual`

Переопределите этот метод, чтобы зафиксировать группу редактируемых subgizmos (см. `_subgizmos_intersect_ray` и `_subgizmos_intersect_frustum`). Обычно это означает создание действия [UndoRedo](type-UndoRedo.md) для изменения, используя текущие преобразования как «do» и преобразования `restores` как «undo».
Если аргумент `cancel` равен `true`, преобразования `restores` должны быть установлены напрямую, без какого-либо действия [UndoRedo](type-UndoRedo.md). Как и во всех методах subgizmo, преобразования задаются в локальном пространстве относительно Node3D gizmo. Вызывается для активных gizmos этого плагина.

<a id="entry-3011f9d2ea4785"></a>

### `_create_gizmo(for_node_3d: Node3D) → EditorNode3DGizmo`

Модификаторы `virtual const`

Переопределите этот метод, чтобы вернуть пользовательский [EditorNode3DGizmo](type-EditorNode3DGizmo.md) для 3D-узлов по вашему выбору, верните `null` для остальных узлов. См. также `_has_gizmo`.

<a id="entry-724eb079e11411"></a>

### `_get_gizmo_name() → String`

Модификаторы `virtual const`

Переопределите этот метод, чтобы указать имя, которое будет отображаться в меню видимости гизмо.

<a id="entry-66f114ffb1ff24"></a>

### `_get_handle_name(gizmo: EditorNode3DGizmo, handle_id: int, secondary: bool) → String`

Модификаторы `virtual const`

Переопределите этот метод, чтобы предоставить имена дескрипторов gizmo. Аргумент `secondary` равен `true`, когда запрошенный дескриптор является вторичным (см. `EditorNode3DGizmo.add_handles` для получения дополнительной информации). Вызывается для активных gizmo этого плагина.

<a id="entry-aa8ab3ca0efc0e"></a>

### `_get_handle_value(gizmo: EditorNode3DGizmo, handle_id: int, secondary: bool) → Variant`

Модификаторы `virtual const`

Переопределите этот метод, чтобы вернуть текущее значение дескриптора. Это значение будет запрошено в начале редактирования и использовано как аргумент `restore` в `_commit_handle`.
Аргумент `secondary` равен `true`, когда запрошенный дескриптор является вторичным (см. `EditorNode3DGizmo.add_handles` для получения дополнительной информации).
Вызывается для активных гизмо этого плагина.

<a id="entry-fbff93f8ff4bb7"></a>

### `_get_priority() → int`

Модификаторы `virtual const`

Переопределите этот метод, чтобы задать приоритет гизмо. Гизмо с более высоким приоритетом будут иметь приоритет при обработке входных данных, таких как маркеры или выбор подгизмо.
Все встроенные гизмо редактора возвращают приоритет `-1`. Если не переопределено, этот метод вернет `0`, что означает, что пользовательские гизмо автоматически получат более высокий приоритет, чем встроенные гизмо.

<a id="entry-a48cc3d7e2e935"></a>

### `_get_subgizmo_transform(gizmo: EditorNode3DGizmo, subgizmo_id: int) → Transform3D`

Модификаторы `virtual const`

Переопределите этот метод, чтобы вернуть текущее преобразование subgizmo. Как и все методы subgizmo, преобразование должно быть в локальном пространстве относительно Node3D gizmo. Это преобразование будет запрошено в начале редактирования и использовано в аргументе `restore` в `_commit_subgizmos`. Вызывается для активных gizmos этого плагина.

<a id="entry-00746fdb68182c"></a>

### `_has_gizmo(for_node_3d: Node3D) → bool`

Модификаторы `virtual const`

Переопределите этот метод, чтобы определить, какие узлы Node3D имеют гизмо из этого плагина. Этот метод вызывается всякий раз, когда узел [Node3D](type-Node3D.md) добавляется к сцене, если он возвращает `true`, узлу назначается общий [EditorNode3DGizmo](type-EditorNode3DGizmo.md) и он добавляется в список активных гизмо этого плагина.

<a id="entry-872350d891989f"></a>

### `_is_handle_highlighted(gizmo: EditorNode3DGizmo, handle_id: int, secondary: bool) → bool`

Модификаторы `virtual const`

Переопределите этот метод, чтобы он возвращал `true` всякий раз, когда указанный дескриптор должен быть выделен в редакторе. Аргумент `secondary` равен `true`, когда запрошенный дескриптор является вторичным (см. `EditorNode3DGizmo.add_handles` для получения дополнительной информации). Вызывается для активных гизмо этого плагина.

<a id="entry-6a2f5605abfb79"></a>

### `_is_selectable_when_hidden() → bool`

Модификаторы `virtual const`

Переопределите этот метод, чтобы определить, должен ли Node3D с этим гизмо быть доступным для выбора, даже если гизмо скрыто.

<a id="entry-f97a6a9337c7da"></a>

### `_redraw(gizmo: EditorNode3DGizmo) → void`

Модификаторы `virtual`

Переопределите этот метод, чтобы добавлять все элементы гизмо всякий раз, когда запрашивается обновление гизмо. Обычно вызывают `EditorNode3DGizmo.clear` в начале этого метода, а затем добавляют визуальные элементы в зависимости от свойств узла.

<a id="entry-275a03fead7db6"></a>

### `_set_handle(gizmo: EditorNode3DGizmo, handle_id: int, secondary: bool, camera: Camera3D, screen_pos: Vector2) → void`

Модификаторы `virtual`

Переопределите этот метод, чтобы обновить свойства узла, когда пользователь перетаскивает ручку гизмо (ранее добавленную с помощью `EditorNode3DGizmo.add_handles`). Предоставленный `screen_pos` — это положение мыши в экранных координатах, а `camera` можно использовать для преобразования его в лучевые потоки.
Аргумент `secondary` равен `true`, когда редактируемый дескриптор является вторичным (см. `EditorNode3DGizmo.add_handles` для получения дополнительной информации).
Вызывается для активных гизмо этого плагина.

<a id="entry-58a3ba00e7f1da"></a>

### `_set_subgizmo_transform(gizmo: EditorNode3DGizmo, subgizmo_id: int, transform: Transform3D) → void`

Модификаторы `virtual`

Переопределите этот метод для обновления свойств узла во время редактирования subgizmo (см. `_subgizmos_intersect_ray` и `_subgizmos_intersect_frustum`). `transform` задается в локальной системе координат Node3D. Вызывается для активных gizmos этого плагина.

<a id="entry-36135206d007fa"></a>

### `_subgizmos_intersect_frustum(gizmo: EditorNode3DGizmo, camera: Camera3D, frustum_planes: Plane[]) → PackedInt32Array`

Модификаторы `virtual const`

Переопределите этот метод, чтобы разрешить выбор подобъектов с помощью выделения области перетаскивания мыши. При наличии `camera` и `frustum_planes` этот метод должен возвращать, какие подобъекты содержатся в усеченных пирамидах. Аргумент `frustum_planes` состоит из массива со всеми [Plane](type-Plane.md), которые составляют усеченную пирамиду выбора. Возвращаемое значение должно содержать список уникальных идентификаторов подобъектов, эти идентификаторы могут иметь любое неотрицательное значение и будут использоваться в других виртуальных методах, таких как `_get_subgizmo_transform` или `_commit_subgizmos`. Вызывается для активных гизмо этого плагина.

<a id="entry-e299f6b8cc6e84"></a>

### `_subgizmos_intersect_ray(gizmo: EditorNode3DGizmo, camera: Camera3D, screen_pos: Vector2) → int`

Модификаторы `virtual const`

Переопределите этот метод, чтобы разрешить выбор подгимов с помощью щелчков мыши. При наличии `camera` и `screen_pos` в экранных координатах этот метод должен возвращать, какой подгимов следует выбрать. Возвращаемое значение должно быть уникальным идентификатором подгимов, который может иметь любое неотрицательное значение и будет использоваться в других виртуальных методах, таких как `_get_subgizmo_transform` или `_commit_subgizmos`. Вызывается для активных подгимов этого плагина.

<a id="entry-bca55c538a882a"></a>

### `add_material(name: String, material: StandardMaterial3D) → void`

[node_3d_editor_gizmos.cpp, строка 1010](../source/editor/9ec7e086241236.html#f41)

Добавляет новый материал во внутренний список материалов для плагина. Затем к нему можно получить доступ с помощью `get_material`. Не следует переопределять.

<a id="entry-918008dbcd9256"></a>

### `create_handle_material(name: String, billboard: bool = false, texture: Texture2D = null) → void`

[node_3d_editor_gizmos.cpp, строка 987](../source/editor/9ec7e086241236.html#f40)

Создает материал ручки с его вариантами (выбранными и/или редактируемыми) и добавляет их во внутренний список материалов. Затем к ним можно получить доступ с помощью `get_material` и использовать в `EditorNode3DGizmo.add_handles`. Не следует переопределять.
При желании можно указать текстуру для использования вместо значка по умолчанию.

<a id="entry-8da978bdeb0478"></a>

### `create_icon_material(name: String, texture: Texture2D, on_top: bool = false, color: Color = Color(1, 1, 1, 1)) → void`

[node_3d_editor_gizmos.cpp, строка 945](../source/editor/9ec7e086241236.html#f39)

Создает материал значка с его вариантами (выбранными и/или редактируемыми) и добавляет их во внутренний список материалов. Затем к ним можно получить доступ с помощью `get_material` и использовать в `EditorNode3DGizmo.add_unscaled_billboard`. Не следует переопределять.

<a id="entry-4038512eed640a"></a>

### `create_material(name: String, color: Color, billboard: bool = false, on_top: bool = false, use_vertex_color: bool = false) → void`

[node_3d_editor_gizmos.cpp, строка 902](../source/editor/9ec7e086241236.html#f38)

Создает незатененный материал с его вариантами (выбранными и/или редактируемыми) и добавляет их во внутренний список материалов. Затем к ним можно получить доступ с помощью `get_material` и использовать в `EditorNode3DGizmo.add_mesh` и `EditorNode3DGizmo.add_lines`. Не следует переопределять.

<a id="entry-936de4683f9db0"></a>

### `get_material(name: String, gizmo: EditorNode3DGizmo = null) → StandardMaterial3D`

[node_3d_editor_gizmos.cpp, строка 1015](../source/editor/9ec7e086241236.html#f42)

Получает материал из внутреннего списка материалов. Если предоставлен [EditorNode3DGizmo](type-EditorNode3DGizmo.md), он попытается получить соответствующий вариант (выбранный и/или редактируемый).

## Реализация в исходниках

- [editor/scene/3d/node_3d_editor_gizmos.cpp](../source/editor/9ec7e086241236.html)
