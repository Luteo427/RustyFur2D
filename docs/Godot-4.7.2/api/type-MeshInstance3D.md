# MeshInstance3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [GeometryInstance3D](type-GeometryInstance3D.md) → [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/MeshInstance3D.xml)

Узел, экземпляры которого встраиваются в сценарий.

MeshInstance3D — это узел, который берет ресурс [Mesh](type-Mesh.md) и добавляет его в текущий сценарий, создавая его экземпляр. Это класс, который чаще всего используется для рендеринга 3D-геометрии и может использоваться для создания экземпляра одной [Mesh](type-Mesh.md) во многих местах. Это позволяет повторно использовать геометрию, что может сэкономить ресурсы. Когда необходимо создать экземпляр [Mesh](type-Mesh.md) более тысячи раз в непосредственной близости, рассмотрите возможность использования [MultiMesh](type-MultiMesh.md) в [MultiMeshInstance3D](type-MultiMeshInstance3D.md).

core · Создание экземпляра через ClassDB доступно

## Руководства

- [3D Material Testers Demo](https://godotengine.org/asset-library/asset/2742)
- [3D Kinematic Character Demo](https://godotengine.org/asset-library/asset/2739)
- [3D Platformer Demo](https://godotengine.org/asset-library/asset/2748)
- [Third Person Shooter (TPS) Demo](https://godotengine.org/asset-library/asset/2710)

## Методы

<a id="entry-df91d9d6f3c90b"></a>

### `bake_mesh_from_current_blend_shape_mix(existing: ArrayMesh = null) → ArrayMesh`

[mesh_instance_3d.cpp, строка 546](../source/scene/f5338033ec4036.html#f32)

Делает снимок текущего [ArrayMesh](type-ArrayMesh.md) со всеми примененными формами смешивания в соответствии с их текущими весами и запекает его в предоставленной `existing` сетке. Если `existing` сетка не указана, создается, запекается и возвращается новая [ArrayMesh](type-ArrayMesh.md). Материалы поверхности сетки не копируются.
**Производительность:** Данные [Mesh](type-Mesh.md) необходимо получать от GPU, что останавливает [RenderingServer](type-RenderingServer.md) в процессе.

<a id="entry-6be3e395a47af3"></a>

### `bake_mesh_from_current_skeleton_pose(existing: ArrayMesh = null) → ArrayMesh`

[mesh_instance_3d.cpp, строка 702](../source/scene/f5338033ec4036.html#f33)

Делает снимок текущей анимированной позы скелета скинированной сетки и запекает ее в предоставленной `existing` сетке. Если `existing` сетка не предоставлена, создается, запекается и возвращается новая [ArrayMesh](type-ArrayMesh.md). Для работы требуется скелет с зарегистрированным скином. Blendshapes игнорируются. Материалы поверхности сетки не копируются.
**Производительность:** Данные [Mesh](type-Mesh.md) необходимо извлекать из графического процессора, что останавливает [RenderingServer](type-RenderingServer.md) в процессе.

<a id="entry-4a21a21c6d772f"></a>

### `create_convex_collision(clean: bool = true, simplify: bool = false) → void`

[mesh_instance_3d.cpp, строка 295](../source/scene/f5338033ec4036.html#f19)

Этот помощник создает дочерний узел [StaticBody3D](type-StaticBody3D.md) с формой столкновения [ConvexPolygonShape3D](type-ConvexPolygonShape3D.md), рассчитанной из геометрии сетки. В основном он используется для тестирования.
Если `clean` равен `true` (по умолчанию), дублирующиеся и внутренние вершины удаляются автоматически. Вы можете установить его на `false`, чтобы ускорить процесс, если он не нужен.
Если `simplify` равен `true`, геометрию можно дополнительно упростить, чтобы уменьшить количество вершин. По умолчанию отключено.

<a id="entry-b75992ec792126"></a>

### `create_debug_tangents() → void`

[mesh_instance_3d.cpp, строка 515](../source/scene/f5338033ec4036.html#f29)

Этот помощник создает дочерний узел [MeshInstance3D](type-MeshInstance3D.md) с гизмо в каждой вершине, рассчитанной из геометрии сетки. Он в основном используется для тестирования.

<a id="entry-5a153624f61c22"></a>

### `create_multiple_convex_collisions(settings: MeshConvexDecompositionSettings = null) → void`

[mesh_instance_3d.cpp, строка 334](../source/scene/f5338033ec4036.html#f21)

Этот помощник создает дочерний узел [StaticBody3D](type-StaticBody3D.md) с несколькими формами столкновений [ConvexPolygonShape3D](type-ConvexPolygonShape3D.md), рассчитанными из геометрии сетки с помощью выпуклой декомпозиции. Операция выпуклой декомпозиции может управляться параметрами из дополнительных `settings`.

<a id="entry-6a714e915abd43"></a>

### `create_trimesh_collision() → void`

[mesh_instance_3d.cpp, строка 265](../source/scene/f5338033ec4036.html#f17)

Этот помощник создает дочерний узел [StaticBody3D](type-StaticBody3D.md) с формой столкновения [ConcavePolygonShape3D](type-ConcavePolygonShape3D.md), рассчитанной из геометрии сетки. В основном он используется для тестирования.

<a id="entry-546b1057eaae9b"></a>

### `find_blend_shape_by_name(name: StringName) → int`

[mesh_instance_3d.cpp, строка 159](../source/scene/f5338033ec4036.html#f6)

Возвращает индекс формы смешивания с заданным `name`. Возвращает `-1`, если формы смешивания с таким именем не существует, включая случай, когда `mesh` равен `null`.

<a id="entry-9c91e613b5882f"></a>

### `get_active_material(surface: int) → Material`

[mesh_instance_3d.cpp, строка 393](../source/scene/f5338033ec4036.html#f26)

Модификаторы `const`

Возвращает [Material](type-Material.md), который будет использоваться [Mesh](type-Mesh.md) при рисовании. Это может вернуть `GeometryInstance3D.material_override`, переопределение поверхности [Material](type-Material.md), определенное в этом [MeshInstance3D](type-MeshInstance3D.md), или поверхность [Material](type-Material.md), определенное в `mesh`. Например, если используется `GeometryInstance3D.material_override`, все поверхности вернут переопределенный материал.
Возвращает `null`, если ни один материал не активен, включая случай, когда `mesh` равен `null`.

<a id="entry-13ede6acbf93f8"></a>

### `get_blend_shape_count() → int`

[mesh_instance_3d.cpp, строка 152](../source/scene/f5338033ec4036.html#f5)

Модификаторы `const`

Возвращает количество доступных форм смешивания. Выдает ошибку, если `mesh` равен `null`.

<a id="entry-f48d94c481e605"></a>

### `get_blend_shape_value(blend_shape_idx: int) → float`

[mesh_instance_3d.cpp, строка 171](../source/scene/f5338033ec4036.html#f7)

Модификаторы `const`

Возвращает значение формы смешивания по указанному `blend_shape_idx`. Возвращает `0.0` и выдает ошибку, если `mesh` равен `null` или не имеет формы смешивания по этому индексу.

<a id="entry-c23a28f6f672a4"></a>

### `get_skin_reference() → SkinReference`

[mesh_instance_3d.cpp, строка 223](../source/scene/f5338033ec4036.html#f12)

Модификаторы `const`

Возвращает внутренний [SkinReference](type-SkinReference.md), содержащий [RID](type-RID.md) скелета, прикрепленный к этому RID. См. также `Resource.get_rid`, `SkinReference.get_skeleton` и `RenderingServer.instance_attach_skeleton`.

<a id="entry-debd8399b8d4ad"></a>

### `get_surface_override_material(surface: int) → Material`

[mesh_instance_3d.cpp, строка 387](../source/scene/f5338033ec4036.html#f25)

Модификаторы `const`

Возвращает переопределение [Material](type-Material.md) для указанного `surface` ресурса [Mesh](type-Mesh.md). См. также `get_surface_override_material_count`.
**Примечание:** Это возвращает [Material](type-Material.md), связанный со свойствами переопределения материала поверхности [MeshInstance3D](type-MeshInstance3D.md), а не материал внутри ресурса [Mesh](type-Mesh.md). Чтобы получить материал внутри ресурса [Mesh](type-Mesh.md), используйте вместо этого `Mesh.surface_get_material`.

<a id="entry-f1fb65a67656eb"></a>

### `get_surface_override_material_count() → int`

[mesh_instance_3d.cpp, строка 371](../source/scene/f5338033ec4036.html#f23)

Модификаторы `const`

Возвращает количество материалов переопределения поверхности. Это эквивалентно `Mesh.get_surface_count`. См. также `get_surface_override_material`.

<a id="entry-c9b970941d0fe7"></a>

### `set_blend_shape_value(blend_shape_idx: int, value: float) → void`

[mesh_instance_3d.cpp, строка 177](../source/scene/f5338033ec4036.html#f8)

Устанавливает значение формы смешивания в `blend_shape_idx` на `value`. Выдает ошибку, если `mesh` равен `null` или не имеет формы смешивания в этом индексе.

<a id="entry-58b71d2e327b13"></a>

### `set_surface_override_material(surface: int, material: Material) → void`

[mesh_instance_3d.cpp, строка 375](../source/scene/f5338033ec4036.html#f24)

Устанавливает переопределение `material` для указанного `surface` ресурса [Mesh](type-Mesh.md). Этот материал связан с этим [MeshInstance3D](type-MeshInstance3D.md), а не с `mesh`.
**Примечание:** Это назначает [Material](type-Material.md), связанный со свойствами Surface Material Override [MeshInstance3D](type-MeshInstance3D.md), а не материал внутри ресурса [Mesh](type-Mesh.md). Чтобы задать материал внутри ресурса [Mesh](type-Mesh.md), используйте вместо этого `Mesh.surface_set_material`.

## Свойства

<a id="entry-426ea8fa0121bd"></a>

### `mesh`

Тип `Mesh` · Запись `set_mesh` · Чтение `get_mesh`

Ресурс [Mesh](type-Mesh.md) для экземпляра.

<a id="entry-695e8b618afa21"></a>

### `skeleton`

Тип `NodePath` · Запись `set_skeleton_path` · Чтение `get_skeleton_path` · По умолчанию `NodePath("")`

[NodePath](type-NodePath.md) к связанному с экземпляром [Skeleton3D](type-Skeleton3D.md).
**Примечание:** Значение по умолчанию для этого свойства изменилось в Godot 4.6. Включите `ProjectSettings.animation/compatibility/default_parent_skeleton_in_mesh_instance_3d`, если для совместимости необходимо старое поведение.

<a id="entry-93bf1c8652e587"></a>

### `skin`

Тип `Skin` · Запись `set_skin` · Чтение `get_skin`

[Skin](type-Skin.md), который будет использоваться этим экземпляром.

## Дополнительные методы в дампе Windows

<a id="entry-49f615b6512693"></a>

### `set_mesh(mesh: Mesh) → void`

[mesh_instance_3d.cpp, строка 120](../source/scene/f5338033ec4036.html#f3)

Записывает значение свойства `mesh`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f0865df0416333"></a>

### `get_mesh() → Mesh`

[mesh_instance_3d.cpp, строка 148](../source/scene/f5338033ec4036.html#f4)

Возвращает значение свойства `mesh`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-dc8dc2d822af5c"></a>

### `set_skeleton_path(skeleton_path: NodePath) → void`

[mesh_instance_3d.cpp, строка 227](../source/scene/f5338033ec4036.html#f13)

Записывает значение свойства `skeleton`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c077e040495ef0"></a>

### `get_skeleton_path() → NodePath`

[mesh_instance_3d.cpp, строка 235](../source/scene/f5338033ec4036.html#f14)

Возвращает значение свойства `skeleton`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c2eb08e8b16736"></a>

### `set_skin(skin: Skin) → void`

[mesh_instance_3d.cpp, строка 210](../source/scene/f5338033ec4036.html#f10)

Записывает значение свойства `skin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0be2de238f571b"></a>

### `get_skin() → Skin`

[mesh_instance_3d.cpp, строка 219](../source/scene/f5338033ec4036.html#f11)

Возвращает значение свойства `skin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/mono/glue/GodotSharp/GodotSharp/Compat.cs](../source/modules/6813521cedc1d0.html)
- [scene/3d/mesh_instance_3d.cpp](../source/scene/f5338033ec4036.html)
