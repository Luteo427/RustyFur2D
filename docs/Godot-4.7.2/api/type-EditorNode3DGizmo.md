# EditorNode3DGizmo

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node3DGizmo](type-Node3DGizmo.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorNode3DGizmo.xml)

Gizmo для редактирования объектов [Node3D](type-Node3D.md).

Гизмо, используемое для предоставления пользовательских возможностей визуализации и редактирования (ручек и подгизмо) для объектов [Node3D](type-Node3D.md). Его можно переопределить для создания пользовательских гизмо, но для простых гизмо обычно рекомендуется создать [EditorNode3DGizmoPlugin](type-EditorNode3DGizmoPlugin.md).

editor · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-6470a10a6f2583"></a>

### `_begin_handle_action(id: int, secondary: bool) → void`

Модификаторы `virtual`

Вызывается в начале редактирования манипулятора 3D-гизмо. Реализация может сохранить исходное состояние перед изменением и последующим подтверждением или отменой.

<a id="entry-9addb06554bebe"></a>

### `_commit_handle(id: int, secondary: bool, restore: Variant, cancel: bool) → void`

Модификаторы `virtual`

Переопределите этот метод, чтобы зафиксировать редактируемый дескриптор (дескрипторы должны быть ранее добавлены `add_handles`). Обычно это означает создание действия [UndoRedo](type-UndoRedo.md) для изменения, используя текущее значение дескриптора как «do» и аргумент `restore` как «undo».
Если аргумент `cancel` равен `true`, значение `restore` должно быть установлено напрямую, без какого-либо действия [UndoRedo](type-UndoRedo.md).
Аргумент `secondary` равен `true`, когда зафиксированный дескриптор является вторичным (см. `add_handles` для получения дополнительной информации).

<a id="entry-47f9e36f46d9b8"></a>

### `_commit_subgizmos(ids: PackedInt32Array, restores: Transform3D[], cancel: bool) → void`

Модификаторы `virtual`

Переопределите этот метод, чтобы зафиксировать группу редактируемых подобъектов (см. `_subgizmos_intersect_ray` и `_subgizmos_intersect_frustum`). Обычно это означает создание действия [UndoRedo](type-UndoRedo.md) для изменения, используя текущие преобразования как «do» и преобразования `restores` как «undo». 
Если аргумент `cancel` равен `true`, преобразования `restores` должны быть установлены напрямую, без какого-либо действия [UndoRedo](type-UndoRedo.md).

<a id="entry-381dda5a536b8c"></a>

### `_get_handle_name(id: int, secondary: bool) → String`

Модификаторы `virtual const`

Переопределите этот метод, чтобы вернуть имя отредактированного дескриптора (дескрипторы должны быть предварительно добавлены `add_handles`). Дескрипторы могут быть названы для ссылки на пользователя при редактировании. 
Аргумент `secondary` равен `true`, когда запрошенный дескриптор является вторичным (см. `add_handles` для получения дополнительной информации).

<a id="entry-d21eb4133f5bd8"></a>

### `_get_handle_value(id: int, secondary: bool) → Variant`

Модификаторы `virtual const`

Переопределите этот метод, чтобы вернуть текущее значение дескриптора. Это значение будет запрошено в начале редактирования и использовано как аргумент `restore` в `_commit_handle`. 
Аргумент `secondary` равен `true`, когда запрошенный дескриптор является вторичным (см. `add_handles` для получения дополнительной информации).

<a id="entry-5bdf857b55cd8d"></a>

### `_get_subgizmo_transform(id: int) → Transform3D`

Модификаторы `virtual const`

Переопределите этот метод, чтобы вернуть текущую трансформацию subgizmo. Эта трансформация будет запрошена в начале редактирования и использована как аргумент `restore` в `_commit_subgizmos`.

<a id="entry-e0ccadd01a5cf9"></a>

### `_is_handle_highlighted(id: int, secondary: bool) → bool`

Модификаторы `virtual const`

Переопределите этот метод, чтобы он возвращал `true` всякий раз, когда указанный дескриптор должен быть выделен в редакторе. 
Аргумент `secondary` равен `true`, когда запрошенный дескриптор является вторичным (см. `add_handles` для получения дополнительной информации).

<a id="entry-4ba8ba845a4ede"></a>

### `_redraw() → void`

Модификаторы `virtual`

