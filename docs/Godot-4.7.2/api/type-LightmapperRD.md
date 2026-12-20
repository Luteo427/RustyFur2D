# LightmapperRD

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Lightmapper](type-Lightmapper.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/LightmapperRD.xml)

Встроенный модуль отображения освещения на базе графического процессора для использования с [LightmapGI](type-LightmapGI.md).

LightmapperRD (где RD означает [RenderingDevice](type-RenderingDevice.md)) — это встроенный графический процессор для создания карт освещения, используемый с [LightmapGI](type-LightmapGI.md). На большинстве выделенных графических процессоров он может создавать карты освещения намного быстрее, чем большинство процессоров. LightmapperRD использует вычислительные шейдеры для создания карт освещения, поэтому для его использования не требуется установка библиотек CUDA или OpenCL.
**Примечание:** Для работы этого графического процессора требуется поддержка бэкенда [RenderingDevice](type-RenderingDevice.md) (рендереры Forward+ и Mobile). При использовании рендерера Compatibility для создания карт освещения будет использоваться временный [RenderingDevice](type-RenderingDevice.md). Поддержка [RenderingDevice](type-RenderingDevice.md) не требуется для *рендеринга* карт освещения, которые уже были созданы ранее.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Реализация в исходниках

- [modules/lightmapper_rd/lightmapper_rd.cpp](../source/modules/bcf125f38354f3.html)
