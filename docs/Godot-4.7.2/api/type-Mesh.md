# Mesh

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Mesh.xml)

[Resource](type-Resource.md) содержащий геометрию на основе массива вершин.

Mesh — это тип [Resource](type-Resource.md), который содержит геометрию на основе массива вершин, разделенную на *поверхности*. Каждая поверхность содержит полностью отдельный массив и материал, используемый для ее рисования. С точки зрения дизайна, сетка с несколькими поверхностями предпочтительнее одной поверхности, поскольку объекты, созданные в программном обеспечении для редактирования 3D, обычно содержат несколько материалов. Максимальное количество поверхностей на сетку — `RenderingServer.MAX_MESH_SURFACES`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [3D Material Testers Demo](https://godotengine.org/asset-library/asset/2742)
- [3D Kinematic Character Demo](https://godotengine.org/asset-library/asset/2739)
- [3D Platformer Demo](https://godotengine.org/asset-library/asset/2748)
- [Third Person Shooter (TPS) Demo](https://godotengine.org/asset-library/asset/2710)

## Методы

<a id="entry-35b0956abcb0c9"></a>

### `_get_aabb() → AABB`

Модификаторы `virtual required const`

Виртуальный метод для переопределения [AABB](type-AABB.md) для пользовательского класса, расширяющего [Mesh](type-Mesh.md).

<a id="entry-afa127c2893154"></a>

### `_get_blend_shape_count() → int`

Модификаторы `virtual required const`

Виртуальный метод для переопределения количества форм смешивания для пользовательского класса, расширяющего [Mesh](type-Mesh.md).

<a id="entry-2634a072fca7c3"></a>

### `_get_blend_shape_name(index: int) → StringName`

Модификаторы `virtual required const`

Виртуальный метод для переопределения извлечения имен форм смешивания для пользовательского класса, расширяющего [Mesh](type-Mesh.md).

<a id="entry-8918a7092cc4b8"></a>

### `_get_surface_count() → int`

Модификаторы `virtual required const`

Виртуальный метод для переопределения количества поверхностей для пользовательского класса, расширяющего [Mesh](type-Mesh.md).

<a id="entry-5d53106e5d4365"></a>

### `_set_blend_shape_name(index: int, name: StringName) → void`

Модификаторы `virtual required`

Виртуальный метод для переопределения имен форм смешивания для пользовательского класса, расширяющего [Mesh](type-Mesh.md).

<a id="entry-2af08bad69be0a"></a>

### `_surface_get_array_index_len(index: int) → int`

Модификаторы `virtual required const`

Виртуальный метод для переопределения длины индекса массива поверхности для пользовательского класса, расширяющего [Mesh](type-Mesh.md).

<a id="entry-be7c11770bf5c6"></a>

### `_surface_get_array_len(index: int) → int`

Модификаторы `virtual required const`

Виртуальный метод для переопределения длины массива поверхности для пользовательского класса, расширяющего [Mesh](type-Mesh.md).

<a id="entry-0dd4c1491db4d4"></a>

### `_surface_get_arrays(index: int) → Array`

Модификаторы `virtual required const`

Виртуальный метод для переопределения массивов поверхности для пользовательского класса, расширяющего [Mesh](type-Mesh.md).

<a id="entry-4e0b5697e9612f"></a>

### `_surface_get_blend_shape_arrays(index: int) → Array[]`

Модификаторы `virtual required const`

Виртуальный метод для переопределения массивов формы смешивания для пользовательского класса, расширяющего [Mesh](type-Mesh.md).

<a id="entry-f6b21909b4ffd2"></a>

### `_surface_get_format(index: int) → int`

Модификаторы `virtual required const`

Виртуальный метод для переопределения формата поверхности для пользовательского класса, расширяющего [Mesh](type-Mesh.md).

<a id="entry-421a919c140e14"></a>

### `_surface_get_lods(index: int) → Dictionary`

Модификаторы `virtual required const`

Виртуальный метод для переопределения уровней детализации (LOD) поверхности для пользовательского класса, расширяющего [Mesh](type-Mesh.md).

<a id="entry-0cc1592bee34fa"></a>

### `_surface_get_material(index: int) → Material`

Модификаторы `virtual required const`

Виртуальный метод для переопределения материала поверхности для пользовательского класса, расширяющего [Mesh](type-Mesh.md).

<a id="entry-a969e51a970fba"></a>

### `_surface_get_primitive_type(index: int) → int`

Модификаторы `virtual required const`

Виртуальный метод для переопределения типа примитива поверхности, для пользовательского класса, расширяющего [Mesh](type-Mesh.md).

<a id="entry-ef898b5eb4d425"></a>

### `_surface_set_material(index: int, material: Material) → void`

Модификаторы `virtual required`

Виртуальный метод для переопределения настройки `material` по указанному `index` для пользовательского класса, расширяющего [Mesh](type-Mesh.md).

<a id="entry-436191abd05a8c"></a>

### `create_convex_shape(clean: bool = true, simplify: bool = false) → ConvexPolygonShape3D`

[mesh.cpp, строка 541](../source/scene/e84616c8a1b4f2.html#f48)

Модификаторы `const`

Рассчитайте [ConvexPolygonShape3D](type-ConvexPolygonShape3D.md) из сетки.
Если `clean` равен `true` (по умолчанию), дублирующиеся и внутренние вершины удаляются автоматически. Вы можете установить его на `false`, чтобы ускорить процесс, если он не нужен.
Если `simplify` равен `true`, геометрию можно дополнительно упростить, чтобы уменьшить количество вершин. По умолчанию отключено.

<a id="entry-20d0f9dcd3d290"></a>

### `create_outline(margin: float) → Mesh`

[mesh.cpp, строка 602](../source/scene/e84616c8a1b4f2.html#f50)

Модификаторы `const`

Рассчитайте контурную сетку с определенным смещением (границей) от исходной сетки.
**Примечание:** Этот метод обычно возвращает вершины в обратном порядке (например, по часовой стрелке против часовой стрелки).

<a id="entry-a79ce462386256"></a>

### `create_placeholder() → Resource`

[mesh.cpp, строка 809](../source/scene/e84616c8a1b4f2.html#f53)

Модификаторы `const`

Создает версию-заполнитель этого ресурса ([PlaceholderMesh](type-PlaceholderMesh.md)).

<a id="entry-8cb18b02249f52"></a>

### `create_trimesh_shape() → ConcavePolygonShape3D`

[mesh.cpp, строка 580](../source/scene/e84616c8a1b4f2.html#f49)

Модификаторы `const`

Рассчитайте [ConcavePolygonShape3D](type-ConcavePolygonShape3D.md) из сетки.

<a id="entry-cf1ee63b197ae3"></a>

### `generate_triangle_mesh() → TriangleMesh`

[mesh.cpp, строка 290](../source/scene/e84616c8a1b4f2.html#f41)

Модификаторы `const`

Сгенерировать [TriangleMesh](type-TriangleMesh.md) из сетки. Рассматривает только поверхности, использующие один из этих примитивных типов: `PRIMITIVE_TRIANGLES`, `PRIMITIVE_TRIANGLE_STRIP`.

<a id="entry-7b2f16832a5684"></a>

### `get_aabb() → AABB`

[mesh.cpp, строка 284](../source/scene/e84616c8a1b4f2.html#f40)

Модификаторы `const`

Возвращает наименьший [AABB](type-AABB.md), охватывающий эту сетку в локальном пространстве. Не влияет на `custom_aabb`.
**Примечание:** Это реализовано только для [ArrayMesh](type-ArrayMesh.md) и [PrimitiveMesh](type-PrimitiveMesh.md).

<a id="entry-99067a5562cc79"></a>

### `get_faces() → PackedVector3Array`

[mesh.cpp, строка 524](../source/scene/e84616c8a1b4f2.html#f46)

Модификаторы `const`

Возвращает все вершины, составляющие грани сетки. Каждые три вершины представляют один треугольник.

<a id="entry-6de463dd80c439"></a>

### `get_surface_count() → int`

[mesh.cpp, строка 210](../source/scene/e84616c8a1b4f2.html#f27)

Модификаторы `const`

Возвращает количество поверхностей, которые содержит [Mesh](type-Mesh.md). Это эквивалентно `MeshInstance3D.get_surface_override_material_count`.

<a id="entry-f313a444ba8d71"></a>

### `surface_get_arrays(surf_idx: int) → Array`

[mesh.cpp, строка 228](../source/scene/e84616c8a1b4f2.html#f30)

Модификаторы `const`

Возвращает массивы вершин, нормалей, UV и т. д., составляющих запрошенную поверхность (см. `ArrayMesh.add_surface_from_arrays`).

<a id="entry-3a28b486716642"></a>

### `surface_get_blend_shape_arrays(surf_idx: int) → Array[]`

[mesh.cpp, строка 234](../source/scene/e84616c8a1b4f2.html#f31)

Модификаторы `const`

Возвращает массивы форм смешивания для запрошенной поверхности.

<a id="entry-ac75324dda5788"></a>

### `surface_get_material(surf_idx: int) → Material`

[mesh.cpp, строка 262](../source/scene/e84616c8a1b4f2.html#f36)

Модификаторы `const`

Возвращает [Material](type-Material.md) в заданной поверхности. Поверхность визуализируется с использованием этого материала.
**Примечание:** Это возвращает материал в ресурсе [Mesh](type-Mesh.md), а не [Material](type-Material.md), связанный со свойствами переопределения материала поверхности [MeshInstance3D](type-MeshInstance3D.md). Чтобы получить [Material](type-Material.md), связанный со свойствами переопределения материала поверхности [MeshInstance3D](type-MeshInstance3D.md), используйте вместо этого `MeshInstance3D.get_surface_override_material`.

<a id="entry-c70103d34c54a4"></a>

### `surface_set_material(surf_idx: int, material: Material) → void`

[mesh.cpp, строка 258](../source/scene/e84616c8a1b4f2.html#f35)

Устанавливает [Material](type-Material.md) для заданной поверхности. Поверхность будет визуализирована с использованием этого материала.
**Примечание:** Это назначает материал в ресурсе [Mesh](type-Mesh.md), а не [Material](type-Material.md), связанный со свойствами переопределения материала поверхности [MeshInstance3D](type-MeshInstance3D.md). Чтобы установить [Material](type-Material.md), связанный со свойствами переопределения материала поверхности [MeshInstance3D](type-MeshInstance3D.md), используйте вместо этого `MeshInstance3D.set_surface_override_material`.

## Свойства

<a id="entry-66ee4d1823eff5"></a>

### `lightmap_size_hint`

Тип `Vector2i` · Запись `set_lightmap_size_hint` · Чтение `get_lightmap_size_hint` · По умолчанию `Vector2i(0, 0)`

Устанавливает подсказку, которая будет использоваться для разрешения карты освещения (lightmap).

## Константы и перечисления

<a id="entry-d9159b8f1f0fe3"></a>

### `PRIMITIVE_POINTS`

Значение `0` · Перечисление `PrimitiveType`

Отобразить массив в виде точек (одна вершина равна одной точке).

<a id="entry-dd7da14bcb5e98"></a>

### `PRIMITIVE_LINES`

Значение `1` · Перечисление `PrimitiveType`

Визуализирует массив в виде линий (через каждые две вершины создается линия).

<a id="entry-93d5aab7663c3f"></a>

### `PRIMITIVE_LINE_STRIP`

Значение `2` · Перечисление `PrimitiveType`

Визуализируйте массив как линейную полосу (Line Strip).

<a id="entry-a671140c95a363"></a>

### `PRIMITIVE_TRIANGLES`

Значение `3` · Перечисление `PrimitiveType`

Визуализируем массив в виде треугольников (через каждые три вершины создается треугольник).

<a id="entry-fc877d4c949311"></a>

### `PRIMITIVE_TRIANGLE_STRIP`

Значение `4` · Перечисление `PrimitiveType`

Визуализируйте массив в виде полосок треугольников (Triangle Strips).

<a id="entry-99a3b75a488ba3"></a>

### `ARRAY_VERTEX`

Значение `0` · Перечисление `ArrayType`

[PackedVector3Array](type-PackedVector3Array.md), [PackedVector2Array](type-PackedVector2Array.md) или [Array](type-Array.md) позиций вершин.

<a id="entry-57cb1fc55e7a62"></a>

### `ARRAY_NORMAL`

Значение `1` · Перечисление `ArrayType`

[PackedVector3Array](type-PackedVector3Array.md) нормалей вершин.
**Примечание:** Массив должен состоять из векторов нормалей, в противном случае они будут нормализованы движком, что может привести к визуальным расхождениям.

<a id="entry-533cda6386b86d"></a>

### `ARRAY_TANGENT`

Значение `2` · Перечисление `ArrayType`

[PackedFloat32Array](type-PackedFloat32Array.md) касательных вершин. Каждый элемент в группах по 4 плавающих элемента, первые 3 плавающих элемента определяют касательную, а последний — направление бинормали как -1 или 1.

<a id="entry-fcbb9c0811d12c"></a>

### `ARRAY_COLOR`

Значение `3` · Перечисление `ArrayType`

[PackedColorArray](type-PackedColorArray.md) цветов вершин.

<a id="entry-7dc4dfe82cd1e0"></a>

### `ARRAY_TEX_UV`

Значение `4` · Перечисление `ArrayType`

[PackedVector2Array](type-PackedVector2Array.md) для UV-координат.

<a id="entry-1f0c22e9779d30"></a>

### `ARRAY_TEX_UV2`

Значение `5` · Перечисление `ArrayType`

[PackedVector2Array](type-PackedVector2Array.md) для вторых UV-координат.

<a id="entry-c57a029a645545"></a>

### `ARRAY_CUSTOM0`

Значение `6` · Перечисление `ArrayType`

Содержит пользовательский цветовой канал 0. [PackedByteArray](type-PackedByteArray.md), если `(format >> Mesh.ARRAY_FORMAT_CUSTOM0_SHIFT) & Mesh.ARRAY_FORMAT_CUSTOM_MASK` равен `ARRAY_CUSTOM_RGBA8_UNORM`, `ARRAY_CUSTOM_RGBA8_SNORM`, `ARRAY_CUSTOM_RG_HALF` или `ARRAY_CUSTOM_RGBA_HALF`. [PackedFloat32Array](type-PackedFloat32Array.md) в противном случае.

<a id="entry-d963642d73bab2"></a>

### `ARRAY_CUSTOM1`

Значение `7` · Перечисление `ArrayType`

Содержит пользовательский цветовой канал 1. [PackedByteArray](type-PackedByteArray.md), если `(format >> Mesh.ARRAY_FORMAT_CUSTOM1_SHIFT) & Mesh.ARRAY_FORMAT_CUSTOM_MASK` равен `ARRAY_CUSTOM_RGBA8_UNORM`, `ARRAY_CUSTOM_RGBA8_SNORM`, `ARRAY_CUSTOM_RG_HALF` или `ARRAY_CUSTOM_RGBA_HALF`. [PackedFloat32Array](type-PackedFloat32Array.md) в противном случае.

<a id="entry-0a9409f1ba5431"></a>

### `ARRAY_CUSTOM2`

Значение `8` · Перечисление `ArrayType`

Содержит пользовательский цветовой канал 2. [PackedByteArray](type-PackedByteArray.md), если `(format >> Mesh.ARRAY_FORMAT_CUSTOM2_SHIFT) & Mesh.ARRAY_FORMAT_CUSTOM_MASK` равен `ARRAY_CUSTOM_RGBA8_UNORM`, `ARRAY_CUSTOM_RGBA8_SNORM`, `ARRAY_CUSTOM_RG_HALF` или `ARRAY_CUSTOM_RGBA_HALF`. [PackedFloat32Array](type-PackedFloat32Array.md) в противном случае.

<a id="entry-4eb095a091e40f"></a>

### `ARRAY_CUSTOM3`

Значение `9` · Перечисление `ArrayType`

Содержит пользовательский цветовой канал 3. [PackedByteArray](type-PackedByteArray.md), если `(format >> Mesh.ARRAY_FORMAT_CUSTOM3_SHIFT) & Mesh.ARRAY_FORMAT_CUSTOM_MASK` равен `ARRAY_CUSTOM_RGBA8_UNORM`, `ARRAY_CUSTOM_RGBA8_SNORM`, `ARRAY_CUSTOM_RG_HALF` или `ARRAY_CUSTOM_RGBA_HALF`. [PackedFloat32Array](type-PackedFloat32Array.md) в противном случае.

<a id="entry-3e9f184e2429ed"></a>

### `ARRAY_BONES`

Значение `10` · Перечисление `ArrayType`

[PackedFloat32Array](type-PackedFloat32Array.md) или [PackedInt32Array](type-PackedInt32Array.md) индексов костей. Содержит 4 или 8 чисел на вершину в зависимости от наличия флага `ARRAY_FLAG_USE_8_BONE_WEIGHTS`.

<a id="entry-33468d499729f4"></a>

### `ARRAY_WEIGHTS`

Значение `11` · Перечисление `ArrayType`

[PackedFloat32Array](type-PackedFloat32Array.md) или [PackedFloat64Array](type-PackedFloat64Array.md) весов костей в диапазоне от `0.0` до `1.0` (включительно). Содержит 4 или 8 чисел на вершину в зависимости от наличия флага `ARRAY_FLAG_USE_8_BONE_WEIGHTS`.

<a id="entry-5f2921e935d9b4"></a>

### `ARRAY_INDEX`

Значение `12` · Перечисление `ArrayType`

[PackedInt32Array](type-PackedInt32Array.md) целых чисел, используемых в качестве индексов, ссылающихся на вершины, цвета, нормали, касательные и текстуры. Все эти массивы должны иметь то же количество элементов, что и массив вершин. Ни один индекс не может выходить за пределы размера массива вершин. Когда присутствует этот массив индексов, он переводит функцию в «индексный режим», где индекс выбирает *i*-ю вершину, нормаль, касательную, цвет, UV и т. д. Это означает, что если вы хотите иметь разные нормали или цвета вдоль ребра, вам нужно дублировать вершины.
Для треугольников массив индексов интерпретируется как тройки, ссылающиеся на вершины каждого треугольника. Для линий массив индексов состоит из пар, указывающих начало и конец каждой линии.

<a id="entry-edd8159b8ac0c3"></a>

### `ARRAY_MAX`

Значение `13` · Перечисление `ArrayType`

Представляет размер перечисления `ArrayType`.

<a id="entry-102c106c0edad0"></a>

### `ARRAY_CUSTOM_RGBA8_UNORM`

Значение `0` · Перечисление `ArrayCustomFormat`

Указывает, что этот пользовательский канал содержит беззнаковые нормализованные байтовые цвета от 0 до 1, закодированные как [PackedByteArray](type-PackedByteArray.md).

<a id="entry-46881369bc6fff"></a>

### `ARRAY_CUSTOM_RGBA8_SNORM`

Значение `1` · Перечисление `ArrayCustomFormat`

Указывает, что этот пользовательский канал содержит знаковые нормализованные байтовые цвета от -1 до 1, закодированные как [PackedByteArray](type-PackedByteArray.md).

<a id="entry-d74fe34bc27235"></a>

### `ARRAY_CUSTOM_RG_HALF`

Значение `2` · Перечисление `ArrayCustomFormat`

Указывает, что этот пользовательский канал содержит цвета с плавающей точкой половинной (precision) точности, закодированные как [PackedByteArray](type-PackedByteArray.md). Используются только красный и зеленый каналы.

<a id="entry-d2b7a9ed1527b3"></a>

### `ARRAY_CUSTOM_RGBA_HALF`

Значение `3` · Перечисление `ArrayCustomFormat`

Указывает, что этот пользовательский канал содержит цвета с плавающей точкой половинной (precision) точности, закодированные как [PackedByteArray](type-PackedByteArray.md).

<a id="entry-2ed9062ae5ba31"></a>

### `ARRAY_CUSTOM_R_FLOAT`

Значение `4` · Перечисление `ArrayCustomFormat`

Указывает, что этот пользовательский канал содержит полные плавающие цвета в [PackedFloat32Array](type-PackedFloat32Array.md). Используется только красный канал.

<a id="entry-000806a5ec553d"></a>

### `ARRAY_CUSTOM_RG_FLOAT`

Значение `5` · Перечисление `ArrayCustomFormat`

Указывает, что этот пользовательский канал содержит полные плавающие цвета в [PackedFloat32Array](type-PackedFloat32Array.md). Используются только красные и зеленые каналы.

<a id="entry-373fde1e40e268"></a>

### `ARRAY_CUSTOM_RGB_FLOAT`

Значение `6` · Перечисление `ArrayCustomFormat`

Указывает, что этот пользовательский канал содержит полные плавающие цвета в [PackedFloat32Array](type-PackedFloat32Array.md). Используются только красный, зеленый и синий каналы.

<a id="entry-b019d23a51fd01"></a>

### `ARRAY_CUSTOM_RGBA_FLOAT`

Значение `7` · Перечисление `ArrayCustomFormat`

Указывает, что этот пользовательский канал содержит полные плавающие цвета в [PackedFloat32Array](type-PackedFloat32Array.md).

<a id="entry-2022b7d340bdfe"></a>

### `ARRAY_CUSTOM_MAX`

Значение `8` · Перечисление `ArrayCustomFormat`

Представляет размер перечисления `ArrayCustomFormat`.

<a id="entry-d34cb9f77fc06a"></a>

### `ARRAY_FORMAT_VERTEX`

Значение `1` · Перечисление `ArrayFormat` · Битовая маска `true`

Массив сетки содержит вершины. Все сетки требуют массив вершин, поэтому он всегда должен присутствовать.

<a id="entry-767a1705dba3ff"></a>

### `ARRAY_FORMAT_NORMAL`

Значение `2` · Перечисление `ArrayFormat` · Битовая маска `true`

Массив сетки содержит нормали.

<a id="entry-6b11fe08071e3b"></a>

### `ARRAY_FORMAT_TANGENT`

Значение `4` · Перечисление `ArrayFormat` · Битовая маска `true`

Массив сетки содержит касательные.

<a id="entry-1f8c97cd411f39"></a>

### `ARRAY_FORMAT_COLOR`

Значение `8` · Перечисление `ArrayFormat` · Битовая маска `true`

Массив сетки содержит цвета.

<a id="entry-7582bd6b13e73b"></a>

### `ARRAY_FORMAT_TEX_UV`

Значение `16` · Перечисление `ArrayFormat` · Битовая маска `true`

Массив сетки содержит UV.

<a id="entry-038b9f09c89862"></a>

### `ARRAY_FORMAT_TEX_UV2`

Значение `32` · Перечисление `ArrayFormat` · Битовая маска `true`

Массив сетки содержит второй UV.

<a id="entry-1a0d62379a184c"></a>

### `ARRAY_FORMAT_CUSTOM0`

Значение `64` · Перечисление `ArrayFormat` · Битовая маска `true`

Массив сетки содержит пользовательский индекс канала 0.

<a id="entry-035aac93f82a3a"></a>

### `ARRAY_FORMAT_CUSTOM1`

Значение `128` · Перечисление `ArrayFormat` · Битовая маска `true`

Массив ячеек содержит пользовательский индекс канала 1.

<a id="entry-ac6c44db731773"></a>

### `ARRAY_FORMAT_CUSTOM2`

Значение `256` · Перечисление `ArrayFormat` · Битовая маска `true`

Массив ячеек содержит пользовательский индекс канала 2.

<a id="entry-1c430ebaad7740"></a>

### `ARRAY_FORMAT_CUSTOM3`

Значение `512` · Перечисление `ArrayFormat` · Битовая маска `true`

Массив ячеек содержит пользовательский индекс канала 3.

<a id="entry-04d616afa93248"></a>

### `ARRAY_FORMAT_BONES`

Значение `1024` · Перечисление `ArrayFormat` · Битовая маска `true`

Массив сетки содержит кости.

<a id="entry-4c4f1d5a115402"></a>

### `ARRAY_FORMAT_WEIGHTS`

Значение `2048` · Перечисление `ArrayFormat` · Битовая маска `true`

Массив сетки содержит веса костей.

<a id="entry-c064fca2d99606"></a>

### `ARRAY_FORMAT_INDEX`

Значение `4096` · Перечисление `ArrayFormat` · Битовая маска `true`

Массив сетки использует индексы.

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

Флаг, используемый для обозначения того, что сетка содержит до 8 влияний костей на вершину. Этот флаг указывает, что элементы `ARRAY_BONES` и `ARRAY_WEIGHTS` будут иметь двойную длину.

<a id="entry-dbae739872e7a9"></a>

### `ARRAY_FLAG_USES_EMPTY_VERTEX_ARRAY`

Значение `268435456` · Перечисление `ArrayFormat` · Битовая маска `true`

Флаг, используемый для обозначения того, что сетка намеренно не содержит массива вершин.

<a id="entry-8fb94f53a6b44f"></a>

### `ARRAY_FLAG_COMPRESS_ATTRIBUTES`

Значение `536870912` · Перечисление `ArrayFormat` · Битовая маска `true`

Флаг, используемый для обозначения того, что сетка использует сжатые атрибуты (вершины, нормали, касательные, UV). Когда включена эта форма сжатия, позиции вершин будут упакованы в атрибут RGBA16UNORM и масштабированы в вершинном шейдере. Нормаль и касательная будут упакованы в RG16UNORM, представляющий ось, и 16-битное число с плавающей точкой, сохраненное в A-канале вершины. UV будут использовать 16-битные нормализованные числа с плавающей точкой вместо полных 32-битных знаковых чисел с плавающей точкой. При использовании этого режима сжатия необходимо использовать либо для вершины, нормали и касательные, либо только вершины. Вы не можете использовать нормали без касательных. Импортеры автоматически включат это сжатие, если смогут.

<a id="entry-c8da0ab10a488d"></a>

### `BLEND_SHAPE_MODE_NORMALIZED`

Значение `0` · Перечисление `BlendShapeMode`

Формы смешивания нормализованы.

<a id="entry-7a35b1eb95b1b8"></a>

### `BLEND_SHAPE_MODE_RELATIVE`

Значение `1` · Перечисление `BlendShapeMode`

Формы смешивания определяются относительно базового веса.

## Дополнительные методы в дампе Windows

<a id="entry-4d5bab07649b8e"></a>

### `set_lightmap_size_hint(size: Vector2i) → void`

[mesh.cpp, строка 801](../source/scene/e84616c8a1b4f2.html#f51)

Записывает значение свойства `lightmap_size_hint`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c2c89ab585969d"></a>

### `get_lightmap_size_hint() → Vector2i`

[mesh.cpp, строка 805](../source/scene/e84616c8a1b4f2.html#f52)

Возвращает значение свойства `lightmap_size_hint`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/mesh.cpp](../source/scene/e84616c8a1b4f2.html)