Переопределите этот метод, чтобы добавлять все элементы гизмо всякий раз, когда запрашивается обновление гизмо. Обычно в начале этого метода вызывают `clear`, а затем добавляют визуальные элементы в зависимости от свойств узла.

<a id="entry-ca4b7b8db832d9"></a>

### `_set_handle(id: int, secondary: bool, camera: Camera3D, point: Vector2) → void`

Модификаторы `virtual`

Переопределите этот метод, чтобы обновить свойства узла, когда пользователь перетаскивает ручку гизмо (ранее добавленную с помощью `add_handles`). Предоставленный `point` — это положение мыши в экранных координатах, а `camera` можно использовать для преобразования его в лучевые потоки.
Аргумент `secondary` равен `true`, когда отредактированная ручка является вторичной (см. `add_handles` для получения дополнительной информации).

<a id="entry-ac75e331b73f65"></a>

### `_set_subgizmo_transform(id: int, transform: Transform3D) → void`

Модификаторы `virtual`

Переопределите этот метод для обновления свойств узла во время редактирования subgizmo (см. `_subgizmos_intersect_ray` и `_subgizmos_intersect_frustum`). [Param transform] задается в локальной системе координат [Node3D](type-Node3D.md).

<a id="entry-84cef0afdc355d"></a>

### `_subgizmos_intersect_frustum(camera: Camera3D, frustum: Plane[]) → PackedInt32Array`

Модификаторы `virtual const`

Переопределите этот метод, чтобы разрешить выбор подобъектов с помощью выделения области перетаскивания мыши. При наличии `camera` и `frustum` этот метод должен возвращать, какие подобъекты содержатся в усеченной пирамиде. Аргумент `frustum` состоит из массива со всеми [Plane](type-Plane.md), которые составляют усеченную пирамиду выбора. Возвращаемое значение должно содержать список уникальных идентификаторов подобъектов, которые могут иметь любое неотрицательное значение и будут использоваться в других виртуальных методах, таких как `_get_subgizmo_transform` или `_commit_subgizmos`.

<a id="entry-aa2ba86dce6e46"></a>

### `_subgizmos_intersect_ray(camera: Camera3D, point: Vector2) → int`

Модификаторы `virtual const`

Переопределите этот метод, чтобы разрешить выбор подгизмо с помощью щелчков мыши. При наличии `camera` и `point` в экранных координатах этот метод должен возвращать, какой подгизмо следует выбрать. Возвращаемое значение должно быть уникальным идентификатором подгизмо, который может иметь любое неотрицательное значение и будет использоваться в других виртуальных методах, таких как `_get_subgizmo_transform` или `_commit_subgizmos`.

<a id="entry-c756a1afe2c6d7"></a>

### `add_collision_segments(segments: PackedVector3Array) → void`

