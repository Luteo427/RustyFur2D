# Texture2DArray

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [ImageTextureLayered](type-ImageTextureLayered.md) → [TextureLayered](type-TextureLayered.md) → [Texture](type-Texture.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Texture2DArray.xml)

Один ресурс текстуры, состоящий из нескольких отдельных изображений. Каждое изображение имеет одинаковые размеры и количество уровней mipmap.

Texture2DArray отличается от Texture3D: Texture2DArray не поддерживает трилинейную интерполяцию между [Image](type-Image.md), т. е. смешивание отсутствует. См. также [Cubemap](type-Cubemap.md) и [CubemapArray](type-CubemapArray.md), которые являются массивами текстур со специализированными функциями кубической карты.
Texture2DArray также отличается от [AtlasTexture](type-AtlasTexture.md): в Texture2DArray все изображения обрабатываются отдельно. В атласе регионы (т. е. отдельные изображения) могут быть разных размеров. Кроме того, обычно необходимо добавлять отступ вокруг регионов, чтобы предотвратить случайное UV-сопоставление с несколькими регионами. То же самое касается и mip-сопоставления: цепочки Mip-карт обрабатываются отдельно для каждого слоя. В атласе нарезка должна выполняться вручную в шейдере фрагментов.
Чтобы создать такой файл текстуры самостоятельно, повторно импортируйте файлы изображений с помощью предустановок импорта редактора Godot. Чтобы создать Texture2DArray из кода, используйте `ImageTextureLayered.create_from_images` для экземпляра класса Texture2DArray.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-a79ce462386256"></a>

### `create_placeholder() → Resource`

[image_texture.cpp, строка 544](../source/scene/1eee8cbb1d8927.html#f55)

Модификаторы `const`

Создает версию-заполнитель этого ресурса ([PlaceholderTexture2DArray](type-PlaceholderTexture2DArray.md)).

## Реализация в исходниках

- [scene/resources/image_texture.cpp](../source/scene/1eee8cbb1d8927.html)
- [scene/resources/image_texture.h](../source/scene/1f1adac90a9d00.html)
