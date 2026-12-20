# FramebufferCacheRD

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/FramebufferCacheRD.xml)

Менеджер кэша кадрового буфера для рендереров на базе устройств рендеринга.

Менеджер кэша кадрового буфера для рендереров на основе [RenderingDevice](type-RenderingDevice.md). Предоставляет способ создания кадрового буфера (framebuffer) и его повторного использования в последующих вызовах до тех пор, пока существуют используемые текстуры. Кадровые буферы будут автоматически очищаться при освобождении зависимых объектов.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-0c7a593c56420f"></a>

### `get_cache_multipass(textures: RID[], passes: RDFramebufferPass[], views: int) → RID`

[framebuffer_cache_rd.h, строка 241](../source/servers/58bd7b07f7acf4.html#f9)

Модификаторы `static`

Создает или получает кэшированный буфер кадров. `textures` перечисляет доступные текстуры. `passes` определяет подпроходы и распределение текстур. Если оставить пустым, создается один проход, а текстуры распределяются в зависимости от их флагов использования. `views` определяет количество видов, используемых при рендеринге.

## Реализация в исходниках

- [servers/rendering/renderer_rd/framebuffer_cache_rd.cpp](../source/servers/9795304d247c40.html)
- [servers/rendering/renderer_rd/framebuffer_cache_rd.h](../source/servers/58bd7b07f7acf4.html)