[node_3d_editor_gizmos.cpp, строка 390](../source/editor/9ec7e086241236.html#f22)

Добавляет указанные `segments` к форме столкновения гизмо для выбора. Вызвать этот метод во время `_redraw`.

<a id="entry-3ab145cc6c25fa"></a>

### `add_collision_triangles(triangles: TriangleMesh) → void`

[node_3d_editor_gizmos.cpp, строка 386](../source/editor/9ec7e086241236.html#f21)

Добавляет треугольники столкновения в гизмо для выбора. [TriangleMesh](type-TriangleMesh.md) также может быть сгенерирован из обычного [Mesh](type-Mesh.md). Вызывайте этот метод во время `_redraw`.

<a id="entry-ef3e1ba20f3f7e"></a>

### `add_handles(handles: PackedVector3Array, material: Material, ids: PackedInt32Array, billboard: bool = false, secondary: bool = false) → void`

[node_3d_editor_gizmos.cpp, строка 398](../source/editor/9ec7e086241236.html#f23)

Добавляет список дескрипторов (точек), которые можно использовать для редактирования свойств [Node3D](type-Node3D.md) гизмо. Аргумент `ids` можно использовать для указания пользовательского идентификатора для каждого дескриптора, если передан пустой массив, идентификаторы будут назначены автоматически из порядка аргументов `handles`. 
Аргумент `secondary` помечает добавленные дескрипторы как вторичные, то есть они обычно будут иметь более низкий приоритет выбора, чем обычные дескрипторы. Когда пользователь удерживает клавишу Shift, вторичные дескрипторы переключаются на более высокий приоритет, чем обычные дескрипторы. Это изменение приоритета можно использовать для размещения нескольких дескрипторов в одной точке, при этом пользователь все еще может контролировать их выбор.
Существуют виртуальные методы, которые будут вызываться при редактировании этих дескрипторов. Вызовите этот метод во время `_redraw`.

<a id="entry-ad67c73de2f508"></a>

### `add_lines(lines: PackedVector3Array, material: Material, billboard: bool = false, modulate: Color = Color(1, 1, 1, 1)) → void`

[node_3d_editor_gizmos.cpp, строка 283](../source/editor/9ec7e086241236.html#f18)

Добавляет линии в гизмо (как наборы из 2 точек) с заданным материалом. Линии используются для визуализации гизмо. Вызвать этот метод во время `_redraw`.

<a id="entry-e4118df0b2eb2f"></a>

### `add_mesh(mesh: Mesh, material: Material = null, transform: Transform3D = Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0), skeleton: SkinReference = null) → void`

[node_3d_editor_gizmos.cpp, строка 232](../source/editor/9ec7e086241236.html#f16)

Добавляет сетку к гизмо с указанным `material`, локальным `transform` и `skeleton`. Вызывайте этот метод во время `_redraw`.

<a id="entry-77ea8c234cf917"></a>

### `add_unscaled_billboard(material: Material, default_scale: float = 1, modulate: Color = Color(1, 1, 1, 1)) → void`

[node_3d_editor_gizmos.cpp, строка 335](../source/editor/9ec7e086241236.html#f20)

Добавляет немасштабированный билборд для визуализации и выбора. Вызвать этот метод во время `_redraw`.

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

[node_3d_editor_gizmos.cpp, строка 63](../source/editor/9ec7e086241236.html#f1)

Удаляет все в гизмо, включая сетки, столкновения и ручки.

<a id="entry-4dd8e9aa103dd3"></a>

### `get_node_3d() → Node3D`

[node_3d_editor_gizmos.h, строка 131](../source/editor/cf9d5b65879c29.html#f7)

Модификаторы `const`

Возвращает узел [Node3D](type-Node3D.md), связанный с этим гизмо.

<a id="entry-be8dc507d93d29"></a>

### `get_plugin() → EditorNode3DGizmoPlugin`

[node_3d_editor_gizmos.h, строка 132](../source/editor/cf9d5b65879c29.html#f8)

Модификаторы `const`

Возвращает [EditorNode3DGizmoPlugin](type-EditorNode3DGizmoPlugin.md), которому принадлежит этот gizmo. Полезно извлекать материалы с помощью `EditorNode3DGizmoPlugin.get_material`.

<a id="entry-c742022cf74665"></a>

### `get_subgizmo_selection() → PackedInt32Array`

[node_3d_editor_gizmos.cpp, строка 781](../source/editor/9ec7e086241236.html#f29)

Модификаторы `const`

Возвращает список выбранных в данный момент подэлементов. Может использоваться для выделения выбранных элементов во время `_redraw`.

<a id="entry-3a588edc0454ca"></a>

### `is_subgizmo_selected(id: int) → bool`

[node_3d_editor_gizmos.cpp, строка 775](../source/editor/9ec7e086241236.html#f28)

Модификаторы `const`

Возвращает `true`, если указанный subgizmo в данный момент выбран. Может использоваться для подсветки выбранных элементов во время `_redraw`.

<a id="entry-be15a9d9a218c2"></a>

### `set_hidden(hidden: bool) → void`

[node_3d_editor_gizmos.cpp, строка 840](../source/editor/9ec7e086241236.html#f33)

Устанавливает скрытое состояние гизмо. Если `true`, гизмо будет скрыто. Если `false`, оно будет показано.

<a id="entry-4c7f770b107533"></a>

### `set_node_3d(node: Node) → void`

[node_3d_editor_gizmos.cpp, строка 211](../source/editor/9ec7e086241236.html#f14)

Устанавливает опорный узел [Node3D](type-Node3D.md) для гизмо. `node` должен наследовать от [Node3D](type-Node3D.md).

## Реализация в исходниках

- [editor/scene/3d/node_3d_editor_gizmos.cpp](../source/editor/9ec7e086241236.html)
- [editor/scene/3d/node_3d_editor_gizmos.h](../source/editor/cf9d5b65879c29.html)
