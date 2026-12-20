# RenderSceneBuffersExtension

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RenderSceneBuffers](type-RenderSceneBuffers.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RenderSceneBuffersExtension.xml)

Этот класс позволяет реализовать RenderSceneBuffer в GDExtension.

Этот класс позволяет реализовать RenderSceneBuffer в GDExtension.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-5a474e9983ef04"></a>

### `_configure(config: RenderSceneBuffersConfiguration) → void`

Модификаторы `virtual`

Реализуйте это в GDExtension для обработки (изменения) размера области просмотра.

<a id="entry-35a464bec9401b"></a>

### `_set_anisotropic_filtering_level(anisotropic_filtering_level: int) → void`

Модификаторы `virtual`

Реализуйте это в GDExtension, чтобы изменить уровень анизотропной фильтрации.

<a id="entry-9ebf09376b9015"></a>

### `_set_fsr_sharpness(fsr_sharpness: float) → void`

Модификаторы `virtual`

Реализуйте это в GDExtension, чтобы записать новое значение резкости FSR.

<a id="entry-e38f34299014ce"></a>

### `_set_texture_mipmap_bias(texture_mipmap_bias: float) → void`

Модификаторы `virtual`

Реализуйте это в GDExtension, чтобы изменить смещение текстуры MIP-карты.

<a id="entry-8ba3ce3ab4aef5"></a>

### `_set_use_debanding(use_debanding: bool) → void`

Модификаторы `virtual`

Реализуйте это в GDExtension, чтобы реагировать на изменение флага дебандинга.

## Реализация в исходниках

- [servers/rendering/storage/render_data_extension.cpp](../source/servers/af3a84367e3d30.html)
- [servers/rendering/storage/render_data_extension.h](../source/servers/91d2fe9afb9dab.html)
