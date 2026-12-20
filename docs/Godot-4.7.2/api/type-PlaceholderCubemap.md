# PlaceholderCubemap

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [PlaceholderTextureLayered](type-PlaceholderTextureLayered.md) → [TextureLayered](type-TextureLayered.md) → [Texture](type-Texture.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PlaceholderCubemap.xml)

[Cubemap](type-Cubemap.md) без данных изображения.

Этот класс заменяет [Cubemap](type-Cubemap.md) или производный от [Cubemap](type-Cubemap.md) класс в 2 условиях:
- В режиме выделенного сервера, где данные изображения не должны влиять на игровую логику. Это позволяет значительно уменьшить размер экспортируемого PCK.
- Когда производный от [Cubemap](type-Cubemap.md) класс отсутствует, например, при использовании другой версии движка.
**Примечание:** Этот класс не предназначен для рендеринга или использования в шейдерах. Такие операции, как расчет UV, не гарантируют свою работоспособность.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Реализация в исходниках

- [scene/resources/placeholder_textures.h](../source/scene/88b6899b348b1f.html)
