# RenderData

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RenderData.xml)

Абстрактный объект данных рендеринга, содержит данные кадра, относящиеся к рендерингу одного кадра области просмотра.

Абстрактный объект данных рендеринга, существующий в течение всего времени рендеринга одного видового окна. См. также [RenderDataRD](type-RenderDataRD.md), [RenderSceneData](type-RenderSceneData.md) и [RenderSceneDataRD](type-RenderSceneDataRD.md).
**Примечание:** Это внутренний объект сервера рендеринга. Не создавайте экземпляр этого класса из скрипта.

core · Создание экземпляра через ClassDB отключено

## Методы

<a id="entry-ee8dc471d1be20"></a>

### `get_camera_attributes() → RID`

Модификаторы `const`

Возвращает [RID](type-RID.md) объекта атрибутов камеры в [RenderingServer](type-RenderingServer.md), используемом для рендеринга этой области просмотра.

<a id="entry-8c29cbe816bf8f"></a>

### `get_environment() → RID`

Модификаторы `const`

Возвращает [RID](type-RID.md) объекта среды в [RenderingServer](type-RenderingServer.md), используемого для рендеринга этой области просмотра.

<a id="entry-a6cb8c0d554a79"></a>

### `get_render_scene_buffers() → RenderSceneBuffers`

Модификаторы `const`

Возвращает объект [RenderSceneBuffers](type-RenderSceneBuffers.md), управляющий буферами сцены для рендеринга этой области просмотра.

<a id="entry-8d3d723704e2c0"></a>

### `get_render_scene_data() → RenderSceneData`

Модификаторы `const`

Возвращает объект [RenderSceneData](type-RenderSceneData.md), управляющий данными сцены этих кадров.

## Реализация в исходниках

- [servers/rendering/storage/render_data.cpp](../source/servers/10c37fbc8f36ce.html)
