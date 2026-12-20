# RenderSceneBuffers

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RenderSceneBuffers.xml)

Объект буфера абстрактной сцены, созданный для каждого окна просмотра, для которого выполняется 3D-рендеринг.

Абстрактный объект буферов сцены, создаваемый для каждого видового окна, для которого выполняется 3D-рендеринг. Он управляет любыми дополнительными буферами, используемыми во время рендеринга, и будет отбрасывать буферы при изменении размера видового окна. См. также [RenderSceneBuffersRD](type-RenderSceneBuffersRD.md).
**Примечание:** Это внутренний объект сервера рендеринга. Не создавайте экземпляр этого класса из скрипта.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Методы

<a id="entry-e5910f92f68387"></a>

### `configure(config: RenderSceneBuffersConfiguration) → void`

Этот метод вызывается сервером рендеринга при изменении конфигурации соответствующей области просмотра. Он удаляет старые буферы и заново создает используемые внутренние буферы.

## Реализация в исходниках

- [servers/rendering/storage/render_scene_buffers.cpp](../source/servers/4760a93f74865b.html)
- [servers/rendering/storage/render_scene_buffers.h](../source/servers/e037eef348a7bf.html)
