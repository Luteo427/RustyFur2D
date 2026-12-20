# MultiMeshInstance2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/MultiMeshInstance2D.xml)

Узел, который создает экземпляр [MultiMesh](type-MultiMesh.md) в 2D.

[MultiMeshInstance2D](type-MultiMeshInstance2D.md) — это специализированный узел для создания экземпляра ресурса [MultiMesh](type-MultiMesh.md) в 2D. Это может ускорить рендеринг по сравнению с отображением множества узлов [Sprite2D](type-Sprite2D.md) с большими прозрачными областями, особенно если узлы занимают много места на экране при высоком разрешении области просмотра. Это связано с тем, что использование сетки, разработанной для соответствия непрозрачным областям спрайтов, снизит использование коэффициента заполнения GPU (за счет увеличения использования вершинной обработки).
Использование аналогично [MultiMeshInstance3D](type-MultiMeshInstance3D.md).

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-8a3f9740128c1c"></a>

### `multimesh`

Тип `MultiMesh` · Запись `set_multimesh` · Чтение `get_multimesh`

[MultiMesh](type-MultiMesh.md), который будет отрисован [MultiMeshInstance2D](type-MultiMeshInstance2D.md).

<a id="entry-88695f6d58f6ea"></a>

### `texture`

Тип `Texture2D` · Запись `set_texture` · Чтение `get_texture`

[Texture2D](type-Texture2D.md), который будет использоваться при использовании [CanvasItemMaterial](type-CanvasItemMaterial.md) по умолчанию. Доступ к нему можно получить как `TEXTURE` в шейдере CanvasItem.

## Сигналы

<a id="entry-1e009872b4e90d"></a>

### `texture_changed()`

Выдается при изменении `texture`.

## Дополнительные методы в дампе Windows

<a id="entry-dc40fa59715384"></a>

### `set_multimesh(multimesh: MultiMesh) → void`

[multimesh_instance_2d.cpp, строка 86](../source/scene/4b06124681c24d.html#f4)

Записывает значение свойства `multimesh`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8554b77fc7b467"></a>

### `get_multimesh() → MultiMesh`

[multimesh_instance_2d.cpp, строка 101](../source/scene/4b06124681c24d.html#f5)

Возвращает значение свойства `multimesh`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-da435adb1bf42e"></a>

### `set_texture(texture: Texture2D) → void`

[multimesh_instance_2d.cpp, строка 105](../source/scene/4b06124681c24d.html#f6)

Записывает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cd8d485624faab"></a>

### `get_texture() → Texture2D`

[multimesh_instance_2d.cpp, строка 114](../source/scene/4b06124681c24d.html#f7)

Возвращает значение свойства `texture`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/multimesh_instance_2d.cpp](../source/scene/4b06124681c24d.html)
