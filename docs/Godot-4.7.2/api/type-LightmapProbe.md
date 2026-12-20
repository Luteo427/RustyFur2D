# LightmapProbe

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/LightmapProbe.xml)

Представляет собой одиночный вручную размещенный зонд для динамического освещения объекта с помощью [LightmapGI](type-LightmapGI.md).

[LightmapProbe](type-LightmapProbe.md) представляет положение одного вручную размещенного зонда для динамического освещения объекта с помощью [LightmapGI](type-LightmapGI.md). Зонды карты освещения влияют на освещение узлов, производных от [GeometryInstance3D](type-GeometryInstance3D.md), у которых `GeometryInstance3D.gi_mode` установлен на `GeometryInstance3D.GI_MODE_DYNAMIC`.
Обычно зонды [LightmapGI](type-LightmapGI.md) размещаются автоматически путем установки `LightmapGI.generate_probes_subdiv` на значение, отличное от `LightmapGI.GENERATE_PROBES_DISABLED`. Создав узлы [LightmapProbe](type-LightmapProbe.md) перед запеканием карт освещения, вы можете добавить больше зондов в определенных областях для большей детализации или отключить автоматическую генерацию и вместо этого полагаться только на зонды, размещенные вручную.
**Примечание:** Узлы [LightmapProbe](type-LightmapProbe.md), размещенные после запекания карт освещения, игнорируются динамическими объектами. После создания или изменения [LightmapProbe](type-LightmapProbe.md) необходимо заново запечь карты освещения, чтобы зонды были эффективными.

core · Создание экземпляра через ClassDB доступно

## Реализация в исходниках

- [scene/3d/lightmap_probe.cpp](../source/scene/38f1681db5021a.html)
