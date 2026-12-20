# RenderSceneDataExtension

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RenderSceneData](type-RenderSceneData.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RenderSceneDataExtension.xml)

Этот класс позволяет реализовать RenderSceneData в GDExtension.

Этот класс позволяет реализовать RenderSceneData в GDExtension.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-aba95f34d488f8"></a>

### `_get_cam_projection() → Projection`

Модификаторы `virtual const`

Реализуйте это в GDExtension, чтобы вернуть камеру [Projection](type-Projection.md).

<a id="entry-65af8622275df5"></a>

### `_get_cam_transform() → Transform3D`

Модификаторы `virtual const`

Реализуйте это в GDExtension, чтобы вернуть камеру [Transform3D](type-Transform3D.md).

<a id="entry-84a24016f0db8a"></a>

### `_get_uniform_buffer() → RID`

Модификаторы `virtual const`

Реализуйте это в GDExtension, чтобы вернуть [RID](type-RID.md) однородного буфера, содержащего данные сцены, как UBO.

<a id="entry-d024109f313c3b"></a>

### `_get_view_count() → int`

Модификаторы `virtual const`

Реализуйте это в GDExtension, чтобы вернуть количество просмотров.

<a id="entry-e19306ed63d651"></a>

### `_get_view_eye_offset(view: int) → Vector3`

Модификаторы `virtual const`

Реализуйте это в GDExtension, чтобы вернуть смещение глаза для заданного `view`.

<a id="entry-70827a8fcd5824"></a>

### `_get_view_projection(view: int) → Projection`

Модификаторы `virtual const`

Реализуйте это в GDExtension, чтобы вернуть представление [Projection](type-Projection.md) для заданного `view`.

## Реализация в исходниках

- [servers/rendering/storage/render_data_extension.cpp](../source/servers/af3a84367e3d30.html)
