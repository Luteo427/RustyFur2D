# MeshInstance2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/MeshInstance2D.xml)

Узел, используемый для отображения [Mesh](type-Mesh.md) в 2D.

Узел, используемый для отображения [Mesh](type-Mesh.md) в 2D. Это может быть быстрее при рендеринге по сравнению с отображением узла [Sprite2D](type-Sprite2D.md) с большими прозрачными областями, особенно если узел занимает много места на экране при высоком разрешении области просмотра. Это связано с тем, что использование сетки, разработанной для соответствия непрозрачным областям спрайта, снизит коэффициент заполнения графического процессора (за счет увеличения использования вершинной обработки).
Если [Mesh](type-Mesh.md) необходимо создать более тысячи раз близко друг к другу, рассмотрите возможность использования [MultiMesh](type-MultiMesh.md) в [MultiMeshInstance2D](type-MultiMeshInstance2D.md).

[MeshInstance2D](type-MeshInstance2D.md) можно создать из существующего [Sprite2D](type-Sprite2D.md) с помощью инструмента на панели инструментов редактора. Выберите узел [Sprite2D](type-Sprite2D.md), затем выберите **Sprite2D > Преобразовать в MeshInstance2D** в верхней части области просмотра 2D-редактора.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [2D meshes](../manual/tutorials/2d/2d_meshes.html)

## Свойства

<a id="entry-426ea8fa0121bd"></a>

### `mesh`

Тип `Mesh` · Запись `set_mesh` · Чтение `get_mesh`

[Mesh](type-Mesh.md), который будет отрисован c помощью [MeshInstance2D](type-MeshInstance2D.md).

<a id="entry-88695f6d58f6ea"></a>

### `texture`

Тип `Texture2D` · Запись `set_texture` · Чтение `get_texture`

[Texture2D](type-Texture2D.md), который будет использоваться при использовании [CanvasItemMaterial](type-CanvasItemMaterial.md) по умолчанию. Доступ к нему можно получить как `TEXTURE` в шейдере CanvasItem.

## Сигналы

<a id="entry-1e009872b4e90d"></a>

### `texture_changed()`

Выдается при изменении `texture`.

## Дополнительные методы в дампе Windows

<a id="entry-49f615b6512693"></a>

### `set_mesh(mesh: Mesh) → void`

[mesh_instance_2d.cpp, строка 70](../source/scene/f9a57014d1405e.html#f2)

Записывает значение свойства `mesh`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f0865df0416333"></a>

### `get_mesh() → Mesh`

[mesh_instance_2d.cpp, строка 92](../source/scene/f9a57014d1405e.html#f3)

Возвращает значение свойства `mesh`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-da435adb1bf42e"></a>

### `set_texture(texture: Texture2D) → void`

[mesh_instance_2d.cpp, строка 96](../source/scene/f9a57014d1405e.html#f4)

Записывает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cd8d485624faab"></a>

### `get_texture() → Texture2D`

[mesh_instance_2d.cpp, строка 105](../source/scene/f9a57014d1405e.html#f5)

Возвращает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/mesh_instance_2d.cpp](../source/scene/f9a57014d1405e.html)
