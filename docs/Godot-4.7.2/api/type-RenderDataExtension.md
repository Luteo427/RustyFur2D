# RenderDataExtension

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RenderData](type-RenderData.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RenderDataExtension.xml)

Этот класс позволяет реализовать RenderData в GDExtension.

Этот класс позволяет реализовать RenderData в GDExtension.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-7cfe496cfca53d"></a>

### `_get_camera_attributes() → RID`

Модификаторы `virtual const`

Реализуйте это в GDExtension, чтобы вернуть [RID](type-RID.md) для объекта атрибутов камеры реализации.

<a id="entry-e7ad602da02a6c"></a>

### `_get_environment() → RID`

Модификаторы `virtual const`

Реализуйте это в GDExtension, чтобы вернуть [RID](type-RID.md) объекта среды реализации.

<a id="entry-fdcfb05a5253a1"></a>

### `_get_render_scene_buffers() → RenderSceneBuffers`

Модификаторы `virtual const`

Реализуйте это в GDExtension, чтобы вернуть объект реализации [RenderSceneBuffers](type-RenderSceneBuffers.md).

<a id="entry-6f5e298e2a695e"></a>

### `_get_render_scene_data() → RenderSceneData`

Модификаторы `virtual const`

Реализуйте это в GDExtension, чтобы вернуть объект реализации [RenderSceneDataExtension](type-RenderSceneDataExtension.md).

## Реализация в исходниках

- [servers/rendering/storage/render_data_extension.cpp](../source/servers/af3a84367e3d30.html)
