# UniformSetCacheRD

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/UniformSetCacheRD.xml)

Единый набор менеджеров кэша для рендереров на базе устройств рендеринга.

Менеджер кэша наборов униформ для рендереров на основе [RenderingDevice](type-RenderingDevice.md). Предоставляет способ создания набора униформ и его повторного использования в последующих вызовах до тех пор, пока этот набор существует. Набор униформ будет автоматически очищен при освобождении зависимых объектов.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-2364642e9b6a43"></a>

### `get_cache(shader: RID, set: int, uniforms: RDUniform[]) → RID`

[uniform_set_cache_rd.h, строка 149](../source/servers/2725ef5d6160e1.html#f7)

Модификаторы `static`

Создает/возвращает кэшированный набор юниформ на основе предоставленных юниформ для заданного шейдера.

## Реализация в исходниках

- [servers/rendering/renderer_rd/uniform_set_cache_rd.cpp](../source/servers/be6c022c522d23.html)
- [servers/rendering/renderer_rd/uniform_set_cache_rd.h](../source/servers/2725ef5d6160e1.html)
