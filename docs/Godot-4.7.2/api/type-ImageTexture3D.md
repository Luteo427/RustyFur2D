# ImageTexture3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Texture3D](type-Texture3D.md) → [Texture](type-Texture.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ImageTexture3D.xml)

Текстура с 3 измерениями.

[ImageTexture3D](type-ImageTexture3D.md) — это трехмерная [ImageTexture](type-ImageTexture.md), которая имеет ширину, высоту и глубину. См. также [ImageTextureLayered](type-ImageTextureLayered.md).
3D-текстуры обычно используются для хранения карт плотности для [FogMaterial](type-FogMaterial.md), LUT-таблиц цветовой коррекции для [Environment](type-Environment.md), векторных полей для [GPUParticlesAttractorVectorField3D](type-GPUParticlesAttractorVectorField3D.md) и карт столкновений для [GPUParticlesCollisionSDF3D](type-GPUParticlesCollisionSDF3D.md). 3D-текстуры также можно использовать в пользовательских шейдерах.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-ddf96ac50857df"></a>

### `create(format: int, width: int, height: int, depth: int, use_mipmaps: bool, data: Image[]) → int`

[image_texture.cpp, строка 426](../source/scene/1eee8cbb1d8927.html#f44)

Перечисление результата `Error`

Аргумент `format` · Перечисление `Image.Format`

Создает [ImageTexture3D](type-ImageTexture3D.md) с указанными `format`, `width`, `height` и `depth`. Если `use_mipmaps` равен `true`, генерирует mip-карты для [ImageTexture3D](type-ImageTexture3D.md).

<a id="entry-fc95e6d2c98b60"></a>

### `update(data: Image[]) → void`

[image_texture.cpp, строка 445](../source/scene/1eee8cbb1d8927.html#f45)

Заменяет существующие данные текстуры слоями, указанными в `data`. Размер `data` должен соответствовать параметрам, которые использовались для `create`. Другими словами, размер текстуры или ее формат нельзя изменить, вызвав `update`.

## Реализация в исходниках

- [scene/resources/image_texture.cpp](../source/scene/1eee8cbb1d8927.html)
