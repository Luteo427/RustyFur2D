# TextServerFallback

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [TextServerExtension](type-TextServerExtension.md) → [TextServer](type-TextServer.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/text_server_fb/doc_classes/TextServerFallback.xml)

Резервная реализация текстового сервера Godot без поддержки BiDi и сложной текстовой компоновки.

Резервная реализация текстового сервера Godot. Эта резервная реализация быстрее, чем [TextServerAdvanced](type-TextServerAdvanced.md) для обработки большого количества текста, но она не поддерживает BiDi и сложную текстовую компоновку.
**Примечание:** Этот текстовый сервер не является частью официальных двоичных файлов Godot. Если вы хотите использовать его, скомпилируйте движок с опцией `module_text_server_fb_enabled=yes`. При сборке с [TextServerFallback](type-TextServerFallback.md) рассмотрите также отключение [TextServerAdvanced](type-TextServerAdvanced.md) с помощью `module_text_server_adv_enabled=no`, чтобы уменьшить размер двоичного файла.

## Реализация в исходниках

- [modules/text_server_fb/text_server_fb.cpp](../source/modules/0994186ae3d2cf.html)
- [modules/text_server_fb/text_server_fb.h](../source/modules/663511b664fc21.html)
