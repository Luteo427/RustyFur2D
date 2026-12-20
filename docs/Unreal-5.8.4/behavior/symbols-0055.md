# Записи 54001–55000

[По модулям](README.md) · [Предыдущий том](symbols-0054.md) · [Следующий том](symbols-0056.md)

<a id="sym-54001"></a>

## dnac::WriterImpl::setLODBlendShapeChannelMapping

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 545 · function

```
void dnac::WriterImpl::setLODBlendShapeChannelMapping(std::uint16_t lod,std::uint16_t index)
```

Передаёт управление dna.definition.lodBlendShapeMapping.associateLODWithIndices с аргументами lod, index. Сам вызов записан как отдельная инструкция.

AST · строки 545–547

```
546 Вызывает dna.definition.lodBlendShapeMapping.associateLODWithIndices(lod, index)
```

<a id="sym-54002"></a>

## dnac::WriterImpl::clearAnimatedMapNames

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 550 · function

```
void dnac::WriterImpl::clearAnimatedMapNames()
```

Передаёт управление dna.definition.animatedMapNames.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 550–552

```
551 Вызывает dna.definition.animatedMapNames.clear()
```

<a id="sym-54003"></a>

## dnac::WriterImpl::setAnimatedMapName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 555 · function

```
void dnac::WriterImpl::setAnimatedMapName(std::uint16_t index,const char * name)
```

Передаёт управление setAt с аргументами dna.definition.animatedMapNames, index, name. Сам вызов записан как отдельная инструкция.

AST · строки 555–557

```
556 Вызывает setAt(dna.definition.animatedMapNames, index, name)
```

<a id="sym-54004"></a>

## dnac::WriterImpl::clearAnimatedMapIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 560 · function

```
void dnac::WriterImpl::clearAnimatedMapIndices()
```

Передаёт управление dna.definition.lodAnimatedMapMapping.resetIndices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 560–562

```
561 Вызывает dna.definition.lodAnimatedMapMapping.resetIndices()
```

<a id="sym-54005"></a>

## dnac::WriterImpl::setAnimatedMapIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 565 · function

```
void dnac::WriterImpl::setAnimatedMapIndices(std::uint16_t index,const std::uint16_t * animatedMapIndices,std::uint16_t count)
```

AST · строки 565–570

```
568 Вызывает dna.definition.lodAnimatedMapMapping.clearIndices(index)
569 Вызывает dna.definition.lodAnimatedMapMapping.addIndices(index, animatedMapIndices, count)
```

<a id="sym-54006"></a>

## dnac::WriterImpl::clearLODAnimatedMapMappings

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 573 · function

```
void dnac::WriterImpl::clearLODAnimatedMapMappings()
```

Передаёт управление dna.definition.lodAnimatedMapMapping.resetLODs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 573–575

```
574 Вызывает dna.definition.lodAnimatedMapMapping.resetLODs()
```

<a id="sym-54007"></a>

## dnac::WriterImpl::setLODAnimatedMapMapping

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 578 · function

```
void dnac::WriterImpl::setLODAnimatedMapMapping(std::uint16_t lod,std::uint16_t index)
```

Передаёт управление dna.definition.lodAnimatedMapMapping.associateLODWithIndices с аргументами lod, index. Сам вызов записан как отдельная инструкция.

AST · строки 578–580

```
579 Вызывает dna.definition.lodAnimatedMapMapping.associateLODWithIndices(lod, index)
```

<a id="sym-54008"></a>

## dnac::WriterImpl::clearMeshNames

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 583 · function

```
void dnac::WriterImpl::clearMeshNames()
```

Передаёт управление dna.definition.meshNames.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 583–585

```
584 Вызывает dna.definition.meshNames.clear()
```

<a id="sym-54009"></a>

## dnac::WriterImpl::setMeshName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 588 · function

```
void dnac::WriterImpl::setMeshName(std::uint16_t index,const char * name)
```

Передаёт управление setAt с аргументами dna.definition.meshNames, index, name. Сам вызов записан как отдельная инструкция.

AST · строки 588–590

```
589 Вызывает setAt(dna.definition.meshNames, index, name)
```

<a id="sym-54010"></a>

## dnac::WriterImpl::clearMeshIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 593 · function

```
void dnac::WriterImpl::clearMeshIndices()
```

Передаёт управление dna.definition.lodMeshMapping.resetIndices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 593–595

```
594 Вызывает dna.definition.lodMeshMapping.resetIndices()
```

<a id="sym-54011"></a>

## dnac::WriterImpl::setMeshIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 598 · function

```
void dnac::WriterImpl::setMeshIndices(std::uint16_t index,const std::uint16_t * meshIndices,std::uint16_t count)
```

AST · строки 598–601

```
599 Вызывает dna.definition.lodMeshMapping.clearIndices(index)
600 Вызывает dna.definition.lodMeshMapping.addIndices(index, meshIndices, count)
```

<a id="sym-54012"></a>

## dnac::WriterImpl::clearLODMeshMappings

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 604 · function

```
void dnac::WriterImpl::clearLODMeshMappings()
```

Передаёт управление dna.definition.lodMeshMapping.resetLODs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 604–606

```
605 Вызывает dna.definition.lodMeshMapping.resetLODs()
```

<a id="sym-54013"></a>

## dnac::WriterImpl::setLODMeshMapping

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 609 · function

```
void dnac::WriterImpl::setLODMeshMapping(std::uint16_t lod,std::uint16_t index)
```

Передаёт управление dna.definition.lodMeshMapping.associateLODWithIndices с аргументами lod, index. Сам вызов записан как отдельная инструкция.

AST · строки 609–611

```
610 Вызывает dna.definition.lodMeshMapping.associateLODWithIndices(lod, index)
```

<a id="sym-54014"></a>

## dnac::WriterImpl::clearMeshBlendShapeChannelMappings

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 614 · function

```
void dnac::WriterImpl::clearMeshBlendShapeChannelMappings()
```

Передаёт управление dna.definition.meshBlendShapeChannelMapping.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 614–616

```
615 Вызывает dna.definition.meshBlendShapeChannelMapping.clear()
```

<a id="sym-54015"></a>

## dnac::WriterImpl::setMeshBlendShapeChannelMapping

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 619 · function

```
void dnac::WriterImpl::setMeshBlendShapeChannelMapping(std::uint32_t index,std::uint16_t meshIndex,std::uint16_t blendShapeChannelIndex)
```

Передаёт управление dna.definition.meshBlendShapeChannelMapping.set с аргументами index, meshIndex, blendShapeChannelIndex. Сам вызов записан как отдельная инструкция.

AST · строки 619–623

```
622 Вызывает dna.definition.meshBlendShapeChannelMapping.set(index, meshIndex, blendShapeChannelIndex)
```

<a id="sym-54016"></a>

## dnac::WriterImpl::setNeutralJointTranslations

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 626 · function

```
void dnac::WriterImpl::setNeutralJointTranslations(const Vector3 * translations,std::uint16_t count)
```

Передаёт управление dna.definition.neutralJointTranslations.assign с аргументами translations, translations + count. Сам вызов записан как отдельная инструкция.

AST · строки 626–628

```
627 Вызывает dna.definition.neutralJointTranslations.assign(translations, translations + count)
```

<a id="sym-54017"></a>

## dnac::WriterImpl::setNeutralJointRotations

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 631 · function

```
void dnac::WriterImpl::setNeutralJointRotations(const Vector3 * rotations,std::uint16_t count)
```

Передаёт управление dna.definition.neutralJointRotations.assign с аргументами rotations, rotations + count. Сам вызов записан как отдельная инструкция.

AST · строки 631–633

```
632 Вызывает dna.definition.neutralJointRotations.assign(rotations, rotations + count)
```

<a id="sym-54018"></a>

## dnac::WriterImpl::setGUIToRawInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 636 · function

```
void dnac::WriterImpl::setGUIToRawInputIndices(const std::uint16_t * inputIndices,std::uint16_t count)
```

Передаёт управление dna.behavior.controls.conditionals.inputIndices.assign с аргументами inputIndices, inputIndices + count. Сам вызов записан как отдельная инструкция.

AST · строки 636–638

```
637 Вызывает dna.behavior.controls.conditionals.inputIndices.assign(inputIndices, inputIndices + count)
```

<a id="sym-54019"></a>

## dnac::WriterImpl::setGUIToRawOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 641 · function

```
void dnac::WriterImpl::setGUIToRawOutputIndices(const std::uint16_t * outputIndices,std::uint16_t count)
```

Передаёт управление dna.behavior.controls.conditionals.outputIndices.assign с аргументами outputIndices, outputIndices + count. Сам вызов записан как отдельная инструкция.

AST · строки 641–643

```
642 Вызывает dna.behavior.controls.conditionals.outputIndices.assign(outputIndices, outputIndices + count)
```

<a id="sym-54020"></a>

## dnac::WriterImpl::setGUIToRawFromValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 646 · function

```
void dnac::WriterImpl::setGUIToRawFromValues(const float * fromValues,std::uint16_t count)
```

Передаёт управление dna.behavior.controls.conditionals.fromValues.assign с аргументами fromValues, fromValues + count. Сам вызов записан как отдельная инструкция.

AST · строки 646–648

```
647 Вызывает dna.behavior.controls.conditionals.fromValues.assign(fromValues, fromValues + count)
```

<a id="sym-54021"></a>

## dnac::WriterImpl::setGUIToRawToValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 651 · function

```
void dnac::WriterImpl::setGUIToRawToValues(const float * toValues,std::uint16_t count)
```

Передаёт управление dna.behavior.controls.conditionals.toValues.assign с аргументами toValues, toValues + count. Сам вызов записан как отдельная инструкция.

AST · строки 651–653

```
652 Вызывает dna.behavior.controls.conditionals.toValues.assign(toValues, toValues + count)
```

<a id="sym-54022"></a>

## dnac::WriterImpl::setGUIToRawSlopeValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 656 · function

```
void dnac::WriterImpl::setGUIToRawSlopeValues(const float * slopeValues,std::uint16_t count)
```

Передаёт управление dna.behavior.controls.conditionals.slopeValues.assign с аргументами slopeValues, slopeValues + count. Сам вызов записан как отдельная инструкция.

AST · строки 656–658

```
657 Вызывает dna.behavior.controls.conditionals.slopeValues.assign(slopeValues, slopeValues + count)
```

<a id="sym-54023"></a>

## dnac::WriterImpl::setGUIToRawCutValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 661 · function

```
void dnac::WriterImpl::setGUIToRawCutValues(const float * cutValues,std::uint16_t count)
```

Передаёт управление dna.behavior.controls.conditionals.cutValues.assign с аргументами cutValues, cutValues + count. Сам вызов записан как отдельная инструкция.

AST · строки 661–663

```
662 Вызывает dna.behavior.controls.conditionals.cutValues.assign(cutValues, cutValues + count)
```

<a id="sym-54024"></a>

## dnac::WriterImpl::setPSDCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 666 · function

```
void dnac::WriterImpl::setPSDCount(std::uint16_t count)
```

Выполняет присваивание dna.behavior.controls.psdCount из count. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 666–668

```
667 Записывает в dna.behavior.controls.psdCount значение count
```

<a id="sym-54025"></a>

## dnac::WriterImpl::setPSDRowIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 671 · function

```
void dnac::WriterImpl::setPSDRowIndices(const std::uint16_t * rowIndices,std::uint16_t count)
```

Передаёт управление dna.behavior.controls.psds.rows.assign с аргументами rowIndices, rowIndices + count. Сам вызов записан как отдельная инструкция.

AST · строки 671–673

```
672 Вызывает dna.behavior.controls.psds.rows.assign(rowIndices, rowIndices + count)
```

<a id="sym-54026"></a>

## dnac::WriterImpl::setPSDColumnIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 676 · function

```
void dnac::WriterImpl::setPSDColumnIndices(const std::uint16_t * columnIndices,std::uint16_t count)
```

Передаёт управление dna.behavior.controls.psds.columns.assign с аргументами columnIndices, columnIndices + count. Сам вызов записан как отдельная инструкция.

AST · строки 676–678

```
677 Вызывает dna.behavior.controls.psds.columns.assign(columnIndices, columnIndices + count)
```

<a id="sym-54027"></a>

## dnac::WriterImpl::setPSDValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 681 · function

```
void dnac::WriterImpl::setPSDValues(const float * weights,std::uint16_t count)
```

Передаёт управление dna.behavior.controls.psds.values.assign с аргументами weights, weights + count. Сам вызов записан как отдельная инструкция.

AST · строки 681–683

```
682 Вызывает dna.behavior.controls.psds.values.assign(weights, weights + count)
```

<a id="sym-54028"></a>

## dnac::WriterImpl::setJointRowCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 686 · function

```
void dnac::WriterImpl::setJointRowCount(std::uint16_t rowCount)
```

Выполняет присваивание dna.behavior.joints.rowCount из rowCount. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 686–688

```
687 Записывает в dna.behavior.joints.rowCount значение rowCount
```

<a id="sym-54029"></a>

## dnac::WriterImpl::setJointColumnCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 691 · function

```
void dnac::WriterImpl::setJointColumnCount(std::uint16_t columnCount)
```

Выполняет присваивание dna.behavior.joints.colCount из columnCount. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 691–693

```
692 Записывает в dna.behavior.joints.colCount значение columnCount
```

<a id="sym-54030"></a>

## dnac::WriterImpl::clearJointGroups

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 696 · function

```
void dnac::WriterImpl::clearJointGroups()
```

Передаёт управление dna.behavior.joints.jointGroups.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 696–698

```
697 Вызывает dna.behavior.joints.jointGroups.clear()
```

<a id="sym-54031"></a>

## dnac::WriterImpl::deleteJointGroup

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 701 · function

```
void dnac::WriterImpl::deleteJointGroup(std::uint16_t jointGroupIndex)
```

AST · строки 701–706

```
702 Если (jointGroupIndex < dna.behavior.joints.jointGroups.size())
703   Объявляет — auto it = extd::advanced(dna.behavior.joints.jointGroups.begin(), jointGroupIndex);
704   Вызывает dna.behavior.joints.jointGroups.erase(it)
```

<a id="sym-54032"></a>

## dnac::WriterImpl::setJointGroupLODs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 709 · function

```
void dnac::WriterImpl::setJointGroupLODs(std::uint16_t jointGroupIndex,const std::uint16_t * lods,std::uint16_t count)
```

AST · строки 709–714

```
712 Объявляет — auto& jointGroup = getAt(dna.behavior.joints.jointGroups, jointGroupIndex);
713 Вызывает jointGroup.lods.assign(lods, lods + count)
```

<a id="sym-54033"></a>

## dnac::WriterImpl::setJointGroupInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 717 · function

```
void dnac::WriterImpl::setJointGroupInputIndices(std::uint16_t jointGroupIndex,const std::uint16_t * inputIndices,std::uint16_t count)
```

AST · строки 717–722

```
720 Объявляет — auto& jointGroup = getAt(dna.behavior.joints.jointGroups, jointGroupIndex);
721 Вызывает jointGroup.inputIndices.assign(inputIndices, inputIndices + count)
```

<a id="sym-54034"></a>

## dnac::WriterImpl::setJointGroupOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 725 · function

```
void dnac::WriterImpl::setJointGroupOutputIndices(std::uint16_t jointGroupIndex,const std::uint16_t * outputIndices,std::uint16_t count)
```

AST · строки 725–730

```
728 Объявляет — auto& jointGroup = getAt(dna.behavior.joints.jointGroups, jointGroupIndex);
729 Вызывает jointGroup.outputIndices.assign(outputIndices, outputIndices + count)
```

<a id="sym-54035"></a>

## dnac::WriterImpl::setJointGroupValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 733 · function

```
void dnac::WriterImpl::setJointGroupValues(std::uint16_t jointGroupIndex,const float * values,std::uint32_t count)
```

AST · строки 733–738

```
736 Объявляет — auto& jointGroup = getAt(dna.behavior.joints.jointGroups, jointGroupIndex);
737 Вызывает jointGroup.values.assign(values, values + count)
```

<a id="sym-54036"></a>

## dnac::WriterImpl::setJointGroupJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 741 · function

```
void dnac::WriterImpl::setJointGroupJointIndices(std::uint16_t jointGroupIndex,const std::uint16_t * jointIndices,std::uint16_t count)
```

AST · строки 741–746

```
744 Объявляет — auto& jointGroup = getAt(dna.behavior.joints.jointGroups, jointGroupIndex);
745 Вызывает jointGroup.jointIndices.assign(jointIndices, jointIndices + count)
```

<a id="sym-54037"></a>

## dnac::WriterImpl::setBlendShapeChannelLODs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 749 · function

```
void dnac::WriterImpl::setBlendShapeChannelLODs(const std::uint16_t * lods,std::uint16_t count)
```

Передаёт управление dna.behavior.blendShapeChannels.lods.assign с аргументами lods, lods + count. Сам вызов записан как отдельная инструкция.

AST · строки 749–751

```
750 Вызывает dna.behavior.blendShapeChannels.lods.assign(lods, lods + count)
```

<a id="sym-54038"></a>

## dnac::WriterImpl::setBlendShapeChannelInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 754 · function

```
void dnac::WriterImpl::setBlendShapeChannelInputIndices(const std::uint16_t * inputIndices,std::uint16_t count)
```

Передаёт управление dna.behavior.blendShapeChannels.inputIndices.assign с аргументами inputIndices, inputIndices + count. Сам вызов записан как отдельная инструкция.

AST · строки 754–756

```
755 Вызывает dna.behavior.blendShapeChannels.inputIndices.assign(inputIndices, inputIndices + count)
```

<a id="sym-54039"></a>

## dnac::WriterImpl::setBlendShapeChannelOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 759 · function

```
void dnac::WriterImpl::setBlendShapeChannelOutputIndices(const std::uint16_t * outputIndices,std::uint16_t count)
```

Передаёт управление dna.behavior.blendShapeChannels.outputIndices.assign с аргументами outputIndices, outputIndices + count. Сам вызов записан как отдельная инструкция.

AST · строки 759–761

```
760 Вызывает dna.behavior.blendShapeChannels.outputIndices.assign(outputIndices, outputIndices + count)
```

<a id="sym-54040"></a>

## dnac::WriterImpl::setAnimatedMapLODs

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 764 · function

```
void dnac::WriterImpl::setAnimatedMapLODs(const std::uint16_t * lods,std::uint16_t count)
```

Передаёт управление dna.behavior.animatedMaps.lods.assign с аргументами lods, lods + count. Сам вызов записан как отдельная инструкция.

AST · строки 764–766

```
765 Вызывает dna.behavior.animatedMaps.lods.assign(lods, lods + count)
```

<a id="sym-54041"></a>

## dnac::WriterImpl::setAnimatedMapInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 769 · function

```
void dnac::WriterImpl::setAnimatedMapInputIndices(const std::uint16_t * inputIndices,std::uint16_t count)
```

Передаёт управление dna.behavior.animatedMaps.conditionals.inputIndices.assign с аргументами inputIndices, inputIndices + count. Сам вызов записан как отдельная инструкция.

AST · строки 769–771

```
770 Вызывает dna.behavior.animatedMaps.conditionals.inputIndices.assign(inputIndices, inputIndices + count)
```

<a id="sym-54042"></a>

## dnac::WriterImpl::setAnimatedMapOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 774 · function

```
void dnac::WriterImpl::setAnimatedMapOutputIndices(const std::uint16_t * outputIndices,std::uint16_t count)
```

Передаёт управление dna.behavior.animatedMaps.conditionals.outputIndices.assign с аргументами outputIndices, outputIndices + count. Сам вызов записан как отдельная инструкция.

AST · строки 774–776

```
775 Вызывает dna.behavior.animatedMaps.conditionals.outputIndices.assign(outputIndices, outputIndices + count)
```

<a id="sym-54043"></a>

## dnac::WriterImpl::setAnimatedMapFromValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 779 · function

```
void dnac::WriterImpl::setAnimatedMapFromValues(const float * fromValues,std::uint16_t count)
```

Передаёт управление dna.behavior.animatedMaps.conditionals.fromValues.assign с аргументами fromValues, fromValues + count. Сам вызов записан как отдельная инструкция.

AST · строки 779–781

```
780 Вызывает dna.behavior.animatedMaps.conditionals.fromValues.assign(fromValues, fromValues + count)
```

<a id="sym-54044"></a>

## dnac::WriterImpl::setAnimatedMapToValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 784 · function

```
void dnac::WriterImpl::setAnimatedMapToValues(const float * toValues,std::uint16_t count)
```

Передаёт управление dna.behavior.animatedMaps.conditionals.toValues.assign с аргументами toValues, toValues + count. Сам вызов записан как отдельная инструкция.

AST · строки 784–786

```
785 Вызывает dna.behavior.animatedMaps.conditionals.toValues.assign(toValues, toValues + count)
```

<a id="sym-54045"></a>

## dnac::WriterImpl::setAnimatedMapSlopeValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 789 · function

```
void dnac::WriterImpl::setAnimatedMapSlopeValues(const float * slopeValues,std::uint16_t count)
```

Передаёт управление dna.behavior.animatedMaps.conditionals.slopeValues.assign с аргументами slopeValues, slopeValues + count. Сам вызов записан как отдельная инструкция.

AST · строки 789–791

```
790 Вызывает dna.behavior.animatedMaps.conditionals.slopeValues.assign(slopeValues, slopeValues + count)
```

<a id="sym-54046"></a>

## dnac::WriterImpl::setAnimatedMapCutValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 794 · function

```
void dnac::WriterImpl::setAnimatedMapCutValues(const float * cutValues,std::uint16_t count)
```

Передаёт управление dna.behavior.animatedMaps.conditionals.cutValues.assign с аргументами cutValues, cutValues + count. Сам вызов записан как отдельная инструкция.

AST · строки 794–796

```
795 Вызывает dna.behavior.animatedMaps.conditionals.cutValues.assign(cutValues, cutValues + count)
```

<a id="sym-54047"></a>

## dnac::WriterImpl::clearMeshes

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 799 · function

```
void dnac::WriterImpl::clearMeshes()
```

Передаёт управление dna.geometry.meshes.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 799–801

```
800 Вызывает dna.geometry.meshes.clear()
```

<a id="sym-54048"></a>

## dnac::WriterImpl::deleteMesh

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 804 · function

```
void dnac::WriterImpl::deleteMesh(std::uint16_t meshIndex)
```

AST · строки 804–809

```
805 Если (meshIndex < dna.geometry.meshes.size())
806   Объявляет — auto it = extd::advanced(dna.geometry.meshes.begin(), meshIndex);
807   Вызывает dna.geometry.meshes.erase(it)
```

<a id="sym-54049"></a>

## dnac::WriterImpl::setVertexPositions

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 812 · function

```
void dnac::WriterImpl::setVertexPositions(std::uint16_t meshIndex,const Position * positions,std::uint32_t count)
```

AST · строки 812–815

```
813 Объявляет — auto& mesh = getAt(dna.geometry.meshes, meshIndex);
814 Вызывает mesh.positions.assign(positions, positions + count)
```

<a id="sym-54050"></a>

## dnac::WriterImpl::setVertexTextureCoordinates

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 818 · function

```
void dnac::WriterImpl::setVertexTextureCoordinates(std::uint16_t meshIndex,const TextureCoordinate * textureCoordinates,std::uint32_t count)
```

AST · строки 818–830

```
821 Объявляет — auto& mesh = getAt(dna.geometry.meshes, meshIndex);
822 Объявляет — auto& destination = mesh.textureCoordinates;
823 Вызывает destination.clear()
824 Вызывает destination.us.resize_uninitialized(count)
825 Вызывает destination.vs.resize_uninitialized(count)
826 Цикл — for (std::size_t i = 0ul; i < count; ++i)
827   Записывает в destination.us[i] значение textureCoordinates[i].u
828   Записывает в destination.vs[i] значение textureCoordinates[i].v
```

<a id="sym-54051"></a>

## dnac::WriterImpl::setVertexNormals

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 833 · function

```
void dnac::WriterImpl::setVertexNormals(std::uint16_t meshIndex,const Normal * normals,std::uint32_t count)
```

AST · строки 833–836

```
834 Объявляет — auto& mesh = getAt(dna.geometry.meshes, meshIndex);
835 Вызывает mesh.normals.assign(normals, normals + count)
```

<a id="sym-54052"></a>

## dnac::WriterImpl::setVertexLayouts

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 839 · function

```
void dnac::WriterImpl::setVertexLayouts(std::uint16_t meshIndex,const VertexLayout * layouts,std::uint32_t count)
```

AST · строки 839–851

```
840 Объявляет — auto& mesh = getAt(dna.geometry.meshes, meshIndex);
841 Объявляет — auto& destination = mesh.layouts;
842 Вызывает destination.clear()
843 Вызывает destination.positions.resize_uninitialized(count)
844 Вызывает destination.textureCoordinates.resize_uninitialized(count)
845 Вызывает destination.normals.resize_uninitialized(count)
846 Цикл — for (std::size_t i = 0ul; i < count; ++i)
847   Записывает в destination.positions[i] значение layouts[i].position
848   Записывает в destination.textureCoordinates[i] значение layouts[i].textureCoordinate
849   Записывает в destination.normals[i] значение layouts[i].normal
```

<a id="sym-54053"></a>

## dnac::WriterImpl::clearFaceVertexLayoutIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 854 · function

```
void dnac::WriterImpl::clearFaceVertexLayoutIndices(std::uint16_t meshIndex)
```

AST · строки 854–858

```
855 Если (meshIndex < dna.geometry.meshes.size())
856   Вызывает dna.geometry.meshes[meshIndex].faces.clear()
```

<a id="sym-54054"></a>

## dnac::WriterImpl::setFaceVertexLayoutIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 861 · function

```
void dnac::WriterImpl::setFaceVertexLayoutIndices(std::uint16_t meshIndex,std::uint32_t faceIndex,const std::uint32_t * layoutIndices,std::uint32_t count)
```

AST · строки 861–868

```
865 Объявляет — auto& mesh = getAt(dna.geometry.meshes, meshIndex);
866 Объявляет — auto& face = getAt(mesh.faces, faceIndex);
867 Вызывает face.layoutIndices.assign(layoutIndices, layoutIndices + count)
```

<a id="sym-54055"></a>

## dnac::WriterImpl::setMaximumInfluencePerVertex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 871 · function

```
void dnac::WriterImpl::setMaximumInfluencePerVertex(std::uint16_t meshIndex,std::uint16_t maxInfluenceCount)
```

AST · строки 871–874

```
872 Объявляет — auto& mesh = getAt(dna.geometry.meshes, meshIndex);
873 Записывает в mesh.maximumInfluencePerVertex значение maxInfluenceCount
```

<a id="sym-54056"></a>

## dnac::WriterImpl::clearSkinWeights

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 877 · function

```
void dnac::WriterImpl::clearSkinWeights(std::uint16_t meshIndex)
```

AST · строки 877–881

```
878 Если (meshIndex < dna.geometry.meshes.size())
879   Вызывает dna.geometry.meshes[meshIndex].skinWeights.clear()
```

<a id="sym-54057"></a>

## dnac::WriterImpl::setSkinWeightsValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 884 · function

```
void dnac::WriterImpl::setSkinWeightsValues(std::uint16_t meshIndex,std::uint32_t vertexIndex,const float * weights,std::uint16_t count)
```

AST · строки 884–891

```
888 Объявляет — auto& mesh = getAt(dna.geometry.meshes, meshIndex);
889 Объявляет — auto& vertexSkinWeights = getAt(mesh.skinWeights, vertexIndex);
890 Вызывает vertexSkinWeights.weights.assign(weights, weights + count)
```

<a id="sym-54058"></a>

## dnac::WriterImpl::setSkinWeightsJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 894 · function

```
void dnac::WriterImpl::setSkinWeightsJointIndices(std::uint16_t meshIndex,std::uint32_t vertexIndex,const std::uint16_t * jointIndices,std::uint16_t count)
```

AST · строки 894–901

```
898 Объявляет — auto& mesh = getAt(dna.geometry.meshes, meshIndex);
899 Объявляет — auto& vertexSkinWeights = getAt(mesh.skinWeights, vertexIndex);
900 Вызывает vertexSkinWeights.jointIndices.assign(jointIndices, jointIndices + count)
```

<a id="sym-54059"></a>

## dnac::WriterImpl::clearBlendShapeTargets

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 904 · function

```
void dnac::WriterImpl::clearBlendShapeTargets(std::uint16_t meshIndex)
```

AST · строки 904–908

```
905 Если (meshIndex < dna.geometry.meshes.size())
906   Вызывает dna.geometry.meshes[meshIndex].blendShapeTargets.clear()
```

<a id="sym-54060"></a>

## dnac::WriterImpl::setBlendShapeChannelIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 911 · function

```
void dnac::WriterImpl::setBlendShapeChannelIndex(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,std::uint16_t blendShapeChannelIndex)
```

AST · строки 911–917

```
914 Объявляет — auto& mesh = getAt(dna.geometry.meshes, meshIndex);
915 Объявляет — auto& blendShapeTarget = getAt(mesh.blendShapeTargets, blendShapeTargetIndex);
916 Записывает в blendShapeTarget.blendShapeChannelIndex значение blendShapeChannelIndex
```

<a id="sym-54061"></a>

## dnac::WriterImpl::setBlendShapeTargetDeltas

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 920 · function

```
void dnac::WriterImpl::setBlendShapeTargetDeltas(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,const Delta * deltas,std::uint32_t count)
```

AST · строки 920–927

```
924 Объявляет — auto& mesh = getAt(dna.geometry.meshes, meshIndex);
925 Объявляет — auto& blendShapeTarget = getAt(mesh.blendShapeTargets, blendShapeTargetIndex);
926 Вызывает blendShapeTarget.deltas.assign(deltas, deltas + count)
```

<a id="sym-54062"></a>

## dnac::WriterImpl::setBlendShapeTargetVertexIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 930 · function

```
void dnac::WriterImpl::setBlendShapeTargetVertexIndices(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,const std::uint32_t * vertexIndices,std::uint32_t count)
```

AST · строки 930–937

```
934 Объявляет — auto& mesh = getAt(dna.geometry.meshes, meshIndex);
935 Объявляет — auto& blendShapeTarget = getAt(mesh.blendShapeTargets, blendShapeTargetIndex);
936 Вызывает blendShapeTarget.vertexIndices.assign(vertexIndices, vertexIndices + count)
```

<a id="sym-54063"></a>

## dnac::WriterImpl::clearMLControlNames

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 940 · function

```
void dnac::WriterImpl::clearMLControlNames()
```

Передаёт управление dna.machineLearnedBehavior.mlControlNames.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 940–942

```
941 Вызывает dna.machineLearnedBehavior.mlControlNames.clear()
```

<a id="sym-54064"></a>

## dnac::WriterImpl::setMLControlName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 945 · function

```
void dnac::WriterImpl::setMLControlName(std::uint16_t index,const char * name)
```

Передаёт управление setAt с аргументами dna.machineLearnedBehavior.mlControlNames, index, name. Сам вызов записан как отдельная инструкция.

AST · строки 945–947

```
946 Вызывает setAt(dna.machineLearnedBehavior.mlControlNames, index, name)
```

<a id="sym-54065"></a>

## dnac::WriterImpl::clearNeuralNetworks

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 950 · function

```
void dnac::WriterImpl::clearNeuralNetworks()
```

Передаёт управление dna.machineLearnedBehavior.neuralNetworks.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 950–952

```
951 Вызывает dna.machineLearnedBehavior.neuralNetworks.clear()
```

<a id="sym-54066"></a>

## dnac::WriterImpl::clearNeuralNetworkIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 955 · function

```
void dnac::WriterImpl::clearNeuralNetworkIndices()
```

Передаёт управление dna.machineLearnedBehavior.lodNeuralNetworkMapping.resetIndices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 955–957

```
956 Вызывает dna.machineLearnedBehavior.lodNeuralNetworkMapping.resetIndices()
```

<a id="sym-54067"></a>

## dnac::WriterImpl::setNeuralNetworkIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 960 · function

```
void dnac::WriterImpl::setNeuralNetworkIndices(std::uint16_t index,const std::uint16_t * netIndices,std::uint16_t count)
```

AST · строки 960–965

```
963 Вызывает dna.machineLearnedBehavior.lodNeuralNetworkMapping.clearIndices(index)
964 Вызывает dna.machineLearnedBehavior.lodNeuralNetworkMapping.addIndices(index, netIndices, count)
```

<a id="sym-54068"></a>

## dnac::WriterImpl::clearLODNeuralNetworkMappings

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 968 · function

```
void dnac::WriterImpl::clearLODNeuralNetworkMappings()
```

Передаёт управление dna.machineLearnedBehavior.lodNeuralNetworkMapping.resetLODs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 968–970

```
969 Вызывает dna.machineLearnedBehavior.lodNeuralNetworkMapping.resetLODs()
```

<a id="sym-54069"></a>

## dnac::WriterImpl::setLODNeuralNetworkMapping

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 973 · function

```
void dnac::WriterImpl::setLODNeuralNetworkMapping(std::uint16_t lod,std::uint16_t index)
```

Передаёт управление dna.machineLearnedBehavior.lodNeuralNetworkMapping.associateLODWithIndices с аргументами lod, index. Сам вызов записан как отдельная инструкция.

AST · строки 973–975

```
974 Вызывает dna.machineLearnedBehavior.lodNeuralNetworkMapping.associateLODWithIndices(lod, index)
```

<a id="sym-54070"></a>

## dnac::WriterImpl::clearMeshRegionNames

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 978 · function

```
void dnac::WriterImpl::clearMeshRegionNames()
```

Передаёт управление dna.machineLearnedBehavior.neuralNetworkToMeshRegion.regionNames.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 978–980

```
979 Вызывает dna.machineLearnedBehavior.neuralNetworkToMeshRegion.regionNames.clear()
```

<a id="sym-54071"></a>

## dnac::WriterImpl::clearMeshRegionNames

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 983 · function

```
void dnac::WriterImpl::clearMeshRegionNames(std::uint16_t meshIndex)
```

AST · строки 983–987

```
984 Если (meshIndex < dna.machineLearnedBehavior.neuralNetworkToMeshRegion.regionNames.size())
985   Вызывает dna.machineLearnedBehavior.neuralNetworkToMeshRegion.regionNames[meshIndex].clear()
```

<a id="sym-54072"></a>

## dnac::WriterImpl::setMeshRegionName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 990 · function

```
void dnac::WriterImpl::setMeshRegionName(std::uint16_t meshIndex,std::uint16_t regionIndex,const char * name)
```

AST · строки 990–993

```
991 Объявляет — auto& meshRegionNames = getAt(dna.machineLearnedBehavior.neuralNetworkToMeshRegion.regionNames, meshIndex);
992 Вызывает setAt(meshRegionNames, regionIndex, name)
```

<a id="sym-54073"></a>

## dnac::WriterImpl::clearNeuralNetworkIndicesPerMeshRegion

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 996 · function

```
void dnac::WriterImpl::clearNeuralNetworkIndicesPerMeshRegion()
```

Передаёт управление dna.machineLearnedBehavior.neuralNetworkToMeshRegion.indices.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 996–998

```
997 Вызывает dna.machineLearnedBehavior.neuralNetworkToMeshRegion.indices.clear()
```

<a id="sym-54074"></a>

## dnac::WriterImpl::setNeuralNetworkIndicesForMeshRegion

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1001 · function

```
void dnac::WriterImpl::setNeuralNetworkIndicesForMeshRegion(std::uint16_t meshIndex,std::uint16_t regionIndex,const std::uint16_t * netIndices,std::uint16_t count)
```

AST · строки 1001–1008

```
1005 Объявляет — auto& neuralNetworkToMeshRegionIndices = getAt(dna.machineLearnedBehavior.neuralNetworkToMeshRegion.indices, meshIndex);
1006 Объявляет — auto& region = getAt(neuralNetworkToMeshRegionIndices, regionIndex);
1007 Вызывает region.assign(netIndices, netIndices + count)
```

<a id="sym-54075"></a>

## dnac::WriterImpl::deleteNeuralNetwork

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1011 · function

```
void dnac::WriterImpl::deleteNeuralNetwork(std::uint16_t netIndex)
```

AST · строки 1011–1016

```
1012 Если (netIndex < dna.machineLearnedBehavior.neuralNetworks.size())
1013   Объявляет — auto it = extd::advanced(dna.machineLearnedBehavior.neuralNetworks.begin(), netIndex);
1014   Вызывает dna.machineLearnedBehavior.neuralNetworks.erase(it)
```

<a id="sym-54076"></a>

## dnac::WriterImpl::setNeuralNetworkInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1019 · function

```
void dnac::WriterImpl::setNeuralNetworkInputIndices(std::uint16_t netIndex,const std::uint16_t * inputIndices,std::uint16_t count)
```

AST · строки 1019–1024

```
1022 Объявляет — auto& neuralNet = getAt(dna.machineLearnedBehavior.neuralNetworks, netIndex);
1023 Вызывает neuralNet.inputIndices.assign(inputIndices, inputIndices + count)
```

<a id="sym-54077"></a>

## dnac::WriterImpl::setNeuralNetworkOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1027 · function

```
void dnac::WriterImpl::setNeuralNetworkOutputIndices(std::uint16_t netIndex,const std::uint16_t * outputIndices,std::uint16_t count)
```

AST · строки 1027–1032

```
1030 Объявляет — auto& neuralNet = getAt(dna.machineLearnedBehavior.neuralNetworks, netIndex);
1031 Вызывает neuralNet.outputIndices.assign(outputIndices, outputIndices + count)
```

<a id="sym-54078"></a>

## dnac::WriterImpl::clearNeuralNetworkLayers

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1035 · function

```
void dnac::WriterImpl::clearNeuralNetworkLayers(std::uint16_t netIndex)
```

AST · строки 1035–1038

```
1036 Объявляет — auto& neuralNet = getAt(dna.machineLearnedBehavior.neuralNetworks, netIndex);
1037 Вызывает neuralNet.layers.clear()
```

<a id="sym-54079"></a>

## dnac::WriterImpl::setNeuralNetworkLayerActivationFunction

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1041 · function

```
void dnac::WriterImpl::setNeuralNetworkLayerActivationFunction(std::uint16_t netIndex,std::uint16_t layerIndex,ActivationFunction function)
```

AST · строки 1041–1047

```
1044 Объявляет — auto& neuralNet = getAt(dna.machineLearnedBehavior.neuralNetworks, netIndex);
1045 Объявляет — auto& layer = getAt(neuralNet.layers, layerIndex);
1046 Записывает в layer.activationFunction.functionId значение static_cast<std::uint16_t>(function)
```

<a id="sym-54080"></a>

## dnac::WriterImpl::setNeuralNetworkLayerActivationFunctionParameters

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1050 · function

```
void dnac::WriterImpl::setNeuralNetworkLayerActivationFunctionParameters(std::uint16_t netIndex,std::uint16_t layerIndex,const float * activationFunctionParameters,std::uint16_t count)
```

AST · строки 1050–1057

```
1054 Объявляет — auto& neuralNet = getAt(dna.machineLearnedBehavior.neuralNetworks, netIndex);
1055 Объявляет — auto& layer = getAt(neuralNet.layers, layerIndex);
1056 Вызывает layer.activationFunction.parameters.assign(activationFunctionParameters, activationFunctionParameters + count)
```

<a id="sym-54081"></a>

## dnac::WriterImpl::setNeuralNetworkLayerBiases

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1060 · function

```
void dnac::WriterImpl::setNeuralNetworkLayerBiases(std::uint16_t netIndex,std::uint16_t layerIndex,const float * biases,std::uint32_t count)
```

AST · строки 1060–1067

```
1064 Объявляет — auto& neuralNet = getAt(dna.machineLearnedBehavior.neuralNetworks, netIndex);
1065 Объявляет — auto& layer = getAt(neuralNet.layers, layerIndex);
1066 Вызывает layer.biases.assign(biases, biases + count)
```

<a id="sym-54082"></a>

## dnac::WriterImpl::setNeuralNetworkLayerWeights

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1070 · function

```
void dnac::WriterImpl::setNeuralNetworkLayerWeights(std::uint16_t netIndex,std::uint16_t layerIndex,const float * weights,std::uint32_t count)
```

AST · строки 1070–1077

```
1074 Объявляет — auto& neuralNet = getAt(dna.machineLearnedBehavior.neuralNetworks, netIndex);
1075 Объявляет — auto& layer = getAt(neuralNet.layers, layerIndex);
1076 Вызывает layer.weights.assign(weights, weights + count)
```

<a id="sym-54083"></a>

## dnac::WriterImpl::clearRBFPoses

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1080 · function

```
void dnac::WriterImpl::clearRBFPoses()
```

AST · строки 1080–1083

```
1081 Вызывает dna.rbfBehavior.poses.clear()
1082 Вызывает dna.rbfBehaviorExt.poses.clear()
```

<a id="sym-54084"></a>

## dnac::WriterImpl::setRBFPoseName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1086 · function

```
void dnac::WriterImpl::setRBFPoseName(std::uint16_t poseIndex,const char * name)
```

AST · строки 1086–1089

```
1087 Объявляет — auto& pose = getAt(dna.rbfBehavior.poses, poseIndex);
1088 Записывает в pose.name значение name
```

<a id="sym-54085"></a>

## dnac::WriterImpl::setRBFPoseScale

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1092 · function

```
void dnac::WriterImpl::setRBFPoseScale(std::uint16_t poseIndex,float scale)
```

AST · строки 1092–1095

```
1093 Объявляет — auto& pose = getAt(dna.rbfBehavior.poses, poseIndex);
1094 Записывает в pose.scale значение scale
```

<a id="sym-54086"></a>

## dnac::WriterImpl::clearRBFPoseControlNames

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1098 · function

```
void dnac::WriterImpl::clearRBFPoseControlNames()
```

Передаёт управление dna.rbfBehaviorExt.poseControlNames.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1098–1100

```
1099 Вызывает dna.rbfBehaviorExt.poseControlNames.clear()
```

<a id="sym-54087"></a>

## dnac::WriterImpl::setRBFPoseControlName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1103 · function

```
void dnac::WriterImpl::setRBFPoseControlName(std::uint16_t poseControlIndex,const char * name)
```

Передаёт управление setAt с аргументами dna.rbfBehaviorExt.poseControlNames, poseControlIndex, name. Сам вызов записан как отдельная инструкция.

AST · строки 1103–1105

```
1104 Вызывает setAt(dna.rbfBehaviorExt.poseControlNames, poseControlIndex, name)
```

<a id="sym-54088"></a>

## dnac::WriterImpl::setRBFPoseInputControlIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1108 · function

```
void dnac::WriterImpl::setRBFPoseInputControlIndices(std::uint16_t poseIndex,const std::uint16_t * controlIndices,std::uint16_t controlIndexCount)
```

AST · строки 1108–1113

```
1111 Объявляет — auto& pose = getAt(dna.rbfBehaviorExt.poses, poseIndex);
1112 Вызывает pose.inputControlIndices.assign(controlIndices, controlIndices + controlIndexCount)
```

<a id="sym-54089"></a>

## dnac::WriterImpl::setRBFPoseOutputControlIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1116 · function

```
void dnac::WriterImpl::setRBFPoseOutputControlIndices(std::uint16_t poseIndex,const std::uint16_t * controlIndices,std::uint16_t controlIndexCount)
```

AST · строки 1116–1121

```
1119 Объявляет — auto& pose = getAt(dna.rbfBehaviorExt.poses, poseIndex);
1120 Вызывает pose.outputControlIndices.assign(controlIndices, controlIndices + controlIndexCount)
```

<a id="sym-54090"></a>

## dnac::WriterImpl::setRBFPoseOutputControlWeights

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1124 · function

```
void dnac::WriterImpl::setRBFPoseOutputControlWeights(std::uint16_t poseIndex,const float * controlWeights,std::uint16_t controlWeightCount)
```

AST · строки 1124–1129

```
1127 Объявляет — auto& pose = getAt(dna.rbfBehaviorExt.poses, poseIndex);
1128 Вызывает pose.outputControlWeights.assign(controlWeights, controlWeights + controlWeightCount)
```

<a id="sym-54091"></a>

## dnac::WriterImpl::clearRBFSolvers

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1132 · function

```
void dnac::WriterImpl::clearRBFSolvers()
```

Передаёт управление dna.rbfBehavior.solvers.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1132–1134

```
1133 Вызывает dna.rbfBehavior.solvers.clear()
```

<a id="sym-54092"></a>

## dnac::WriterImpl::clearRBFSolverIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1137 · function

```
void dnac::WriterImpl::clearRBFSolverIndices()
```

Передаёт управление dna.rbfBehavior.lodSolverMapping.resetIndices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1137–1139

```
1138 Вызывает dna.rbfBehavior.lodSolverMapping.resetIndices()
```

<a id="sym-54093"></a>

## dnac::WriterImpl::setRBFSolverIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1142 · function

```
void dnac::WriterImpl::setRBFSolverIndices(std::uint16_t index,const std::uint16_t * solverIndices,std::uint16_t count)
```

AST · строки 1142–1147

```
1145 Вызывает dna.rbfBehavior.lodSolverMapping.clearIndices(index)
1146 Вызывает dna.rbfBehavior.lodSolverMapping.addIndices(index, solverIndices, count)
```

<a id="sym-54094"></a>

## dnac::WriterImpl::clearLODRBFSolverMappings

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1150 · function

```
void dnac::WriterImpl::clearLODRBFSolverMappings()
```

Передаёт управление dna.rbfBehavior.lodSolverMapping.resetLODs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1150–1152

```
1151 Вызывает dna.rbfBehavior.lodSolverMapping.resetLODs()
```

<a id="sym-54095"></a>

## dnac::WriterImpl::setLODRBFSolverMapping

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1155 · function

```
void dnac::WriterImpl::setLODRBFSolverMapping(std::uint16_t lod,std::uint16_t index)
```

Передаёт управление dna.rbfBehavior.lodSolverMapping.associateLODWithIndices с аргументами lod, index. Сам вызов записан как отдельная инструкция.

AST · строки 1155–1157

```
1156 Вызывает dna.rbfBehavior.lodSolverMapping.associateLODWithIndices(lod, index)
```

<a id="sym-54096"></a>

## dnac::WriterImpl::setRBFSolverName

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1160 · function

```
void dnac::WriterImpl::setRBFSolverName(std::uint16_t solverIndex,const char * name)
```

AST · строки 1160–1163

```
1161 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1162 Записывает в solver.name значение name
```

<a id="sym-54097"></a>

## dnac::WriterImpl::setRBFSolverRawControlIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1166 · function

```
void dnac::WriterImpl::setRBFSolverRawControlIndices(std::uint16_t solverIndex,const std::uint16_t * rawControlIndices,std::uint16_t count)
```

AST · строки 1166–1171

```
1169 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1170 Вызывает solver.rawControlIndices.assign(rawControlIndices, rawControlIndices + count)
```

<a id="sym-54098"></a>

## dnac::WriterImpl::setRBFSolverPoseIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1174 · function

```
void dnac::WriterImpl::setRBFSolverPoseIndices(std::uint16_t solverIndex,const std::uint16_t * poseIndices,std::uint16_t count)
```

AST · строки 1174–1179

```
1177 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1178 Вызывает solver.poseIndices.assign(poseIndices, poseIndices + count)
```

<a id="sym-54099"></a>

## dnac::WriterImpl::setRBFSolverRawControlValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1182 · function

```
void dnac::WriterImpl::setRBFSolverRawControlValues(std::uint16_t solverIndex,const float * values,std::uint16_t count)
```

AST · строки 1182–1187

```
1185 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1186 Вызывает solver.rawControlValues.assign(values, values + count)
```

<a id="sym-54100"></a>

## dnac::WriterImpl::setRBFSolverType

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1190 · function

```
void dnac::WriterImpl::setRBFSolverType(std::uint16_t solverIndex,RBFSolverType type)
```

AST · строки 1190–1193

```
1191 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1192 Записывает в solver.solverType значение static_cast<std::uint16_t>(type)
```

<a id="sym-54101"></a>

## dnac::WriterImpl::setRBFSolverRadius

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1196 · function

```
void dnac::WriterImpl::setRBFSolverRadius(std::uint16_t solverIndex,float radius)
```

AST · строки 1196–1199

```
1197 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1198 Записывает в solver.radius значение radius
```

<a id="sym-54102"></a>

## dnac::WriterImpl::setRBFSolverAutomaticRadius

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1202 · function

```
void dnac::WriterImpl::setRBFSolverAutomaticRadius(std::uint16_t solverIndex,AutomaticRadius automaticRadius)
```

AST · строки 1202–1205

```
1203 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1204 Записывает в solver.automaticRadius значение static_cast<std::uint16_t>(automaticRadius)
```

<a id="sym-54103"></a>

## dnac::WriterImpl::setRBFSolverWeightThreshold

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1208 · function

```
void dnac::WriterImpl::setRBFSolverWeightThreshold(std::uint16_t solverIndex,float weightThreshold)
```

AST · строки 1208–1211

```
1209 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1210 Записывает в solver.weightThreshold значение weightThreshold
```

<a id="sym-54104"></a>

## dnac::WriterImpl::setRBFSolverDistanceMethod

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1214 · function

```
void dnac::WriterImpl::setRBFSolverDistanceMethod(std::uint16_t solverIndex,RBFDistanceMethod distanceMethod)
```

AST · строки 1214–1217

```
1215 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1216 Записывает в solver.distanceMethod значение static_cast<std::uint16_t>(distanceMethod)
```

<a id="sym-54105"></a>

## dnac::WriterImpl::setRBFSolverNormalizeMethod

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1220 · function

```
void dnac::WriterImpl::setRBFSolverNormalizeMethod(std::uint16_t solverIndex,RBFNormalizeMethod normalizeMethod)
```

AST · строки 1220–1223

```
1221 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1222 Записывает в solver.normalizeMethod значение static_cast<std::uint16_t>(normalizeMethod)
```

<a id="sym-54106"></a>

## dnac::WriterImpl::setRBFSolverFunctionType

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1226 · function

```
void dnac::WriterImpl::setRBFSolverFunctionType(std::uint16_t solverIndex,RBFFunctionType functionType)
```

AST · строки 1226–1229

```
1227 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1228 Записывает в solver.functionType значение static_cast<std::uint16_t>(functionType)
```

<a id="sym-54107"></a>

## dnac::WriterImpl::setRBFSolverTwistAxis

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1232 · function

```
void dnac::WriterImpl::setRBFSolverTwistAxis(std::uint16_t solverIndex,TwistAxis twistAxis)
```

AST · строки 1232–1235

```
1233 Объявляет — auto& solver = getAt(dna.rbfBehavior.solvers, solverIndex);
1234 Записывает в solver.twistAxis значение static_cast<std::uint16_t>(twistAxis)
```

<a id="sym-54108"></a>

## dnac::WriterImpl::clearJointRepresentations

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1238 · function

```
void dnac::WriterImpl::clearJointRepresentations()
```

Передаёт управление dna.jointBehaviorMetadata.jointRepresentations.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1238–1240

```
1239 Вызывает dna.jointBehaviorMetadata.jointRepresentations.clear()
```

<a id="sym-54109"></a>

## dnac::WriterImpl::setJointTranslationRepresentation

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1243 · function

```
void dnac::WriterImpl::setJointTranslationRepresentation(std::uint16_t jointIndex,TranslationRepresentation representation)
```

AST · строки 1243–1247

```
1245 Объявляет — auto& jointRepresentation = getAt(dna.jointBehaviorMetadata.jointRepresentations, jointIndex);
1246 Записывает в jointRepresentation.translation значение static_cast<std::uint16_t>(representation)
```

<a id="sym-54110"></a>

## dnac::WriterImpl::setJointRotationRepresentation

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1250 · function

```
void dnac::WriterImpl::setJointRotationRepresentation(std::uint16_t jointIndex,RotationRepresentation representation)
```

AST · строки 1250–1254

```
1252 Объявляет — auto& jointRepresentation = getAt(dna.jointBehaviorMetadata.jointRepresentations, jointIndex);
1253 Записывает в jointRepresentation.rotation значение static_cast<std::uint16_t>(representation)
```

<a id="sym-54111"></a>

## dnac::WriterImpl::setJointScaleRepresentation

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1257 · function

```
void dnac::WriterImpl::setJointScaleRepresentation(std::uint16_t jointIndex,ScaleRepresentation representation)
```

AST · строки 1257–1260

```
1258 Объявляет — auto& jointRepresentation = getAt(dna.jointBehaviorMetadata.jointRepresentations, jointIndex);
1259 Записывает в jointRepresentation.scale значение static_cast<std::uint16_t>(representation)
```

<a id="sym-54112"></a>

## dnac::WriterImpl::clearTwists

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1263 · function

```
void dnac::WriterImpl::clearTwists()
```

Передаёт управление dna.twistSwingBehavior.twists.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1263–1265

```
1264 Вызывает dna.twistSwingBehavior.twists.clear()
```

<a id="sym-54113"></a>

## dnac::WriterImpl::deleteTwist

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1268 · function

```
void dnac::WriterImpl::deleteTwist(std::uint16_t twistIndex)
```

AST · строки 1268–1273

```
1269 Если (twistIndex < dna.twistSwingBehavior.twists.size())
1270   Объявляет — auto it = extd::advanced(dna.twistSwingBehavior.twists.begin(), twistIndex);
1271   Вызывает dna.twistSwingBehavior.twists.erase(it)
```

<a id="sym-54114"></a>

## dnac::WriterImpl::setTwistSetupTwistAxis

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1276 · function

```
void dnac::WriterImpl::setTwistSetupTwistAxis(std::uint16_t twistIndex,TwistAxis twistAxis)
```

AST · строки 1276–1279

```
1277 Объявляет — auto& twist = getAt(dna.twistSwingBehavior.twists, twistIndex);
1278 Записывает в twist.twistAxis значение static_cast<std::uint16_t>(twistAxis)
```

<a id="sym-54115"></a>

## dnac::WriterImpl::setTwistInputControlIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1282 · function

```
void dnac::WriterImpl::setTwistInputControlIndices(std::uint16_t twistIndex,const std::uint16_t * controlIndices,std::uint16_t controlIndexCount)
```

AST · строки 1282–1287

```
1285 Объявляет — auto& twist = getAt(dna.twistSwingBehavior.twists, twistIndex);
1286 Вызывает twist.twistInputControlIndices.assign(controlIndices, controlIndices + controlIndexCount)
```

<a id="sym-54116"></a>

## dnac::WriterImpl::setTwistOutputJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1290 · function

```
void dnac::WriterImpl::setTwistOutputJointIndices(std::uint16_t twistIndex,const std::uint16_t * jointIndices,std::uint16_t jointIndexCount)
```

AST · строки 1290–1295

```
1293 Объявляет — auto& twist = getAt(dna.twistSwingBehavior.twists, twistIndex);
1294 Вызывает twist.twistOutputJointIndices.assign(jointIndices, jointIndices + jointIndexCount)
```

<a id="sym-54117"></a>

## dnac::WriterImpl::setTwistBlendWeights

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1298 · function

```
void dnac::WriterImpl::setTwistBlendWeights(std::uint16_t twistIndex,const float * blendWeights,std::uint16_t blendWeightCount)
```

AST · строки 1298–1303

```
1301 Объявляет — auto& twist = getAt(dna.twistSwingBehavior.twists, twistIndex);
1302 Вызывает twist.twistBlendWeights.assign(blendWeights, blendWeights + blendWeightCount)
```

<a id="sym-54118"></a>

## dnac::WriterImpl::clearSwings

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1306 · function

```
void dnac::WriterImpl::clearSwings()
```

Передаёт управление dna.twistSwingBehavior.swings.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1306–1308

```
1307 Вызывает dna.twistSwingBehavior.swings.clear()
```

<a id="sym-54119"></a>

## dnac::WriterImpl::deleteSwing

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1311 · function

```
void dnac::WriterImpl::deleteSwing(std::uint16_t swingIndex)
```

AST · строки 1311–1316

```
1312 Если (swingIndex < dna.twistSwingBehavior.swings.size())
1313   Объявляет — auto it = extd::advanced(dna.twistSwingBehavior.swings.begin(), swingIndex);
1314   Вызывает dna.twistSwingBehavior.swings.erase(it)
```

<a id="sym-54120"></a>

## dnac::WriterImpl::setSwingSetupTwistAxis

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1319 · function

```
void dnac::WriterImpl::setSwingSetupTwistAxis(std::uint16_t swingIndex,TwistAxis twistAxis)
```

AST · строки 1319–1322

```
1320 Объявляет — auto& swing = getAt(dna.twistSwingBehavior.swings, swingIndex);
1321 Записывает в swing.twistAxis значение static_cast<std::uint16_t>(twistAxis)
```

<a id="sym-54121"></a>

## dnac::WriterImpl::setSwingInputControlIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1325 · function

```
void dnac::WriterImpl::setSwingInputControlIndices(std::uint16_t swingIndex,const std::uint16_t * controlIndices,std::uint16_t controlIndexCount)
```

AST · строки 1325–1330

```
1328 Объявляет — auto& swing = getAt(dna.twistSwingBehavior.swings, swingIndex);
1329 Вызывает swing.swingInputControlIndices.assign(controlIndices, controlIndices + controlIndexCount)
```

<a id="sym-54122"></a>

## dnac::WriterImpl::setSwingOutputJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1333 · function

```
void dnac::WriterImpl::setSwingOutputJointIndices(std::uint16_t swingIndex,const std::uint16_t * jointIndices,std::uint16_t jointIndexCount)
```

AST · строки 1333–1338

```
1336 Объявляет — auto& swing = getAt(dna.twistSwingBehavior.swings, swingIndex);
1337 Вызывает swing.swingOutputJointIndices.assign(jointIndices, jointIndices + jointIndexCount)
```

<a id="sym-54123"></a>

## dnac::WriterImpl::setSwingBlendWeights

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1341 · function

```
void dnac::WriterImpl::setSwingBlendWeights(std::uint16_t swingIndex,const float * blendWeights,std::uint16_t blendWeightCount)
```

AST · строки 1341–1346

```
1344 Объявляет — auto& swing = getAt(dna.twistSwingBehavior.swings, swingIndex);
1345 Вызывает swing.swingBlendWeights.assign(blendWeights, blendWeights + blendWeightCount)
```

<a id="sym-54124"></a>

## dnac::WriterImpl::clearMLExtData

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1349 · function

```
void dnac::WriterImpl::clearMLExtData()
```

AST · строки 1349–1355

```
1350 Вызывает dna.machineLearnedBehaviorExt.mlbTypeData.clear()
1351 Вызывает dna.machineLearnedBehaviorExt.mlbJoints.parameterKeys.clear()
1352 Вызывает dna.machineLearnedBehaviorExt.mlbJoints.parameterValues.clear()
1353 Вызывает dna.machineLearnedBehaviorExt.mlbJoints.inputIndices.clear()
1354 Вызывает dna.machineLearnedBehaviorExt.mlbJoints.outputIndices.clear()
```

<a id="sym-54125"></a>

## dnac::WriterImpl::clearMLOperationSets

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1358 · function

```
void dnac::WriterImpl::clearMLOperationSets(std::uint16_t mlTypeIndex)
```

AST · строки 1358–1362

```
1359 Если (mlTypeIndex < dna.machineLearnedBehaviorExt.mlbTypeData.size())
1360   Вызывает dna.machineLearnedBehaviorExt.mlbTypeData[mlTypeIndex].operations.clear()
```

<a id="sym-54126"></a>

## dnac::WriterImpl::clearMLOperations

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1365 · function

```
void dnac::WriterImpl::clearMLOperations(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex)
```

AST · строки 1365–1372

```
1366 Если (mlTypeIndex < dna.machineLearnedBehaviorExt.mlbTypeData.size())
1367   Объявляет — auto& mlbTypeData = dna.machineLearnedBehaviorExt.mlbTypeData[mlTypeIndex];
1368   Если (mlOperationSetIndex < mlbTypeData.operations.size())
1369     Вызывает mlbTypeData.operations[mlOperationSetIndex].clear()
```

<a id="sym-54127"></a>

## dnac::WriterImpl::setMLOperationType

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1375 · function

```
void dnac::WriterImpl::setMLOperationType(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex,MachineLearnedBehaviorOperationType operationType)
```

AST · строки 1375–1383

```
1379 Объявляет — auto& mlbTypeData = getAt(dna.machineLearnedBehaviorExt.mlbTypeData, mlTypeIndex);
1380 Объявляет — auto& operationSet = getAt(mlbTypeData.operations, mlOperationSetIndex);
1381 Объявляет — auto& operation = getAt(operationSet, mlOperationIndex);
1382 Записывает в operation.operationType значение static_cast<std::uint16_t>(operationType)
```

<a id="sym-54128"></a>

## dnac::WriterImpl::setMLOperationParameters

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1386 · function

```
void dnac::WriterImpl::setMLOperationParameters(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex,const std::uint32_t * parameters,std::uint16_t count)
```

AST · строки 1386–1395

```
1391 Объявляет — auto& mlbTypeData = getAt(dna.machineLearnedBehaviorExt.mlbTypeData, mlTypeIndex);
1392 Объявляет — auto& operationSet = getAt(mlbTypeData.operations, mlOperationSetIndex);
1393 Объявляет — auto& operation = getAt(operationSet, mlOperationIndex);
1394 Вызывает operation.parameters.assign(parameters, parameters + count)
```

<a id="sym-54129"></a>

## dnac::WriterImpl::setMLOperationDependencyOperationSetIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1398 · function

```
void dnac::WriterImpl::setMLOperationDependencyOperationSetIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex,const std::uint16_t * indices,std::uint16_t count)
```

AST · строки 1398–1407

```
1403 Объявляет — auto& mlbTypeData = getAt(dna.machineLearnedBehaviorExt.mlbTypeData, mlTypeIndex);
1404 Объявляет — auto& operationSet = getAt(mlbTypeData.operations, mlOperationSetIndex);
1405 Объявляет — auto& operation = getAt(operationSet, mlOperationIndex);
1406 Вызывает operation.mlOperationSetDependencyIndices.assign(indices, indices + count)
```

<a id="sym-54130"></a>

## dnac::WriterImpl::setMLOperationDependencyOperationIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1410 · function

```
void dnac::WriterImpl::setMLOperationDependencyOperationIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex,const std::uint16_t * indices,std::uint16_t count)
```

AST · строки 1410–1419

```
1415 Объявляет — auto& mlbTypeData = getAt(dna.machineLearnedBehaviorExt.mlbTypeData, mlTypeIndex);
1416 Объявляет — auto& operationSet = getAt(mlbTypeData.operations, mlOperationSetIndex);
1417 Объявляет — auto& operation = getAt(operationSet, mlOperationIndex);
1418 Вызывает operation.mlOperationDependencyIndices.assign(indices, indices + count)
```

<a id="sym-54131"></a>

## dnac::WriterImpl::clearMLOperationIndicesAndLODMappings

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1422 · function

```
void dnac::WriterImpl::clearMLOperationIndicesAndLODMappings()
```

AST · строки 1422–1426

```
1423 Перебор — for (auto& typeData : dna.machineLearnedBehaviorExt.mlbTypeData)
1424   Вызывает typeData.lodMLOperationMappings.clear()
```

<a id="sym-54132"></a>

## dnac::WriterImpl::clearMLOperationIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1429 · function

```
void dnac::WriterImpl::clearMLOperationIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex)
```

AST · строки 1429–1435

```
1430 Если (mlTypeIndex < dna.machineLearnedBehaviorExt.mlbTypeData.size())
1431   Если (mlOperationSetIndex < dna.machineLearnedBehaviorExt.mlbTypeData[mlTypeIndex].lodMLOperationMappings.size())
1432     Вызывает dna.machineLearnedBehaviorExt.mlbTypeData[mlTypeIndex].lodMLOperationMappings[mlOperationSetIndex].resetIndices()
```

<a id="sym-54133"></a>

## dnac::WriterImpl::clearLODMLOperationMappings

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1438 · function

```
void dnac::WriterImpl::clearLODMLOperationMappings(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex)
```

AST · строки 1438–1444

```
1439 Если (mlTypeIndex < dna.machineLearnedBehaviorExt.mlbTypeData.size())
1440   Если (mlOperationSetIndex < dna.machineLearnedBehaviorExt.mlbTypeData[mlTypeIndex].lodMLOperationMappings.size())
1441     Вызывает dna.machineLearnedBehaviorExt.mlbTypeData[mlTypeIndex].lodMLOperationMappings[mlOperationSetIndex].resetLODs()
```

<a id="sym-54134"></a>

## dnac::WriterImpl::setMLOperationIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1447 · function

```
void dnac::WriterImpl::setMLOperationIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t index,const std::uint16_t * mlOperationIndices,std::uint16_t count)
```

AST · строки 1447–1456

```
1452 Объявляет — auto& mlbTypeData = getAt(dna.machineLearnedBehaviorExt.mlbTypeData, mlTypeIndex);
1453 Объявляет — auto& mapping = getAt(mlbTypeData.lodMLOperationMappings, mlOperationSetIndex);
1454 Вызывает mapping.clearIndices(index)
1455 Вызывает mapping.addIndices(index, mlOperationIndices, count)
```

<a id="sym-54135"></a>

## dnac::WriterImpl::setLODMLOperationMapping

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1459 · function

```
void dnac::WriterImpl::setLODMLOperationMapping(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t lod,std::uint16_t index)
```

AST · строки 1459–1466

```
1463 Объявляет — auto& mlbTypeData = getAt(dna.machineLearnedBehaviorExt.mlbTypeData, mlTypeIndex);
1464 Объявляет — auto& mapping = getAt(mlbTypeData.lodMLOperationMappings, mlOperationSetIndex);
1465 Вызывает mapping.associateLODWithIndices(lod, index)
```

<a id="sym-54136"></a>

## dnac::WriterImpl::setMLJointsParameterKeys

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1469 · function

```
void dnac::WriterImpl::setMLJointsParameterKeys(const std::uint16_t * parameterKeys,std::uint16_t count)
```

Передаёт управление dna.machineLearnedBehaviorExt.mlbJoints.parameterKeys.assign с аргументами parameterKeys, parameterKeys + count. Сам вызов записан как отдельная инструкция.

AST · строки 1469–1471

```
1470 Вызывает dna.machineLearnedBehaviorExt.mlbJoints.parameterKeys.assign(parameterKeys, parameterKeys + count)
```

<a id="sym-54137"></a>

## dnac::WriterImpl::setMLJointsParameterValues

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1474 · function

```
void dnac::WriterImpl::setMLJointsParameterValues(const std::uint16_t * parameterValues,std::uint16_t count)
```

Передаёт управление dna.machineLearnedBehaviorExt.mlbJoints.parameterValues.assign с аргументами parameterValues, parameterValues + count. Сам вызов записан как отдельная инструкция.

AST · строки 1474–1476

```
1475 Вызывает dna.machineLearnedBehaviorExt.mlbJoints.parameterValues.assign(parameterValues, parameterValues + count)
```

<a id="sym-54138"></a>

## dnac::WriterImpl::setMLJointsInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1479 · function

```
void dnac::WriterImpl::setMLJointsInputIndices(const std::uint16_t * inputIndices,std::uint16_t count)
```

Передаёт управление dna.machineLearnedBehaviorExt.mlbJoints.inputIndices.assign с аргументами inputIndices, inputIndices + count. Сам вызов записан как отдельная инструкция.

AST · строки 1479–1481

```
1480 Вызывает dna.machineLearnedBehaviorExt.mlbJoints.inputIndices.assign(inputIndices, inputIndices + count)
```

<a id="sym-54139"></a>

## dnac::WriterImpl::setMLJointsOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/WriterImpl.h, строка 1484 · function

```
void dnac::WriterImpl::setMLJointsOutputIndices(const std::uint16_t * outputIndices,std::uint16_t count)
```

Передаёт управление dna.machineLearnedBehaviorExt.mlbJoints.outputIndices.assign с аргументами outputIndices, outputIndices + count. Сам вызов записан как отдельная инструкция.

AST · строки 1484–1486

```
1485 Вызывает dna.machineLearnedBehaviorExt.mlbJoints.outputIndices.assign(outputIndices, outputIndices + count)
```

<a id="sym-54140"></a>

## dnac::AnimatedMapFilter::AnimatedMapFilter

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/AnimatedMapFilter.cpp, строка 12 · function

```
dnac::AnimatedMapFilter::AnimatedMapFilter(MemoryResource * memRes_)
```

AST · строки 12–16

```
12 Инициализирует — : memRes{memRes_}, passingIndices{memRes}, remappedIndices{memRes}
15 Пустое тело функции.
```

<a id="sym-54141"></a>

## dnac::AnimatedMapFilter::configure

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/AnimatedMapFilter.cpp, строка 18 · function

```
void dnac::AnimatedMapFilter::configure(std::uint16_t animatedMapCount,UnorderedSet<std::uint16_t> allowedAnimatedMapIndices,Matrix<std::uint16_t> lodIndices)
```

AST · строки 18–26

```
21 Записывает в passingIndices значение std::move(allowedAnimatedMapIndices)
23 Вызывает remappedIndices.clear()
24 Вызывает remap(animatedMapCount, passingIndices, remappedIndices)
25 Записывает в animatedMapLODIndices значение std::move(lodIndices)
```

<a id="sym-54142"></a>

## dnac::AnimatedMapFilter::apply

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/AnimatedMapFilter.cpp, строка 28 · function

```
void dnac::AnimatedMapFilter::apply(RawDefinition & dest)
```

AST · строки 28–34

```
31 Вызывает dest.lodAnimatedMapMapping.mapIndices([this](std::uint16_t value) { return remappedIndices.at(value); })
33 Вызывает extd::filter(dest.animatedMapNames, extd::byPosition(passingIndices))
```

<a id="sym-54143"></a>

## dnac::AnimatedMapFilter::apply::__anonae7071ff0102

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/AnimatedMapFilter.cpp, строка 31 · function

```
dnac::AnimatedMapFilter::apply::__anonae7071ff0102(std::uint16_t value)
```

Лямбда AST · строки 31–31

```
31 Захват лямбды — [this]
31 Возвращает remappedIndices.at(value)
```

<a id="sym-54144"></a>

## dnac::AnimatedMapFilter::apply

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/AnimatedMapFilter.cpp, строка 36 · function

```
void dnac::AnimatedMapFilter::apply(RawBehavior & dest)
```

AST · строки 36–85

```
37 Объявляет — UnorderedSet<std::size_t> indicesToDelete{memRes};
40 Вызывает extd::filter(dest.animatedMaps.conditionals.outputIndices, [this, &indicesToDelete, &dest](std::uint16_t outputIndex, std::size_t index) { if (!passes(outputIndex)) { indicesToDelete.insert(index); for (std::uint16_t lodIndex = 0; lodIndex < static_cast<std::uint16_t>(animatedMapLODIndices.size()); ++lodIndex) { const auto& lodIndices = animatedMapLODIndices[lodIndex]; if (extd::contains(lodIndices, outputIndex)) { dest.animatedMaps.lods[lodIndex]--; } } return false; } return true; })
57 Перебор — for (auto& outputIdx : dest.animatedMaps.conditionals.outputIndices)
58   Записывает в outputIdx значение remappedIndices[outputIdx]
62 Вызывает extd::filter(dest.animatedMaps.conditionals.inputIndices, [&indicesToDelete](std::uint16_t /*unused*/, std::size_t index) { return (indicesToDelete.find(index) == indicesToDelete.end()); })
67 Вызывает extd::filter(dest.animatedMaps.conditionals.fromValues, [&indicesToDelete](float /*unused*/, std::size_t index) { return (indicesToDelete.find(index) == indicesToDelete.end()); })
72 Вызывает extd::filter(dest.animatedMaps.conditionals.toValues, [&indicesToDelete](float /*unused*/, std::size_t index) { return (indicesToDelete.find(index) == indicesToDelete.end()); })
77 Вызывает extd::filter(dest.animatedMaps.conditionals.slopeValues, [&indicesToDelete](float /*unused*/, std::size_t index) { return (indicesToDelete.find(index) == indicesToDelete.end()); })
82 Вызывает extd::filter(dest.animatedMaps.conditionals.cutValues, [&indicesToDelete](float /*unused*/, std::size_t index) { return (indicesToDelete.find(index) == indicesToDelete.end()); })
```

<a id="sym-54145"></a>

## dnac::AnimatedMapFilter::apply::__anonae7071ff0202

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/AnimatedMapFilter.cpp, строка 41 · function

```
dnac::AnimatedMapFilter::apply::__anonae7071ff0202(std::uint16_t outputIndex, std::size_t index)
```

Лямбда AST · строки 41–54

```
41 Захват лямбды — [this, &indicesToDelete, &dest]
42 Если (!passes(outputIndex))
43   Вызывает indicesToDelete.insert(index)
44   Цикл — for (std::uint16_t lodIndex = 0; lodIndex < static_cast<std::uint16_t>(animatedMapLODIndices.size()); ++lodIndex)
46     Объявляет — const auto& lodIndices = animatedMapLODIndices[lodIndex];
47     Если (extd::contains(lodIndices, outputIndex))
48       Операция — dest.animatedMaps.lods[lodIndex]--
51   Возвращает false
53 Возвращает true
```

<a id="sym-54146"></a>

## dnac::AnimatedMapFilter::apply::__anonae7071ff0302

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/AnimatedMapFilter.cpp, строка 62 · function

```
dnac::AnimatedMapFilter::apply::__anonae7071ff0302(std::uint16_t , std::size_t index)
```

Лямбда AST · строки 62–64

```
62 Захват лямбды — [&indicesToDelete]
63 Возвращает (indicesToDelete.find(index) == indicesToDelete.end())
```

<a id="sym-54147"></a>

## dnac::AnimatedMapFilter::apply::__anonae7071ff0402

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/AnimatedMapFilter.cpp, строка 67 · function

```
dnac::AnimatedMapFilter::apply::__anonae7071ff0402(float , std::size_t index)
```

Лямбда AST · строки 67–69

```
67 Захват лямбды — [&indicesToDelete]
68 Возвращает (indicesToDelete.find(index) == indicesToDelete.end())
```

<a id="sym-54148"></a>

## dnac::AnimatedMapFilter::apply::__anonae7071ff0502

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/AnimatedMapFilter.cpp, строка 72 · function

```
dnac::AnimatedMapFilter::apply::__anonae7071ff0502(float , std::size_t index)
```

Лямбда AST · строки 72–74

```
72 Захват лямбды — [&indicesToDelete]
73 Возвращает (indicesToDelete.find(index) == indicesToDelete.end())
```

<a id="sym-54149"></a>

## dnac::AnimatedMapFilter::apply::__anonae7071ff0602

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/AnimatedMapFilter.cpp, строка 77 · function

```
dnac::AnimatedMapFilter::apply::__anonae7071ff0602(float , std::size_t index)
```

Лямбда AST · строки 77–79

```
77 Захват лямбды — [&indicesToDelete]
78 Возвращает (indicesToDelete.find(index) == indicesToDelete.end())
```

<a id="sym-54150"></a>

## dnac::AnimatedMapFilter::apply::__anonae7071ff0702

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/AnimatedMapFilter.cpp, строка 82 · function

```
dnac::AnimatedMapFilter::apply::__anonae7071ff0702(float , std::size_t index)
```

Лямбда AST · строки 82–84

```
82 Захват лямбды — [&indicesToDelete]
83 Возвращает (indicesToDelete.find(index) == indicesToDelete.end())
```

<a id="sym-54151"></a>

## dnac::AnimatedMapFilter::passes

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/AnimatedMapFilter.cpp, строка 87 · function

```
bool dnac::AnimatedMapFilter::passes(std::uint16_t index) const
```

Возвращает результат extd::contains с аргументами passingIndices, index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–89

```
88 Возвращает extd::contains(passingIndices, index)
```

<a id="sym-54152"></a>

## dnac::AnimatedMapFilter::AnimatedMapFilter

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/AnimatedMapFilter.h, строка 16 · prototype

```
dnac::AnimatedMapFilter::AnimatedMapFilter(MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0055.md#sym-54140)

<a id="sym-54153"></a>

## dnac::AnimatedMapFilter::configure

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/AnimatedMapFilter.h, строка 17 · prototype

```
void dnac::AnimatedMapFilter::configure(std::uint16_t animatedMapCount,UnorderedSet<std::uint16_t> allowedAnimatedMapIndices,Matrix<std::uint16_t> lodIndices)
```

[Разбор связанной реализации](symbols-0055.md#sym-54141)

<a id="sym-54154"></a>

## dnac::AnimatedMapFilter::apply

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/AnimatedMapFilter.h, строка 20 · prototype

```
void dnac::AnimatedMapFilter::apply(RawDefinition & dest)
```

[Разбор связанной реализации](symbols-0055.md#sym-54142)

<a id="sym-54155"></a>

## dnac::AnimatedMapFilter::apply

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/AnimatedMapFilter.h, строка 21 · prototype

```
void dnac::AnimatedMapFilter::apply(RawBehavior & dest)
```

[Разбор связанной реализации](symbols-0055.md#sym-54144)

<a id="sym-54156"></a>

## dnac::AnimatedMapFilter::passes

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/AnimatedMapFilter.h, строка 22 · prototype

```
bool dnac::AnimatedMapFilter::passes(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0055.md#sym-54151)

<a id="sym-54157"></a>

## dnac::BlendShapeFilter::BlendShapeFilter

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/BlendShapeFilter.cpp, строка 12 · function

```
dnac::BlendShapeFilter::BlendShapeFilter(MemoryResource * memRes_)
```

AST · строки 12–17

```
12 Инициализирует — : memRes{memRes_}, passingIndices{memRes}, remappedIndices{memRes}, newBlendShapeLODs{memRes}
16 Пустое тело функции.
```

<a id="sym-54158"></a>

## dnac::BlendShapeFilter::configure

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/BlendShapeFilter.cpp, строка 19 · function

```
void dnac::BlendShapeFilter::configure(std::uint16_t blendShapeCount,UnorderedSet<std::uint16_t> allowedBlendShapeIndices,Vector<std::uint16_t> blendShapeLODs)
```

AST · строки 19–27

```
22 Записывает в passingIndices значение std::move(allowedBlendShapeIndices)
24 Вызывает remappedIndices.clear()
25 Вызывает remap(blendShapeCount, passingIndices, remappedIndices)
26 Записывает в newBlendShapeLODs значение std::move(blendShapeLODs)
```

<a id="sym-54159"></a>

## dnac::BlendShapeFilter::apply

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/BlendShapeFilter.cpp, строка 29 · function

```
void dnac::BlendShapeFilter::apply(RawDefinition & dest)
```

AST · строки 29–41

```
32 Вызывает dest.lodBlendShapeMapping.mapIndices([this](std::uint16_t value) { return remappedIndices.at(value); })
34 Вызывает extd::filter(dest.blendShapeChannelNames, extd::byPosition(passingIndices))
36 Объявляет — auto ignoredByLODConstraint = [this](std::uint16_t /*unused*/, std::uint16_t blendShapeIndex) { return !extd::contains(passingIndices, blendShapeIndex); };
39 Вызывает dest.meshBlendShapeChannelMapping.removeIf(ignoredByLODConstraint)
40 Вызывает dest.meshBlendShapeChannelMapping.updateTo(remappedIndices)
```

<a id="sym-54160"></a>

## dnac::BlendShapeFilter::apply::__anon59b3ab540102

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/BlendShapeFilter.cpp, строка 32 · function

```
dnac::BlendShapeFilter::apply::__anon59b3ab540102(std::uint16_t value)
```

Лямбда AST · строки 32–32

```
32 Захват лямбды — [this]
32 Возвращает remappedIndices.at(value)
```

<a id="sym-54161"></a>

## dnac::BlendShapeFilter::apply::__anon59b3ab540202

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/BlendShapeFilter.cpp, строка 36 · function

```
dnac::BlendShapeFilter::apply::__anon59b3ab540202(std::uint16_t , std::uint16_t blendShapeIndex)
```

Лямбда AST · строки 36–38

```
36 Захват лямбды — [this]
37 Возвращает !extd::contains(passingIndices, blendShapeIndex)
```

<a id="sym-54162"></a>

## dnac::BlendShapeFilter::apply

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/BlendShapeFilter.cpp, строка 43 · function

```
void dnac::BlendShapeFilter::apply(RawBehavior & dest)
```

AST · строки 43–68

```
44 Объявляет — UnorderedSet<std::size_t> indicesToDelete{memRes};
47 Вызывает extd::filter(dest.blendShapeChannels.outputIndices, [this, &indicesToDelete](std::uint16_t outputIndex, std::size_t index) { if (!passes(outputIndex)) { indicesToDelete.insert(index); return false; } return true; })
56 Перебор — for (auto& outputIdx : dest.blendShapeChannels.outputIndices)
57   Записывает в outputIdx значение remapped(outputIdx)
61 Вызывает extd::filter(dest.blendShapeChannels.inputIndices, [&indicesToDelete](std::uint16_t /*unused*/, std::size_t index) { return (indicesToDelete.find(index) == indicesToDelete.end()); })
66 Вызывает assert(newBlendShapeLODs.size() == dest.blendShapeChannels.lods.size())
67 Вызывает dest.blendShapeChannels.lods.assign(newBlendShapeLODs.begin(), newBlendShapeLODs.end())
```

<a id="sym-54163"></a>

## dnac::BlendShapeFilter::apply::__anon59b3ab540302

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/BlendShapeFilter.cpp, строка 47 · function

```
dnac::BlendShapeFilter::apply::__anon59b3ab540302(std::uint16_t outputIndex, std::size_t index)
```

Лямбда AST · строки 47–53

```
47 Захват лямбды — [this, &indicesToDelete]
48 Если (!passes(outputIndex))
49   Вызывает indicesToDelete.insert(index)
50   Возвращает false
52 Возвращает true
```

<a id="sym-54164"></a>

## dnac::BlendShapeFilter::apply::__anon59b3ab540402

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/BlendShapeFilter.cpp, строка 61 · function

```
dnac::BlendShapeFilter::apply::__anon59b3ab540402(std::uint16_t , std::size_t index)
```

Лямбда AST · строки 61–63

```
61 Захват лямбды — [&indicesToDelete]
62 Возвращает (indicesToDelete.find(index) == indicesToDelete.end())
```

<a id="sym-54165"></a>

## dnac::BlendShapeFilter::apply

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/BlendShapeFilter.cpp, строка 70 · function

```
void dnac::BlendShapeFilter::apply(RawMesh & dest)
```

AST · строки 70–80

```
72 Вызывает extd::filter(dest.blendShapeTargets, [this](const RawBlendShapeTarget& bsTarget, std::size_t /*unused*/) { return passes(bsTarget.blendShapeChannelIndex); })
77 Перебор — for (auto& bsTarget : dest.blendShapeTargets)
78   Записывает в bsTarget.blendShapeChannelIndex значение remapped(bsTarget.blendShapeChannelIndex)
```

<a id="sym-54166"></a>

## dnac::BlendShapeFilter::apply::__anon59b3ab540502

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/BlendShapeFilter.cpp, строка 72 · function

```
dnac::BlendShapeFilter::apply::__anon59b3ab540502(const RawBlendShapeTarget& bsTarget, std::size_t )
```

Лямбда AST · строки 72–74

```
72 Захват лямбды — [this]
73 Возвращает passes(bsTarget.blendShapeChannelIndex)
```

<a id="sym-54167"></a>

## dnac::BlendShapeFilter::passes

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/BlendShapeFilter.cpp, строка 82 · function

```
bool dnac::BlendShapeFilter::passes(std::uint16_t index) const
```

Возвращает результат extd::contains с аргументами passingIndices, index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–84

```
83 Возвращает extd::contains(passingIndices, index)
```

<a id="sym-54168"></a>

## dnac::BlendShapeFilter::remapped

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/BlendShapeFilter.cpp, строка 86 · function

```
std::uint16_t dnac::BlendShapeFilter::remapped(std::uint16_t index) const
```

Возвращает результат remappedIndices.at с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–88

```
87 Возвращает remappedIndices.at(index)
```

<a id="sym-54169"></a>

## dnac::BlendShapeFilter::BlendShapeFilter

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/BlendShapeFilter.h, строка 17 · prototype

```
dnac::BlendShapeFilter::BlendShapeFilter(MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0055.md#sym-54157)

<a id="sym-54170"></a>

## dnac::BlendShapeFilter::configure

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/BlendShapeFilter.h, строка 18 · prototype

```
void dnac::BlendShapeFilter::configure(std::uint16_t blendShapeCount,UnorderedSet<std::uint16_t> allowedBlendShapeIndices,Vector<std::uint16_t> blendShapeLODs)
```

[Разбор связанной реализации](symbols-0055.md#sym-54158)

<a id="sym-54171"></a>

## dnac::BlendShapeFilter::apply

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/BlendShapeFilter.h, строка 21 · prototype

```
void dnac::BlendShapeFilter::apply(RawDefinition & dest)
```

[Разбор связанной реализации](symbols-0055.md#sym-54159)

<a id="sym-54172"></a>

## dnac::BlendShapeFilter::apply

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/BlendShapeFilter.h, строка 22 · prototype

```
void dnac::BlendShapeFilter::apply(RawBehavior & dest)
```

[Разбор связанной реализации](symbols-0055.md#sym-54162)

<a id="sym-54173"></a>

## dnac::BlendShapeFilter::apply

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/BlendShapeFilter.h, строка 23 · prototype

```
void dnac::BlendShapeFilter::apply(RawMesh & dest)
```

[Разбор связанной реализации](symbols-0055.md#sym-54165)

<a id="sym-54174"></a>

## dnac::BlendShapeFilter::passes

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/BlendShapeFilter.h, строка 24 · prototype

```
bool dnac::BlendShapeFilter::passes(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0055.md#sym-54167)

<a id="sym-54175"></a>

## dnac::BlendShapeFilter::remapped

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/BlendShapeFilter.h, строка 25 · prototype

```
std::uint16_t dnac::BlendShapeFilter::remapped(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0055.md#sym-54168)

<a id="sym-54176"></a>

## dnac::JointFilter::JointFilter

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/JointFilter.cpp, строка 12 · function

```
dnac::JointFilter::JointFilter(MemoryResource * memRes_)
```

AST · строки 12–18

```
12 Инициализирует — : memRes{memRes_}, passingIndices{memRes_}, remappedIndices{memRes_}, option{Option::All}, rootJointIndex{}
17 Пустое тело функции.
```

<a id="sym-54177"></a>

## dnac::JointFilter::configure

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/JointFilter.cpp, строка 20 · function

```
void dnac::JointFilter::configure(std::uint16_t jointCount,UnorderedSet<std::uint16_t> allowedJointIndices,Option option_)
```

AST · строки 20–26

```
21 Записывает в option значение option_
22 Записывает в passingIndices значение std::move(allowedJointIndices)
24 Вызывает remappedIndices.clear()
25 Вызывает remap(jointCount, passingIndices, remappedIndices)
```

<a id="sym-54178"></a>

## dnac::JointFilter::apply

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/JointFilter.cpp, строка 28 · function

```
void dnac::JointFilter::apply(RawDefinition & dest)
```

AST · строки 28–56

```
29 Если (option != Option::All)
30   Завершает вызов без значения
34 Вызывает dest.lodJointMapping.mapIndices([this](std::uint16_t value) { return remappedIndices.at(value); })
36 Вызывает extd::filter(dest.jointNames, extd::byPosition(passingIndices))
37 Вызывает extd::filter(dest.jointHierarchy, extd::byPosition(passingIndices))
39 Перебор — for (auto& jntIdx : dest.jointHierarchy)
40   Записывает в jntIdx значение remappedIndices[jntIdx]
43 Цикл — for (std::uint16_t jointIdx = {}; jointIdx < dest.jointHierarchy.size(); ++jointIdx)
44   Если (dest.jointHierarchy[jointIdx] == jointIdx)
45     Записывает в rootJointIndex значение jointIdx
46     Выходит из ближайшего цикла или switch — break;
50 Вызывает extd::filter(dest.neutralJointTranslations.xs, extd::byPosition(passingIndices))
51 Вызывает extd::filter(dest.neutralJointTranslations.ys, extd::byPosition(passingIndices))
52 Вызывает extd::filter(dest.neutralJointTranslations.zs, extd::byPosition(passingIndices))
53 Вызывает extd::filter(dest.neutralJointRotations.xs, extd::byPosition(passingIndices))
54 Вызывает extd::filter(dest.neutralJointRotations.ys, extd::byPosition(passingIndices))
55 Вызывает extd::filter(dest.neutralJointRotations.zs, extd::byPosition(passingIndices))
```

<a id="sym-54179"></a>

## dnac::JointFilter::apply::__anon52c57ee20102

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/JointFilter.cpp, строка 34 · function

```
dnac::JointFilter::apply::__anon52c57ee20102(std::uint16_t value)
```

Лямбда AST · строки 34–34

```
34 Захват лямбды — [this]
34 Возвращает remappedIndices.at(value)
```

<a id="sym-54180"></a>

## dnac::JointFilter::apply

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/JointFilter.cpp, строка 58 · function

```
void dnac::JointFilter::apply(RawBehavior & dest)
```

AST · строки 58–113

```
59 Объявляет — static constexpr std::uint16_t jointAttributeCount = 9u;
61 Перебор — for (auto& jointGroup : dest.joints.jointGroups)
62   Если (option == Option::All)
64     Вызывает extd::filter(jointGroup.jointIndices, [this](std::uint16_t jntIdx, std::size_t /*unused*/) { return passes(jntIdx); })
66     Перебор — for (auto& jntIdx : jointGroup.jointIndices)
67       Записывает в jntIdx значение remapped(jntIdx)
71   Объявляет — UnorderedSet<std::size_t> rowsToDelete(memRes);
73   Вызывает extd::filter(jointGroup.outputIndices, [this, &rowsToDelete](std::uint16_t outputIndex, std::size_t rowIndex) { const auto jointIndex = static_cast<std::uint16_t>(outputIndex / jointAttributeCount); if (!passes(jointIndex)) { rowsToDelete.insert(rowIndex); return false; } return true; })
82   Если (option == Option::All)
84     Перебор — for (auto& attrIdx : jointGroup.outputIndices)
85       Объявляет — const auto jntIdx = static_cast<std::uint16_t>(attrIdx / jointAttributeCount);
86       Объявляет — const auto relAttrIdx = attrIdx - (jntIdx * jointAttributeCount);
87       Записывает в attrIdx значение static_cast<std::uint16_t>(remapped(jntIdx) * jointAttributeCount + relAttrIdx)
92   Объявляет — const auto jointGroupColumnCount = static_cast<std::uint16_t>(jointGroup.inputIndices.size());
93   Если (jointGroup.outputIndices.empty())
94     Вызывает jointGroup.inputIndices.clear()
98   Вызывает extd::filter(jointGroup.values, [&rowsToDelete, jointGroupColumnCount](float /*unused*/, std::size_t index) { const std::uint16_t rowIndex = static_cast<std::uint16_t>(index / jointGroupColumnCount); return (rowsToDelete.find(rowIndex) == rowsToDelete.end()); })
103   Перебор — for (auto& lod : jointGroup.lods)
104     Объявляет — std::uint16_t decrementBy = {};
105     Перебор — for (const auto rowIndex : rowsToDelete)
106       Если (rowIndex < lod)
107         Операция — ++decrementBy
110     Записывает в lod значение static_cast<std::uint16_t>(lod - decrementBy)
```

<a id="sym-54181"></a>

## dnac::JointFilter::apply::__anon52c57ee20202

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/JointFilter.cpp, строка 65 · function

```
dnac::JointFilter::apply::__anon52c57ee20202(std::uint16_t jntIdx, std::size_t )
```

Лямбда AST · строки 65–65

```
65 Захват лямбды — [this]
65 Возвращает passes(jntIdx)
```

<a id="sym-54182"></a>

## dnac::JointFilter::apply::__anon52c57ee20302

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/JointFilter.cpp, строка 73 · function

```
dnac::JointFilter::apply::__anon52c57ee20302(std::uint16_t outputIndex, std::size_t rowIndex)
```

Лямбда AST · строки 73–80

```
73 Захват лямбды — [this, &rowsToDelete]
74 Объявляет — const auto jointIndex = static_cast<std::uint16_t>(outputIndex / jointAttributeCount);
75 Если (!passes(jointIndex))
76   Вызывает rowsToDelete.insert(rowIndex)
77   Возвращает false
79 Возвращает true
```

<a id="sym-54183"></a>

## dnac::JointFilter::apply::__anon52c57ee20402

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/JointFilter.cpp, строка 98 · function

```
dnac::JointFilter::apply::__anon52c57ee20402(float , std::size_t index)
```

Лямбда AST · строки 98–101

```
98 Захват лямбды — [&rowsToDelete, jointGroupColumnCount]
99 Объявляет — const std::uint16_t rowIndex = static_cast<std::uint16_t>(index / jointGroupColumnCount);
100 Возвращает (rowsToDelete.find(rowIndex) == rowsToDelete.end())
```

<a id="sym-54184"></a>

## dnac::JointFilter::apply

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/JointFilter.cpp, строка 115 · function

```
void dnac::JointFilter::apply(RawVertexSkinWeights & dest)
```

AST · строки 115–165

```
116 Если (option != Option::All)
117   Завершает вызов без значения
120 Объявляет — auto itWeightSrc = dest.weights.begin();
121 Объявляет — auto itWeightDst = itWeightSrc;
122 Объявляет — auto itJointSrc = dest.jointIndices.begin();
123 Объявляет — auto itJointDst = itJointSrc;
124 Объявляет — float discardedWeights = 0.0f;
125 Цикл с условием — while (itJointSrc != dest.jointIndices.end())
126   Если (passes(*itJointSrc))
127     Записывает в *itJointDst значение *itJointSrc
128     Операция — ++itJointSrc
129     Операция — ++itJointDst
131     Записывает в *itWeightDst значение *itWeightSrc
132     Операция — ++itWeightSrc
133     Операция — ++itWeightDst
134   Иначе
135     Обновляет discardedWeights операцией += с *itWeightSrc
136     Операция — ++itJointSrc
137     Операция — ++itWeightSrc
140 Вызывает dest.jointIndices.resize(static_cast<std::size_t>(std::distance(dest.jointIndices.begin(), itJointDst)))
141 Вызывает dest.weights.resize(static_cast<std::size_t>(std::distance(dest.weights.begin(), itWeightDst)))
142 Вызывает assert(dest.jointIndices.size() == dest.weights.size())
144 Если (passingIndices.empty())
145   Завершает вызов без значения
148 Если (dest.jointIndices.empty())
150   Вызывает dest.jointIndices.resize_uninitialized(1ul)
151   Записывает в dest.jointIndices[0ul] значение rootJointIndex
152   Вызывает dest.weights.resize_uninitialized(1ul)
153   Записывает в dest.weights[0ul] значение 1.0f
154 Иначе
156   Перебор — for (auto& jntIdx : dest.jointIndices)
157     Записывает в jntIdx значение remapped(jntIdx)
160   Объявляет — const float normalizationRatio = 1.0f / (1.0f - discardedWeights);
161   Перебор — for (auto& weight : dest.weights)
162     Обновляет weight операцией *= с normalizationRatio
```

<a id="sym-54185"></a>

## dnac::JointFilter::apply

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/JointFilter.cpp, строка 167 · function

```
void dnac::JointFilter::apply(RawJointBehaviorMetadata & dest)
```

AST · строки 167–177

```
168 Объявляет — const auto jointCount = static_cast<std::uint16_t>(dest.jointRepresentations.size());
169 Объявляет — std::uint16_t newCount = {};
170 Цикл — for (std::uint16_t ji = {}; ji < jointCount; ++ji)
171   Если (passes(ji))
172     Записывает в dest.jointRepresentations[remapped(ji)] значение dest.jointRepresentations[ji]
173     Операция — newCount++
176 Вызывает dest.jointRepresentations.resize(newCount)
```

<a id="sym-54186"></a>

## dnac::JointFilter::apply

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/JointFilter.cpp, строка 179 · function

```
void dnac::JointFilter::apply(RawTwistSwingBehavior & dest)
```

AST · строки 179–252

```
180 Если (option != Option::All)
181   Завершает вызов без значения
184 Объявляет — auto filterTwists = [this](RawTwistSwingBehavior& tsbh) { auto& twists = tsbh.twists; const auto twistCount = static_cast<std::uint16_t>(twists.size()); std::uint16_t di = {}; for (std::uint16_t ti = {}; ti < twistCount; ++ti) { const auto& src = twists[ti]; auto& dst = twists[di]; dst.twistAxis = src.twistAxis; dst.twistInputControlIndices = src.twistInputControlIndices; const auto outputIndicesCount = static_cast<std::uint16_t>(src.twistOutputJointIndices.size()); dst.twistOutputJointIndices.resize(outputIndicesCount); dst.twistBlendWeights.resize(outputIndicesCount); std::uint16_t doi = {}; for (std::uint16_t soi = {}; soi < outputIndicesCount; ++soi) { const auto srcJointIndex = src.twistOutputJointIndices[soi]; if (passes(srcJointIndex)) { dst.twistOutputJointIndices[doi] = remapped(srcJointIndex); dst.twistBlendWeights[doi] = src.twistBlendWeights[soi]; doi++; } } if (doi != 0u) { dst.twistBlendWeights.resize(doi); dst.twistOutputJointIndices.resize(doi); di++; } } twists.resize(di, RawTwist{memRes}); };
217 Объявляет — auto filterSwings = [this](RawTwistSwingBehavior& tsbh) { auto& swings = tsbh.swings; const auto swingCount = static_cast<std::uint16_t>(swings.size()); std::uint16_t di = {}; for (std::uint16_t si = {}; si < swingCount; ++si) { const auto& src = swings[si]; auto& dst = swings[di]; dst.twistAxis = src.twistAxis; dst.swingInputControlIndices = src.swingInputControlIndices; const auto outputIndicesCount = static_cast<std::uint16_t>(src.swingOutputJointIndices.size()); dst.swingOutputJointIndices.resize(outputIndicesCount); dst.swingBlendWeights.resize(outputIndicesCount); std::uint16_t doi = {}; for (std::uint16_t soi = {}; soi < outputIndicesCount; ++soi) { const auto srcJointIndex = src.swingOutputJointIndices[soi]; if (passes(srcJointIndex)) { dst.swingOutputJointIndices[doi] = remapped(srcJointIndex); dst.swingBlendWeights[doi] = src.swingBlendWeights[soi]; doi++; } } if (doi != 0u) { dst.swingBlendWeights.resize(doi); dst.swingOutputJointIndices.resize(doi); di++; } } swings.resize(di, RawSwing{memRes}); };
250 Вызывает filterTwists(dest)
251 Вызывает filterSwings(dest)
```

<a id="sym-54187"></a>

## dnac::JointFilter::apply::__anon52c57ee20502

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/JointFilter.cpp, строка 184 · function

```
dnac::JointFilter::apply::__anon52c57ee20502(RawTwistSwingBehavior& tsbh)
```

Лямбда AST · строки 184–215

```
184 Захват лямбды — [this]
185 Объявляет — auto& twists = tsbh.twists;
186 Объявляет — const auto twistCount = static_cast<std::uint16_t>(twists.size());
187 Объявляет — std::uint16_t di = {};
188 Цикл — for (std::uint16_t ti = {}; ti < twistCount; ++ti)
189   Объявляет — const auto& src = twists[ti];
190   Объявляет — auto& dst = twists[di];
192   Записывает в dst.twistAxis значение src.twistAxis
193   Записывает в dst.twistInputControlIndices значение src.twistInputControlIndices
195   Объявляет — const auto outputIndicesCount = static_cast<std::uint16_t>(src.twistOutputJointIndices.size());
196   Вызывает dst.twistOutputJointIndices.resize(outputIndicesCount)
197   Вызывает dst.twistBlendWeights.resize(outputIndicesCount)
198   Объявляет — std::uint16_t doi = {};
199   Цикл — for (std::uint16_t soi = {}; soi < outputIndicesCount; ++soi)
200     Объявляет — const auto srcJointIndex = src.twistOutputJointIndices[soi];
201     Если (passes(srcJointIndex))
202       Записывает в dst.twistOutputJointIndices[doi] значение remapped(srcJointIndex)
203       Записывает в dst.twistBlendWeights[doi] значение src.twistBlendWeights[soi]
204       Операция — doi++
208   Если (doi != 0u)
209     Вызывает dst.twistBlendWeights.resize(doi)
210     Вызывает dst.twistOutputJointIndices.resize(doi)
211     Операция — di++
214 Вызывает twists.resize(di, RawTwist{memRes})
```

<a id="sym-54188"></a>

## dnac::JointFilter::apply::__anon52c57ee20602

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/JointFilter.cpp, строка 217 · function

```
dnac::JointFilter::apply::__anon52c57ee20602(RawTwistSwingBehavior& tsbh)
```

Лямбда AST · строки 217–248

```
217 Захват лямбды — [this]
218 Объявляет — auto& swings = tsbh.swings;
219 Объявляет — const auto swingCount = static_cast<std::uint16_t>(swings.size());
220 Объявляет — std::uint16_t di = {};
221 Цикл — for (std::uint16_t si = {}; si < swingCount; ++si)
222   Объявляет — const auto& src = swings[si];
223   Объявляет — auto& dst = swings[di];
225   Записывает в dst.twistAxis значение src.twistAxis
226   Записывает в dst.swingInputControlIndices значение src.swingInputControlIndices
228   Объявляет — const auto outputIndicesCount = static_cast<std::uint16_t>(src.swingOutputJointIndices.size());
229   Вызывает dst.swingOutputJointIndices.resize(outputIndicesCount)
230   Вызывает dst.swingBlendWeights.resize(outputIndicesCount)
231   Объявляет — std::uint16_t doi = {};
232   Цикл — for (std::uint16_t soi = {}; soi < outputIndicesCount; ++soi)
233     Объявляет — const auto srcJointIndex = src.swingOutputJointIndices[soi];
234     Если (passes(srcJointIndex))
235       Записывает в dst.swingOutputJointIndices[doi] значение remapped(srcJointIndex)
236       Записывает в dst.swingBlendWeights[doi] значение src.swingBlendWeights[soi]
237       Операция — doi++
241   Если (doi != 0u)
242     Вызывает dst.swingBlendWeights.resize(doi)
243     Вызывает dst.swingOutputJointIndices.resize(doi)
244     Операция — di++
247 Вызывает swings.resize(di, RawSwing{memRes})
```

<a id="sym-54189"></a>

## dnac::JointFilter::passes

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/JointFilter.cpp, строка 254 · function

```
bool dnac::JointFilter::passes(std::uint16_t index) const
```

Возвращает результат extd::contains с аргументами passingIndices, index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–256

```
255 Возвращает extd::contains(passingIndices, index)
```

<a id="sym-54190"></a>

## dnac::JointFilter::remapped

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/JointFilter.cpp, строка 258 · function

```
std::uint16_t dnac::JointFilter::remapped(std::uint16_t oldIndex) const
```

Возвращает результат remappedIndices.at с аргументами oldIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–260

```
259 Возвращает remappedIndices.at(oldIndex)
```

<a id="sym-54191"></a>

## dnac::JointFilter::filteredJointCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/JointFilter.cpp, строка 262 · function

```
std::uint16_t dnac::JointFilter::filteredJointCount() const
```

AST · строки 262–264

```
263 Возвращает static_cast<std::uint16_t>(passingIndices.size())
```

<a id="sym-54192"></a>

## dnac::JointFilter::JointFilter

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/JointFilter.h, строка 26 · prototype

```
dnac::JointFilter::JointFilter(MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0055.md#sym-54176)

<a id="sym-54193"></a>

## dnac::JointFilter::configure

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/JointFilter.h, строка 27 · prototype

```
void dnac::JointFilter::configure(std::uint16_t jointCount,UnorderedSet<std::uint16_t> allowedJointIndices,Option option_=Option::All)
```

[Разбор связанной реализации](symbols-0055.md#sym-54177)

<a id="sym-54194"></a>

## dnac::JointFilter::apply

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/JointFilter.h, строка 28 · prototype

```
void dnac::JointFilter::apply(RawDefinition & dest)
```

[Разбор связанной реализации](symbols-0055.md#sym-54178)

<a id="sym-54195"></a>

## dnac::JointFilter::apply

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/JointFilter.h, строка 29 · prototype

```
void dnac::JointFilter::apply(RawBehavior & dest)
```

[Разбор связанной реализации](symbols-0055.md#sym-54180)

<a id="sym-54196"></a>

## dnac::JointFilter::apply

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/JointFilter.h, строка 30 · prototype

```
void dnac::JointFilter::apply(RawVertexSkinWeights & dest)
```

[Разбор связанной реализации](symbols-0055.md#sym-54184)

<a id="sym-54197"></a>

## dnac::JointFilter::apply

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/JointFilter.h, строка 31 · prototype

```
void dnac::JointFilter::apply(RawJointBehaviorMetadata & dest)
```

[Разбор связанной реализации](symbols-0055.md#sym-54185)

<a id="sym-54198"></a>

## dnac::JointFilter::apply

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/JointFilter.h, строка 32 · prototype

```
void dnac::JointFilter::apply(RawTwistSwingBehavior & dest)
```

[Разбор связанной реализации](symbols-0055.md#sym-54186)

<a id="sym-54199"></a>

## dnac::JointFilter::passes

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/JointFilter.h, строка 33 · prototype

```
bool dnac::JointFilter::passes(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0055.md#sym-54189)

<a id="sym-54200"></a>

## dnac::JointFilter::remapped

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/JointFilter.h, строка 34 · prototype

```
std::uint16_t dnac::JointFilter::remapped(std::uint16_t oldIndex) const
```

[Разбор связанной реализации](symbols-0055.md#sym-54190)

<a id="sym-54201"></a>

## dnac::JointFilter::filteredJointCount

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/JointFilter.h, строка 35 · prototype

```
std::uint16_t dnac::JointFilter::filteredJointCount() const
```

[Разбор связанной реализации](symbols-0055.md#sym-54191)

<a id="sym-54202"></a>

## dnac::MeshFilter::MeshFilter

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/MeshFilter.cpp, строка 12 · function

```
dnac::MeshFilter::MeshFilter(MemoryResource * memRes_)
```

AST · строки 12–16

```
12 Инициализирует — : memRes{memRes_}, passingIndices{memRes}, remappedIndices{memRes}
15 Пустое тело функции.
```

<a id="sym-54203"></a>

## dnac::MeshFilter::configure

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/MeshFilter.cpp, строка 18 · function

```
void dnac::MeshFilter::configure(std::uint16_t meshCount,UnorderedSet<std::uint16_t> allowedMeshIndices)
```

AST · строки 18–23

```
19 Записывает в passingIndices значение std::move(allowedMeshIndices)
21 Вызывает remappedIndices.clear()
22 Вызывает remap(meshCount, passingIndices, remappedIndices)
```

<a id="sym-54204"></a>

## dnac::MeshFilter::apply

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/MeshFilter.cpp, строка 25 · function

```
void dnac::MeshFilter::apply(RawDefinition & dest)
```

AST · строки 25–37

```
28 Вызывает dest.lodMeshMapping.mapIndices([this](std::uint16_t value) { return remappedIndices.at(value); })
30 Вызывает extd::filter(dest.meshNames, extd::byPosition(passingIndices))
32 Объявляет — auto ignoredByLODConstraint = [this](std::uint16_t meshIndex, std::uint16_t /*unused*/) { return !extd::contains(passingIndices, meshIndex); };
35 Вызывает dest.meshBlendShapeChannelMapping.removeIf(ignoredByLODConstraint)
36 Вызывает dest.meshBlendShapeChannelMapping.updateFrom(remappedIndices)
```

<a id="sym-54205"></a>

## dnac::MeshFilter::apply::__anon72d466ab0102

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/MeshFilter.cpp, строка 28 · function

```
dnac::MeshFilter::apply::__anon72d466ab0102(std::uint16_t value)
```

Лямбда AST · строки 28–28

```
28 Захват лямбды — [this]
28 Возвращает remappedIndices.at(value)
```

<a id="sym-54206"></a>

## dnac::MeshFilter::apply::__anon72d466ab0202

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/MeshFilter.cpp, строка 32 · function

```
dnac::MeshFilter::apply::__anon72d466ab0202(std::uint16_t meshIndex, std::uint16_t )
```

Лямбда AST · строки 32–34

```
32 Захват лямбды — [this]
33 Возвращает !extd::contains(passingIndices, meshIndex)
```

<a id="sym-54207"></a>

## dnac::MeshFilter::apply

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/MeshFilter.cpp, строка 39 · function

```
void dnac::MeshFilter::apply(RawMachineLearnedBehavior & dest)
```

AST · строки 39–43

```
41 Вызывает extd::filter(dest.neuralNetworkToMeshRegion.regionNames, extd::byPosition(passingIndices))
42 Вызывает extd::filter(dest.neuralNetworkToMeshRegion.indices, extd::byPosition(passingIndices))
```

<a id="sym-54208"></a>

## dnac::MeshFilter::passes

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/MeshFilter.cpp, строка 45 · function

```
bool dnac::MeshFilter::passes(std::uint16_t index) const
```

Возвращает результат extd::contains с аргументами passingIndices, index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–47

```
46 Возвращает extd::contains(passingIndices, index)
```

<a id="sym-54209"></a>

## dnac::MeshFilter::MeshFilter

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/MeshFilter.h, строка 16 · prototype

```
dnac::MeshFilter::MeshFilter(MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0055.md#sym-54202)

<a id="sym-54210"></a>

## dnac::MeshFilter::configure

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/MeshFilter.h, строка 17 · prototype

```
void dnac::MeshFilter::configure(std::uint16_t meshCount,UnorderedSet<std::uint16_t> allowedMeshIndices)
```

[Разбор связанной реализации](symbols-0055.md#sym-54203)

<a id="sym-54211"></a>

## dnac::MeshFilter::apply

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/MeshFilter.h, строка 18 · prototype

```
void dnac::MeshFilter::apply(RawDefinition & dest)
```

[Разбор связанной реализации](symbols-0055.md#sym-54204)

<a id="sym-54212"></a>

## dnac::MeshFilter::apply

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/MeshFilter.h, строка 19 · prototype

```
void dnac::MeshFilter::apply(RawMachineLearnedBehavior & dest)
```

[Разбор связанной реализации](symbols-0055.md#sym-54207)

<a id="sym-54213"></a>

## dnac::MeshFilter::passes

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/MeshFilter.h, строка 20 · prototype

```
bool dnac::MeshFilter::passes(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0055.md#sym-54208)

<a id="sym-54214"></a>

## dnac::remap

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/dna/filters/Remap.h, строка 11 · function

```
void dnac::remap(T originalCount,const UnorderedSet<T> & keptIndices,UnorderedMap<T,T> & mapping)
```

AST · строки 11–18

```
12 Цикл — for (T oldIndex{}, newIndex{}; oldIndex < originalCount; ++oldIndex)
13   Если (extd::contains(keptIndices, oldIndex))
14     Вызывает mapping.insert({oldIndex, newIndex})
15     Операция — ++newIndex
```

<a id="sym-54215"></a>

## dnac::BoundingBox::BoundingBox

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/types/BoundingBox.h, строка 24 · function

```
dnac::BoundingBox::BoundingBox(TIter begin,TIter end,float alpha)
```

AST · строки 24–37

```
24 Инициализирует — : min{std::numeric_limits<float>::max(), std::numeric_limits<float>::max()}, max{std::numeric_limits<float>::min(), std::numeric_limits<float>::min()}
28 Цикл — for (auto it = begin; it < end; it++)
29   Объявляет — const auto& vertex = *it;
30   Записывает в min[0] значение std::min(vertex[0], min[0])
31   Записывает в min[1] значение std::min(vertex[1], min[1])
32   Записывает в max[0] значение std::max(vertex[0], max[0])
33   Записывает в max[1] значение std::max(vertex[1], max[1])
35 Обновляет min операцией -= с alpha
36 Обновляет max операцией += с alpha
```

<a id="sym-54216"></a>

## dnac::BoundingBox::BoundingBox

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/types/BoundingBox.h, строка 40 · function

```
dnac::BoundingBox::BoundingBox(TContainer container,float alpha=defaultAlpha)
```

AST · строки 40–42

```
40 Инициализирует — : BoundingBox(std::begin(container), std::end(container), alpha)
41 Пустое тело функции.
```

<a id="sym-54217"></a>

## dnac::BoundingBox::contains

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/types/BoundingBox.h, строка 44 · function

```
bool dnac::BoundingBox::contains(fvec2 point) const
```

AST · строки 44–46

```
45 Возвращает point[0] >= min[0] && point[0] <= max[0] && point[1] >= min[1] && point[1] <= max[1]
```

<a id="sym-54218"></a>

## dnac::BoundingBox::distance

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/types/BoundingBox.h, строка 48 · function

```
float dnac::BoundingBox::distance(fvec2 point) const
```

AST · строки 48–52

```
49 Объявляет — const float dx = std::max({min[0] - point[0], 0.0f, point[0] - max[0]});
50 Объявляет — const float dy = std::max({min[1] - point[1], 0.0f, point[1] - max[1]});
51 Возвращает std::sqrt(dx * dx + dy * dy)
```

<a id="sym-54219"></a>

## dnac::BoundingBox::overlaps

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/types/BoundingBox.h, строка 54 · function

```
bool dnac::BoundingBox::overlaps(const BoundingBox & other) const
```

AST · строки 54–56

```
55 Возвращает (max[0] >= other.min[0] && other.max[0] >= min[0]) && (max[1] >= other.min[1] && other.max[1] >= min[1])
```

<a id="sym-54220"></a>

## dnac::BoundingBox::getMin

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/types/BoundingBox.h, строка 58 · function

```
fvec2 dnac::BoundingBox::getMin() const
```

AST · строки 58–60

```
59 Возвращает min
```

<a id="sym-54221"></a>

## dnac::BoundingBox::getMax

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/types/BoundingBox.h, строка 62 · function

```
fvec2 dnac::BoundingBox::getMax() const
```

AST · строки 62–64

```
63 Возвращает max
```

<a id="sym-54222"></a>

## dnac::Triangle::Triangle

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/types/Triangle.cpp, строка 7 · function

```
dnac::Triangle::Triangle(const fvec2 & a_,const fvec2 & b,const fvec2 & c)
```

AST · строки 7–15

```
7 Инициализирует — : a{a_}, v0{b - a}, v1{c - a}, d00{tdm::dot(v0, v0)}, d01{tdm::dot(v0, v1)}, d11{tdm::dot(v1, v1)}, denom{d00 * d11 - d01 * d01}
14 Пустое тело функции.
```

<a id="sym-54223"></a>

## dnac::Triangle::Triangle

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/types/Triangle.cpp, строка 17 · function

```
dnac::Triangle::Triangle(const std::array<fvec2,3> & vertices)
```

AST · строки 17–19

```
17 Инициализирует — : Triangle(vertices[0], vertices[1], vertices[2])
18 Пустое тело функции.
```

<a id="sym-54224"></a>

## dnac::Triangle::A

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/types/Triangle.cpp, строка 21 · function

```
fvec2 dnac::Triangle::A() const
```

AST · строки 21–23

```
22 Возвращает a
```

<a id="sym-54225"></a>

## dnac::Triangle::B

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/types/Triangle.cpp, строка 25 · function

```
fvec2 dnac::Triangle::B() const
```

AST · строки 25–27

```
26 Возвращает v0 + a
```

<a id="sym-54226"></a>

## dnac::Triangle::C

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/types/Triangle.cpp, строка 29 · function

```
fvec2 dnac::Triangle::C() const
```

AST · строки 29–31

```
30 Возвращает v1 + a
```

<a id="sym-54227"></a>

## dnac::Triangle::getBarycentricCoords

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/types/Triangle.cpp, строка 33 · function

```
fvec3 dnac::Triangle::getBarycentricCoords(const fvec2 & point) const
```

AST · строки 33–44

```
35 Объявляет — const fvec2 v2 = point - a;
37 Объявляет — const float d20 = tdm::dot(v2, v0);
38 Объявляет — const float d21 = tdm::dot(v2, v1);
40 Объявляет — const float v = (d11 * d20 - d01 * d21) / denom;
41 Объявляет — const float w = (d00 * d21 - d01 * d20) / denom;
42 Объявляет — const float u = 1.0f - v - w;
43 Возвращает {u, v, w}
```

<a id="sym-54228"></a>

## dnac::Triangle::Triangle

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/types/Triangle.h, строка 14 · prototype

```
dnac::Triangle::Triangle(const fvec2 & a,const fvec2 & b,const fvec2 & c)
```

[Разбор связанной реализации](symbols-0055.md#sym-54222)

<a id="sym-54229"></a>

## dnac::Triangle::Triangle

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/types/Triangle.h, строка 15 · prototype

```
dnac::Triangle::Triangle(const std::array<fvec2,3> & vertices)
```

[Разбор связанной реализации](symbols-0055.md#sym-54223)

<a id="sym-54230"></a>

## dnac::Triangle::getBarycentricCoords

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/types/Triangle.h, строка 17 · prototype

```
fvec3 dnac::Triangle::getBarycentricCoords(const fvec2 & point) const
```

[Разбор связанной реализации](symbols-0055.md#sym-54227)

<a id="sym-54231"></a>

## dnac::Triangle::A

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/types/Triangle.h, строка 19 · prototype

```
fvec2 dnac::Triangle::A() const
```

[Разбор связанной реализации](symbols-0055.md#sym-54224)

<a id="sym-54232"></a>

## dnac::Triangle::B

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/types/Triangle.h, строка 20 · prototype

```
fvec2 dnac::Triangle::B() const
```

[Разбор связанной реализации](symbols-0055.md#sym-54225)

<a id="sym-54233"></a>

## dnac::Triangle::C

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/types/Triangle.h, строка 21 · prototype

```
fvec2 dnac::Triangle::C() const
```

[Разбор связанной реализации](symbols-0055.md#sym-54226)

<a id="sym-54234"></a>

## dnac::UVBarycentricMapping::UVBarycentricMapping

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/types/UVBarycentricMapping.cpp, строка 7 · function

```
dnac::UVBarycentricMapping::UVBarycentricMapping(const std::function<ConstArrayView<std::uint32_t> (std::uint32_t)> & faceGetter,ConstArrayView<std::uint32_t> vertexPositionIndices,ConstArrayView<std::uint32_t> textureCoordinateUVIndices,ConstArrayView<float> Us,ConstArrayView<float> Vs,std::uint32_t faceCount,MemoryResource * memRes)
```

AST · строки 7–53

```
13 Инициализирует — : triangles{memRes}, trianglePositionIndices{memRes}
17 Объявляет — auto estimatedTriangleCount = static_cast<std::size_t>(static_cast<float>(faceCount) * 2.5f);
18 Вызывает triangles.reserve(estimatedTriangleCount)
19 Вызывает boundingBoxes.reserve(estimatedTriangleCount)
20 Вызывает trianglePositionIndices.reserve(estimatedTriangleCount)
22 Цикл — for (std::uint32_t fi = 0u; fi < faceCount; fi++)
23   Объявляет — auto face = faceGetter(fi);
24   Если (face.size() > 2)
25     Объявляет — const auto n = face.size();
26     Цикл — for (std::uint32_t i = 0; i < n - 2; ++i)
27       Цикл — for (std::uint32_t j = i + 1; j < n - 1; ++j)
28         Цикл — for (std::uint32_t k = j + 1; k < n; ++k)
29           Объявляет — const auto vli0 = face[i];
30           Объявляет — const auto vli1 = face[j];
31           Объявляет — const auto vli2 = face[k];
32           Объявляет — const std::array<std::uint32_t, 3> positionIndices{vertexPositionIndices[vli0], vertexPositionIndices[vli1], vertexPositionIndices[vli2]};
35           Объявляет — const auto uvIndex0 = textureCoordinateUVIndices[vli0];
36           Объявляет — const auto uvIndex1 = textureCoordinateUVIndices[vli1];
37           Объявляет — const auto uvIndex2 = textureCoordinateUVIndices[vli2];
39           Объявляет — const std::array<fvec2, 3> UVs = {fvec2{Us[uvIndex0], Vs[uvIndex0]}, fvec2{Us[uvIndex1], Vs[uvIndex1]}, fvec2{Us[uvIndex2], Vs[uvIndex2]}};
42           Вызывает triangles.emplace_back(UVs)
43           Вызывает boundingBoxes.emplace_back(UVs)
44           Вызывает trianglePositionIndices.emplace_back(positionIndices)
50 Вызывает triangles.shrink_to_fit()
51 Вызывает boundingBoxes.shrink_to_fit()
52 Вызывает trianglePositionIndices.shrink_to_fit()
```

<a id="sym-54235"></a>

## dnac::UVBarycentricMapping::getBarycentric

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/types/UVBarycentricMapping.cpp, строка 55 · function

```
UVBarycentricMapping::BarycentricPositionIndicesPair dnac::UVBarycentricMapping::getBarycentric(fvec2 uv) const
```

AST · строки 55–71

```
56 Объявляет — const auto isPointInsideTriangle = [](const fvec3& barycentricPoint) { return barycentricPoint[0] > 0.0f && barycentricPoint[1] > 0.0f && barycentricPoint[2] > 0.0f; };
59 Цикл — for (std::uint32_t i = 0; i < triangles.size(); i++)
60   Объявляет — const auto& triangle = triangles[i];
62   Если (boundingBoxes[i].contains(uv))
63     Объявляет — const auto barycentricPoint = triangle.getBarycentricCoords(uv);
64     Если (isPointInsideTriangle(barycentricPoint))
65       Возвращает BarycentricPositionIndicesPair{barycentricPoint, ConstArrayView<std::uint32_t>{trianglePositionIndices[i]}}
70 Возвращает {}
```

<a id="sym-54236"></a>

## dnac::UVBarycentricMapping::getBarycentric::__anone9c6471f0102

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/types/UVBarycentricMapping.cpp, строка 56 · function

```
dnac::UVBarycentricMapping::getBarycentric::__anone9c6471f0102(const fvec3& barycentricPoint)
```

Лямбда AST · строки 56–58

```
56 Захват лямбды — []
57 Возвращает barycentricPoint[0] > 0.0f && barycentricPoint[1] > 0.0f && barycentricPoint[2] > 0.0f
```

<a id="sym-54237"></a>

## dnac::UVBarycentricMapping::getTriangle

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/types/UVBarycentricMapping.cpp, строка 73 · function

```
const Triangle & dnac::UVBarycentricMapping::getTriangle(std::uint32_t index) const
```

Возвращает результат индексирования triangles значением index. Проверка допустимости индекса внутри оператора [] зависит от типа triangles.

Границы Ctags · строки 73–75

```
74 Возвращает triangles[index]
```

<a id="sym-54238"></a>

## dnac::UVBarycentricMapping::getTrianglePositionIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/types/UVBarycentricMapping.cpp, строка 77 · function

```
ConstArrayView<std::uint32_t> dnac::UVBarycentricMapping::getTrianglePositionIndices(std::uint32_t index) const
```

Возвращает результат индексирования trianglePositionIndices значением index. Проверка допустимости индекса внутри оператора [] зависит от типа trianglePositionIndices.

AST · строки 77–79

```
78 Возвращает trianglePositionIndices[index]
```

<a id="sym-54239"></a>

## dnac::UVBarycentricMapping::getBoundingBoxes

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/types/UVBarycentricMapping.cpp, строка 81 · function

```
ConstArrayView<BoundingBox> dnac::UVBarycentricMapping::getBoundingBoxes() const
```

AST · строки 81–83

```
82 Возвращает boundingBoxes
```

<a id="sym-54240"></a>

## dnac::UVBarycentricMapping::UVBarycentricMapping

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/types/UVBarycentricMapping.h, строка 17 · prototype

```
dnac::UVBarycentricMapping::UVBarycentricMapping(const std::function<ConstArrayView<std::uint32_t> (std::uint32_t)> & faceGetter,ConstArrayView<std::uint32_t> vertexPositionIndices,ConstArrayView<std::uint32_t> textureCoordinateUVIndices,ConstArrayView<float> Us,ConstArrayView<float> Vs,std::uint32_t faceCount,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0055.md#sym-54234)

<a id="sym-54241"></a>

## dnac::UVBarycentricMapping::getBarycentric

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/types/UVBarycentricMapping.h, строка 25 · prototype

```
BarycentricPositionIndicesPair dnac::UVBarycentricMapping::getBarycentric(fvec2 uv) const
```

[Разбор связанной реализации](symbols-0055.md#sym-54235)

<a id="sym-54242"></a>

## dnac::UVBarycentricMapping::getTriangle

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/types/UVBarycentricMapping.h, строка 26 · prototype

```
const Triangle & dnac::UVBarycentricMapping::getTriangle(std::uint32_t index) const
```

[Разбор связанной реализации](symbols-0055.md#sym-54237)

<a id="sym-54243"></a>

## dnac::UVBarycentricMapping::getTrianglePositionIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/types/UVBarycentricMapping.h, строка 27 · prototype

```
ConstArrayView<std::uint32_t> dnac::UVBarycentricMapping::getTrianglePositionIndices(std::uint32_t index) const
```

[Разбор связанной реализации](symbols-0055.md#sym-54238)

<a id="sym-54244"></a>

## dnac::UVBarycentricMapping::getBoundingBoxes

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/types/UVBarycentricMapping.h, строка 28 · prototype

```
ConstArrayView<BoundingBox> dnac::UVBarycentricMapping::getBoundingBoxes() const
```

[Разбор связанной реализации](symbols-0055.md#sym-54239)

<a id="sym-54245"></a>

## dnac::extractTranslationMatrix

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/Algorithm.h, строка 9 · function

```
fmat4 dnac::extractTranslationMatrix(const fmat4 & transformationMatrix)
```

AST · строки 9–15

```
10 Объявляет — auto t = fmat4::identity();
11 Записывает в t(3, 0) значение transformationMatrix(3, 0)
12 Записывает в t(3, 1) значение transformationMatrix(3, 1)
13 Записывает в t(3, 2) значение transformationMatrix(3, 2)
14 Возвращает t
```

<a id="sym-54246"></a>

## dnac::extractScaleVector

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/Algorithm.h, строка 17 · function

```
fvec3 dnac::extractScaleVector(const fmat4 & transformationMatrix)
```

AST · строки 17–23

```
18 Объявляет — const auto& m = transformationMatrix;
19 Объявляет — const float sx = fvec3{m(0, 0), m(0, 1), m(0, 2)}.length();
20 Объявляет — const float sy = fvec3{m(1, 0), m(1, 1), m(1, 2)}.length();
21 Объявляет — const float sz = fvec3{m(2, 0), m(2, 1), m(2, 2)}.length();
22 Возвращает {sx, sy, sz}
```

<a id="sym-54247"></a>

## dnac::extractRotationMatrix

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/Algorithm.h, строка 25 · function

```
fmat4 dnac::extractRotationMatrix(const fmat4 & transformationMatrix)
```

AST · строки 25–33

```
26 Объявляет — auto r = transformationMatrix;
27 Записывает в r(3, 0) значение 0.0f
28 Записывает в r(3, 1) значение 0.0f
29 Записывает в r(3, 2) значение 0.0f
30 Объявляет — const auto scale = tdm::scale(extractScaleVector(transformationMatrix));
31 Объявляет — const auto inverseScale = tdm::inverse(scale);
32 Возвращает inverseScale * r
```

<a id="sym-54248"></a>

## dnac::extractTranslationVector

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/Algorithm.h, строка 35 · function

```
fvec3 dnac::extractTranslationVector(const fmat4 & transformationMatrix)
```

AST · строки 35–37

```
36 Возвращает {transformationMatrix(3, 0), transformationMatrix(3, 1), transformationMatrix(3, 2)}
```

<a id="sym-54249"></a>

## dnac::extractRotationVector

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/Algorithm.h, строка 39 · function

```
frad3 dnac::extractRotationVector(const fmat4 & transformationMatrix)
```

AST · строки 39–59

```
40 Объявляет — frad3 angle{};
41 Объявляет — const auto r = extractRotationMatrix(transformationMatrix);
42 Объявляет — const auto r02 = r(0, 2);
43 Если (r02 < 1.0f)
44   Если (r02 > -1.0f)
45     Записывает в angle[0] значение tdm::frad{std::atan2(r(1, 2), r(2, 2))}
46     Записывает в angle[1] значение tdm::frad{std::asin(-r02)}
47     Записывает в angle[2] значение tdm::frad{std::atan2(r(0, 1), r(0, 0))}
48   Иначе
49     Записывает в angle[0] значение tdm::frad{std::atan2(-r(2, 1), r(1, 1))}
50     Записывает в angle[1] значение tdm::frad{static_cast<float>(tdm::pi() / 2.0f)}
51     Записывает в angle[2] значение tdm::frad{0}
53 Иначе
54   Записывает в angle[0] значение tdm::frad{-std::atan2(-r(2, 1), r(1, 1))}
55   Записывает в angle[1] значение tdm::frad{static_cast<float>(-tdm::pi() / 2.0f)}
56   Записывает в angle[2] значение tdm::frad{0}
58 Возвращает angle
```

<a id="sym-54250"></a>

## extd::clamp

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/Extd.h, строка 31 · function

```
T extd::clamp(T value,T low,T high)
```

AST · строки 31–33

```
32 Возвращает std::min(std::max(value, low), high)
```

<a id="sym-54251"></a>

## extd::roundUp

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/Extd.h, строка 36 · function

```
T extd::roundUp(T number,T multiple)
```

AST · строки 36–38

```
37 Возвращает static_cast<T>(((number + multiple - 1) / multiple) * multiple)
```

<a id="sym-54252"></a>

## extd::interpolate

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/Extd.h, строка 41 · function

```
T extd::interpolate(T a,T b,T weight)
```

AST · строки 41–43

```
42 Возвращает a * (static_cast<T>(1) - weight) + b * weight
```

<a id="sym-54253"></a>

## extd::contains

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/Extd.h, строка 46 · function

```
bool extd::contains(TInputIterator first,TInputIterator last,const T & value)
```

AST · строки 46–48

```
47 Возвращает std::find(first, last, value) != last
```

<a id="sym-54254"></a>

## extd::contains

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/Extd.h, строка 51 · function

```
bool extd::contains(const TContainer & container,const T & value)
```

AST · строки 51–53

```
52 Возвращает contains(std::begin(container), std::end(container), value)
```

<a id="sym-54255"></a>

## extd::contains

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/Extd.h, строка 56 · function

```
bool extd::contains(const std::set<T> & container,const T & value)
```

AST · строки 56–58

```
57 Возвращает container.find(value) != container.end()
```

<a id="sym-54256"></a>

## extd::filter

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/Extd.h, строка 61 · function

```
void extd::filter(std::vector<T,Args...> & source,Predicate pred)
```

AST · строки 61–69

```
62 Вызывает source.erase(std::remove_if(std::begin(source), std::end(source), [&source, &pred](const T& value) { const auto index = static_cast<std::size_t>(&value - &(source.front())); return !pred(value, index); }), source.end())
```

<a id="sym-54257"></a>

## extd::filter::__anon541112c80102

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/Extd.h, строка 64 · function

```
extd::filter::__anon541112c80102(const T& value)
```

Лямбда AST · строки 64–67

```
64 Захват лямбды — [&source, &pred]
65 Объявляет — const auto index = static_cast<std::size_t>(&value - &(source.front()));
66 Возвращает !pred(value, index)
```

<a id="sym-54258"></a>

## extd::filter

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/Extd.h, строка 72 · function

```
void extd::filter(TContainer & source,Predicate pred)
```

AST · строки 72–80

```
73 Операция — using value_type = typename TContainer::value_type;
74 Объявляет — auto newEnd = std::remove_if(std::begin(source), std::end(source), [&source, &pred](const value_type& value) { const auto index = static_cast<std::size_t>(&value - source.data()); return !pred(value, index); });
78 Объявляет — const auto newSize = static_cast<std::size_t>(std::distance(source.begin(), newEnd));
79 Вызывает source.resize(newSize)
```

<a id="sym-54259"></a>

## extd::filter::__anon541112c80202

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/Extd.h, строка 74 · function

```
extd::filter::__anon541112c80202(const value_type& value)
```

Лямбда AST · строки 74–77

```
74 Захват лямбды — [&source, &pred]
75 Объявляет — const auto index = static_cast<std::size_t>(&value - source.data());
76 Возвращает !pred(value, index)
```

<a id="sym-54260"></a>

## extd::impl::LUTFilter::LUTFilter

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/Extd.h, строка 92 · function

```
extd::impl::LUTFilter::LUTFilter(const TLUT & lut_)
```

AST · строки 92–94

```
92 Инициализирует — : lut{lut_}
93 Пустое тело функции.
```

<a id="sym-54261"></a>

## extd::impl::LUTFilter::operator ()

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/Extd.h, строка 97 · function

```
std::enable_if<ChosenStrategy==LUTStrategy::ByValue,bool>::type extd::impl::LUTFilter::operator ()(const T & value,std::size_t)
```

Возвращает результат contains с аргументами lut, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает contains(lut, value)
```

<a id="sym-54262"></a>

## extd::impl::LUTFilter::operator ()

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/Extd.h, строка 103 · function

```
std::enable_if<ChosenStrategy==LUTStrategy::ByPosition,bool>::type extd::impl::LUTFilter::operator ()(const T &,std::size_t index)
```

Возвращает результат contains с аргументами lut, index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает contains(lut, index)
```

<a id="sym-54263"></a>

## extd::byValue

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/Extd.h, строка 115 · function

```
impl::LUTFilter<TLookUpTable,impl::LUTStrategy::ByValue> extd::byValue(const TLookUpTable & lookUpTable)
```

AST · строки 115–117

```
116 Возвращает impl::LUTFilter<TLookUpTable, impl::LUTStrategy::ByValue>{lookUpTable}
```

<a id="sym-54264"></a>

## extd::byPosition

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/Extd.h, строка 120 · function

```
impl::LUTFilter<TLookUpTable,impl::LUTStrategy::ByPosition> extd::byPosition(const TLookUpTable & lookUpTable)
```

AST · строки 120–122

```
121 Возвращает impl::LUTFilter<TLookUpTable, impl::LUTStrategy::ByPosition>{lookUpTable}
```

<a id="sym-54265"></a>

## extd::minOf

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/Extd.h, строка 125 · function

```
TContainer::value_type extd::minOf(const TContainer & container,TComparator && comparator)
```

AST · строки 125–129

```
126 Операция — using ValueType = typename TContainer::value_type;
127 Объявляет — const auto it = std::min_element(container.begin(), container.end(), comparator);
128 Возвращает (it == container.end() ? ValueType{} : *it)
```

<a id="sym-54266"></a>

## extd::minOf

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/Extd.h, строка 132 · function

```
TContainer::value_type extd::minOf(const TContainer & container)
```

AST · строки 132–136

```
133 Операция — using ValueType = typename TContainer::value_type;
134 Объявляет — const auto compare = [](const ValueType& lhs, const ValueType& rhs) { return lhs < rhs; };
135 Возвращает minOf(container, compare)
```

<a id="sym-54267"></a>

## extd::minOf::__anon541112c80302

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/Extd.h, строка 134 · function

```
extd::minOf::__anon541112c80302(const ValueType& lhs, const ValueType& rhs)
```

Лямбда AST · строки 134–134

```
134 Захват лямбды — []
134 Возвращает lhs < rhs
```

<a id="sym-54268"></a>

## extd::maxOf

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/Extd.h, строка 139 · function

```
TContainer::value_type extd::maxOf(const TContainer & container,TComparator && comparator)
```

AST · строки 139–143

```
140 Операция — using ValueType = typename TContainer::value_type;
141 Объявляет — const auto it = std::max_element(container.begin(), container.end(), comparator);
142 Возвращает (it == container.end() ? ValueType{} : *it)
```

<a id="sym-54269"></a>

## extd::maxOf

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/Extd.h, строка 146 · function

```
TContainer::value_type extd::maxOf(const TContainer & container)
```

AST · строки 146–150

```
147 Операция — using ValueType = typename TContainer::value_type;
148 Объявляет — const auto compare = [](const ValueType& lhs, const ValueType& rhs) { return lhs < rhs; };
149 Возвращает maxOf(container, compare)
```

<a id="sym-54270"></a>

## extd::maxOf::__anon541112c80402

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/Extd.h, строка 148 · function

```
extd::maxOf::__anon541112c80402(const ValueType& lhs, const ValueType& rhs)
```

Лямбда AST · строки 148–148

```
148 Захват лямбды — []
148 Возвращает lhs < rhs
```

<a id="sym-54271"></a>

## extd::copy

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/Extd.h, строка 153 · function

```
void extd::copy(const TSource & source,TDestination & destination)
```

AST · строки 153–155

```
154 Вызывает std::copy(std::begin(source), std::end(source), std::back_inserter(destination))
```

<a id="sym-54272"></a>

## extd::copy

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/Extd.h, строка 158 · function

```
void extd::copy(av::ArrayView<T> source,av::ArrayView<U> destination)
```

AST · строки 158–170

```
159 Ветка препроцессора — #if defined(_MSC_VER) && !defined(__clang__) && (_MSC_VER < 1938)
160   Ветка препроцессора — #if (_MSC_VER >= 1900) && (__cplusplus >= 202002L)
161     Вызывает std::copy(source.begin(), source.end(), std::span{destination.data(), destination.size()}.begin())
162     Ветка препроцессора — #else
163       Если ((source.data() != nullptr) || (destination.data() != nullptr))
164         Вызывает std::copy(source.begin(), source.end(), stdext::make_checked_array_iterator(destination.data(), destination.size()))
167   Ветка препроцессора — #else
168     Вызывает std::copy(source.begin(), source.end(), destination.begin())
```

<a id="sym-54273"></a>

## extd::advanced

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/Extd.h, строка 173 · function

```
TIterator extd::advanced(TIterator source,TDistance distance)
```

AST · строки 173–176

```
174 Вызывает std::advance(source, static_cast<typename std::iterator_traits<TIterator>::difference_type>(distance))
175 Возвращает source
```

<a id="sym-54274"></a>

## extd::advanceWhile

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/Extd.h, строка 179 · function

```
std::iterator_traits<TIterator>::difference_type extd::advanceWhile(TIterator & it,const TIterator & end,Predicate pred)
```

AST · строки 179–185

```
180 Объявляет — const auto start = it;
181 Цикл с условием — while (it != end && pred(*it))
182   Операция — ++it
184 Возвращает std::distance(start, it)
```

<a id="sym-54275"></a>

## dnac::formatString

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/FormatString.h, строка 10 · function

```
String<char> dnac::formatString(MemoryResource * memRes,const char * format,Args &&...args)
```

AST · строки 10–26

```
11 Объявляет — String<char> result{memRes};
12 Вызывает result.resize(1024)
13 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
14   Операция — #pragma GCC diagnostic push
15   Операция — #pragma GCC diagnostic ignored "-Wformat-security"
18 Объявляет — const auto neededSize = snprintf(nullptr, 0ul, format, args...) + 1;
19 Объявляет — const auto size = std::min(result.size(), static_cast<std::size_t>(neededSize));
20 Вызывает snprintf(&result[0], size, format, args...)
21 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
22   Операция — #pragma GCC diagnostic pop
24 Вызывает result.resize(size)
25 Возвращает result
```

<a id="sym-54276"></a>

## dnac::operator &

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/ScopedEnumEx.h, строка 10 · function

```
std::enable_if<std::is_enum<TEnum>::value,TEnum>::type dnac::operator &(TEnum lhs,TEnum rhs)
```

AST · строки 10–13

```
11 Операция — using Underlying = typename std::underlying_type<TEnum>::type;
12 Возвращает static_cast<TEnum>(static_cast<Underlying>(lhs) & static_cast<Underlying>(rhs))
```

<a id="sym-54277"></a>

## dnac::operator |

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/ScopedEnumEx.h, строка 16 · function

```
std::enable_if<std::is_enum<TEnum>::value,TEnum>::type dnac::operator |(TEnum lhs,TEnum rhs)
```

AST · строки 16–19

```
17 Операция — using Underlying = typename std::underlying_type<TEnum>::type;
18 Возвращает static_cast<TEnum>(static_cast<Underlying>(lhs) | static_cast<Underlying>(rhs))
```

<a id="sym-54278"></a>

## dnac::operator ^

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/ScopedEnumEx.h, строка 22 · function

```
std::enable_if<std::is_enum<TEnum>::value,TEnum>::type dnac::operator ^(TEnum lhs,TEnum rhs)
```

AST · строки 22–25

```
23 Операция — using Underlying = typename std::underlying_type<TEnum>::type;
24 Возвращает static_cast<TEnum>(static_cast<Underlying>(lhs) ^ static_cast<Underlying>(rhs))
```

<a id="sym-54279"></a>

## dnac::operator ~

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/ScopedEnumEx.h, строка 28 · function

```
std::enable_if<std::is_enum<TEnum>::value,TEnum>::type dnac::operator ~(TEnum value)
```

AST · строки 28–31

```
29 Операция — using Underlying = typename std::underlying_type<TEnum>::type;
30 Возвращает static_cast<TEnum>(~static_cast<Underlying>(value))
```

<a id="sym-54280"></a>

## dnac::operator &=

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/ScopedEnumEx.h, строка 34 · function

```
std::enable_if<std::is_enum<TEnum>::value,TEnum>::type dnac::operator &=(TEnum & lhs,TEnum rhs)
```

AST · строки 34–36

```
35 Возвращает lhs = (lhs & rhs)
```

<a id="sym-54281"></a>

## dnac::operator |=

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/ScopedEnumEx.h, строка 39 · function

```
std::enable_if<std::is_enum<TEnum>::value,TEnum>::type dnac::operator |=(TEnum & lhs,TEnum rhs)
```

AST · строки 39–41

```
40 Возвращает lhs = (lhs | rhs)
```

<a id="sym-54282"></a>

## dnac::operator ^=

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/ScopedEnumEx.h, строка 44 · function

```
std::enable_if<std::is_enum<TEnum>::value,TEnum>::type dnac::operator ^=(TEnum & lhs,TEnum rhs)
```

AST · строки 44–46

```
45 Возвращает lhs = (lhs ^ rhs)
```

<a id="sym-54283"></a>

## dnac::contains

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/utils/ScopedEnumEx.h, строка 49 · function

```
std::enable_if<std::is_enum<TEnum>::value,bool>::type dnac::contains(TEnum lhs,TEnum rhs)
```

AST · строки 49–51

```
50 Возвращает (lhs & rhs) == rhs
```

<a id="sym-54284"></a>

## dnac::VersionInfo::getMajorVersion

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/version/DNACVersionInfo.cpp, строка 20 · function

```
int dnac::VersionInfo::getMajorVersion()
```

AST · строки 20–22

```
21 Возвращает majorVersion
```

<a id="sym-54285"></a>

## dnac::VersionInfo::getMinorVersion

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/version/DNACVersionInfo.cpp, строка 24 · function

```
int dnac::VersionInfo::getMinorVersion()
```

AST · строки 24–26

```
25 Возвращает minorVersion
```

<a id="sym-54286"></a>

## dnac::VersionInfo::getPatchVersion

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/version/DNACVersionInfo.cpp, строка 28 · function

```
int dnac::VersionInfo::getPatchVersion()
```

AST · строки 28–30

```
29 Возвращает patchVersion
```

<a id="sym-54287"></a>

## dnac::VersionInfo::getVersionString

Plugins/Animation/DNACalib/Source/DNACalibLib/Private/dnacalib/version/DNACVersionInfo.cpp, строка 32 · function

```
StringView dnac::VersionInfo::getVersionString()
```

AST · строки 32–34

```
33 Возвращает {versionString, std::strlen(versionString)}
```

<a id="sym-54288"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/DNACalibLib.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDNACalibLib,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-54289"></a>

## FDNACalibLib::StartupModule

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/DNACalibLib.h, строка 15 · prototype

```
void FDNACalibLib::StartupModule()
```

[Разбор связанной реализации](symbols-0053.md#sym-52747)

<a id="sym-54290"></a>

## FDNACalibLib::ShutdownModule

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/DNACalibLib.h, строка 16 · prototype

```
void FDNACalibLib::ShutdownModule()
```

[Разбор связанной реализации](symbols-0053.md#sym-52748)

<a id="sym-54291"></a>

## dnac::Command::~Command

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/Command.h, строка 18 · prototype

```
dnac::Command::~Command()
```

[Разбор связанной реализации](symbols-0053.md#sym-52749)

<a id="sym-54292"></a>

## dnac::Command::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/Command.h, строка 19 · prototype

```
void dnac::Command::run(DNACalibDNAReader * output)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-54293"></a>

## dnac::CalculateMeshLowerLODsCommand::CalculateMeshLowerLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/CalculateMeshLowerLODsCommand.h, строка 21 · prototype

```
DNACAPI dnac::CalculateMeshLowerLODsCommand::CalculateMeshLowerLODsCommand(MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54294"></a>

## dnac::CalculateMeshLowerLODsCommand::CalculateMeshLowerLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/CalculateMeshLowerLODsCommand.h, строка 23 · prototype

```
DNACAPI dnac::CalculateMeshLowerLODsCommand::CalculateMeshLowerLODsCommand(std::uint16_t meshIndex,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54295"></a>

## dnac::CalculateMeshLowerLODsCommand::~CalculateMeshLowerLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/CalculateMeshLowerLODsCommand.h, строка 25 · prototype

```
DNACAPI dnac::CalculateMeshLowerLODsCommand::~CalculateMeshLowerLODsCommand()
```

Реализация для этой записи пока не установлена.

<a id="sym-54296"></a>

## dnac::CalculateMeshLowerLODsCommand::CalculateMeshLowerLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/CalculateMeshLowerLODsCommand.h, строка 27 · prototype

```
dnac::CalculateMeshLowerLODsCommand::CalculateMeshLowerLODsCommand(const CalculateMeshLowerLODsCommand &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-54297"></a>

## dnac::CalculateMeshLowerLODsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/CalculateMeshLowerLODsCommand.h, строка 28 · prototype

```
CalculateMeshLowerLODsCommand & dnac::CalculateMeshLowerLODsCommand::operator =(const CalculateMeshLowerLODsCommand &)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-54298"></a>

## dnac::CalculateMeshLowerLODsCommand::CalculateMeshLowerLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/CalculateMeshLowerLODsCommand.h, строка 30 · prototype

```
DNACAPI dnac::CalculateMeshLowerLODsCommand::CalculateMeshLowerLODsCommand(CalculateMeshLowerLODsCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54299"></a>

## dnac::CalculateMeshLowerLODsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/CalculateMeshLowerLODsCommand.h, строка 31 · prototype

```
DNACAPI CalculateMeshLowerLODsCommand & dnac::CalculateMeshLowerLODsCommand::operator =(CalculateMeshLowerLODsCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54300"></a>

## dnac::CalculateMeshLowerLODsCommand::setMeshIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/CalculateMeshLowerLODsCommand.h, строка 38 · prototype

```
DNACAPI void dnac::CalculateMeshLowerLODsCommand::setMeshIndex(std::uint16_t meshIndex)
```

Комментарий исходника

```
@brief Method for setting the index of the mesh to calculate lower LOD meshes from.
@param meshIndex
The index of the mesh.
```

<a id="sym-54301"></a>

## dnac::CalculateMeshLowerLODsCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/CalculateMeshLowerLODsCommand.h, строка 40 · prototype

```
DNACAPI void dnac::CalculateMeshLowerLODsCommand::run(DNACalibDNAReader * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-54302"></a>

## dnac::ClearBlendShapesCommand::ClearBlendShapesCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ClearBlendShapesCommand.h, строка 22 · prototype

```
DNACAPI dnac::ClearBlendShapesCommand::ClearBlendShapesCommand(MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54303"></a>

## dnac::ClearBlendShapesCommand::~ClearBlendShapesCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ClearBlendShapesCommand.h, строка 24 · prototype

```
DNACAPI dnac::ClearBlendShapesCommand::~ClearBlendShapesCommand()
```

Реализация для этой записи пока не установлена.

<a id="sym-54304"></a>

## dnac::ClearBlendShapesCommand::ClearBlendShapesCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ClearBlendShapesCommand.h, строка 26 · prototype

```
dnac::ClearBlendShapesCommand::ClearBlendShapesCommand(const ClearBlendShapesCommand &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-54305"></a>

## dnac::ClearBlendShapesCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ClearBlendShapesCommand.h, строка 27 · prototype

```
ClearBlendShapesCommand & dnac::ClearBlendShapesCommand::operator =(const ClearBlendShapesCommand &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-54306"></a>

## dnac::ClearBlendShapesCommand::ClearBlendShapesCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ClearBlendShapesCommand.h, строка 29 · prototype

```
DNACAPI dnac::ClearBlendShapesCommand::ClearBlendShapesCommand(ClearBlendShapesCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54307"></a>

## dnac::ClearBlendShapesCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ClearBlendShapesCommand.h, строка 30 · prototype

```
DNACAPI ClearBlendShapesCommand & dnac::ClearBlendShapesCommand::operator =(ClearBlendShapesCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54308"></a>

## dnac::ClearBlendShapesCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ClearBlendShapesCommand.h, строка 32 · prototype

```
DNACAPI void dnac::ClearBlendShapesCommand::run(DNACalibDNAReader * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-54309"></a>

## dnac::CommandSequence::CommandSequence

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/CommandSequence.h, строка 22 · prototype

```
DNACAPI dnac::CommandSequence::CommandSequence(MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54310"></a>

## dnac::CommandSequence::~CommandSequence

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/CommandSequence.h, строка 24 · prototype

```
DNACAPI dnac::CommandSequence::~CommandSequence()
```

Реализация для этой записи пока не установлена.

<a id="sym-54311"></a>

## dnac::CommandSequence::CommandSequence

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/CommandSequence.h, строка 26 · prototype

```
dnac::CommandSequence::CommandSequence(const CommandSequence &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-54312"></a>

## dnac::CommandSequence::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/CommandSequence.h, строка 27 · prototype

```
CommandSequence & dnac::CommandSequence::operator =(const CommandSequence &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-54313"></a>

## dnac::CommandSequence::CommandSequence

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/CommandSequence.h, строка 29 · prototype

```
DNACAPI dnac::CommandSequence::CommandSequence(CommandSequence &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54314"></a>

## dnac::CommandSequence::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/CommandSequence.h, строка 30 · prototype

```
DNACAPI CommandSequence & dnac::CommandSequence::operator =(CommandSequence &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54315"></a>

## dnac::CommandSequence::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/CommandSequence.h, строка 32 · prototype

```
DNACAPI void dnac::CommandSequence::run(DNACalibDNAReader * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-54316"></a>

## dnac::CommandSequence::add

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/CommandSequence.h, строка 39 · prototype

```
DNACAPI void dnac::CommandSequence::add(Command * command)
```

Комментарий исходника

```
@brief Method for adding a command to a sequence of commands to run.
@param command
The command to add.
```

<a id="sym-54317"></a>

## dnac::CommandSequence::add

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/CommandSequence.h, строка 46 · prototype

```
DNACAPI void dnac::CommandSequence::add(ArrayView<Command> commands)
```

Комментарий исходника

```
@brief Method for adding multiple commands to a sequence of commands to run.
@param commands
The commands to add.
```

<a id="sym-54318"></a>

## dnac::CommandSequence::add

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/CommandSequence.h, строка 49 · function

```
void dnac::CommandSequence::add(Commands...commands)
```

AST · строки 49–55

```
50 Операция — static_assert(sizeof...(commands) > 0, "At least one command must be passed.");
51 Объявляет — Command* commandList[] = {commands...};
52 Перебор — for (auto cmd : commandList)
53   Вызывает add(cmd)
```

<a id="sym-54319"></a>

## dnac::CommandSequence::remove

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/CommandSequence.h, строка 62 · prototype

```
DNACAPI void dnac::CommandSequence::remove(Command * command)
```

Комментарий исходника

```
@brief Method for removing a command from the sequence of commands to run.
@param command
The command to remove.
```

<a id="sym-54320"></a>

## dnac::CommandSequence::remove

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/CommandSequence.h, строка 69 · prototype

```
DNACAPI void dnac::CommandSequence::remove(ArrayView<Command> commands)
```

Комментарий исходника

```
@brief Method for removing an array of commands from the sequence of commands to run.
@param commands
The commands to remove.
```

<a id="sym-54321"></a>

## dnac::CommandSequence::remove

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/CommandSequence.h, строка 72 · function

```
void dnac::CommandSequence::remove(Commands...commands)
```

AST · строки 72–78

```
73 Операция — static_assert(sizeof...(commands) > 0, "At least one command must be passed.");
74 Объявляет — Command* commandList[] = {commands...};
75 Перебор — for (auto cmd : commandList)
76   Вызывает remove(cmd)
```

<a id="sym-54322"></a>

## dnac::CommandSequence::contains

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/CommandSequence.h, строка 85 · prototype

```
DNACAPI bool dnac::CommandSequence::contains(Command * command) const
```

Комментарий исходника

```
@brief Method for checking if the provided command is part of the command sequence.
@param command
The command to check.
```

<a id="sym-54323"></a>

## dnac::CommandSequence::size

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/CommandSequence.h, строка 90 · prototype

```
DNACAPI std::size_t dnac::CommandSequence::size() const
```

Комментарий исходника

```
@brief Number of commands in command sequence.
```

<a id="sym-54324"></a>

## dnac::ConditionalCommand::ConditionalCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ConditionalCommand.h, строка 21 · function

```
dnac::ConditionalCommand::ConditionalCommand()
```

AST · строки 21–24

```
21 Инициализирует — : command{nullptr}, condition{}
23 Пустое тело функции.
```

<a id="sym-54325"></a>

## dnac::ConditionalCommand::ConditionalCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ConditionalCommand.h, строка 26 · function

```
dnac::ConditionalCommand::ConditionalCommand(CommandType * command_,ConditionType condition_)
```

AST · строки 26–29

```
26 Инициализирует — : command{command_}, condition{condition_}
28 Пустое тело функции.
```

<a id="sym-54326"></a>

## dnac::ConditionalCommand::~ConditionalCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ConditionalCommand.h, строка 31 · prototype

```
dnac::ConditionalCommand::~ConditionalCommand()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-54327"></a>

## dnac::ConditionalCommand::ConditionalCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ConditionalCommand.h, строка 33 · prototype

```
dnac::ConditionalCommand::ConditionalCommand(const ConditionalCommand &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-54328"></a>

## dnac::ConditionalCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ConditionalCommand.h, строка 34 · prototype

```
ConditionalCommand & dnac::ConditionalCommand::operator =(const ConditionalCommand &)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-54329"></a>

## dnac::ConditionalCommand::ConditionalCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ConditionalCommand.h, строка 36 · prototype

```
dnac::ConditionalCommand::ConditionalCommand(ConditionalCommand &&)
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-54330"></a>

## dnac::ConditionalCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ConditionalCommand.h, строка 37 · prototype

```
ConditionalCommand & dnac::ConditionalCommand::operator =(ConditionalCommand &&)
```

Явное объявление · строки 37–37

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-54331"></a>

## dnac::ConditionalCommand::setCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ConditionalCommand.h, строка 44 · function

```
void dnac::ConditionalCommand::setCommand(Command * command_)
```

Выполняет присваивание command из command_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–46

```
45 Записывает в command значение command_
```

<a id="sym-54332"></a>

## dnac::ConditionalCommand::setCondition

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ConditionalCommand.h, строка 53 · function

```
void dnac::ConditionalCommand::setCondition(ConditionType condition_)
```

Выполняет присваивание condition из condition_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–55

```
54 Записывает в condition значение condition_
```

<a id="sym-54333"></a>

## dnac::ConditionalCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ConditionalCommand.h, строка 57 · function

```
void dnac::ConditionalCommand::run(DNACalibDNAReader * output)
```

AST · строки 57–61

```
58 Если (command && condition(command, output))
59   Вызывает command->run(output)
```

<a id="sym-54334"></a>

## dnac::makeConditional

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ConditionalCommand.h, строка 69 · function

```
ConditionalCommand<TCommand,TCondition> dnac::makeConditional(TCommand * command,TCondition condition)
```

AST · строки 69–71

```
70 Возвращает ConditionalCommand<TCommand, TCondition>{command, condition}
```

<a id="sym-54335"></a>

## dnac::ConvertUnitsCommand::ConvertUnitsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ConvertUnitsCommand.h, строка 18 · prototype

```
DNACAPI dnac::ConvertUnitsCommand::ConvertUnitsCommand(MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54336"></a>

## dnac::ConvertUnitsCommand::ConvertUnitsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ConvertUnitsCommand.h, строка 19 · prototype

```
DNACAPI dnac::ConvertUnitsCommand::ConvertUnitsCommand(TranslationUnit translationUnit,RotationUnit rotationUnit,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54337"></a>

## dnac::ConvertUnitsCommand::~ConvertUnitsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ConvertUnitsCommand.h, строка 23 · prototype

```
DNACAPI dnac::ConvertUnitsCommand::~ConvertUnitsCommand()
```

Реализация для этой записи пока не установлена.

<a id="sym-54338"></a>

## dnac::ConvertUnitsCommand::ConvertUnitsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ConvertUnitsCommand.h, строка 25 · prototype

```
dnac::ConvertUnitsCommand::ConvertUnitsCommand(const ConvertUnitsCommand &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-54339"></a>

## dnac::ConvertUnitsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ConvertUnitsCommand.h, строка 26 · prototype

```
ConvertUnitsCommand & dnac::ConvertUnitsCommand::operator =(const ConvertUnitsCommand &)
```

Явное объявление · строки 26–26

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-54340"></a>

## dnac::ConvertUnitsCommand::ConvertUnitsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ConvertUnitsCommand.h, строка 28 · prototype

```
DNACAPI dnac::ConvertUnitsCommand::ConvertUnitsCommand(ConvertUnitsCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54341"></a>

## dnac::ConvertUnitsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ConvertUnitsCommand.h, строка 29 · prototype

```
DNACAPI ConvertUnitsCommand & dnac::ConvertUnitsCommand::operator =(ConvertUnitsCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54342"></a>

## dnac::ConvertUnitsCommand::setTranslationUnit

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ConvertUnitsCommand.h, строка 31 · prototype

```
DNACAPI void dnac::ConvertUnitsCommand::setTranslationUnit(TranslationUnit translationUnit)
```

Реализация для этой записи пока не установлена.

<a id="sym-54343"></a>

## dnac::ConvertUnitsCommand::setRotationUnit

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ConvertUnitsCommand.h, строка 32 · prototype

```
DNACAPI void dnac::ConvertUnitsCommand::setRotationUnit(RotationUnit rotationUnit)
```

Реализация для этой записи пока не установлена.

<a id="sym-54344"></a>

## dnac::ConvertUnitsCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ConvertUnitsCommand.h, строка 33 · prototype

```
DNACAPI void dnac::ConvertUnitsCommand::run(DNACalibDNAReader * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-54345"></a>

## dnac::PruneBlendShapeTargetsCommand::PruneBlendShapeTargetsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/PruneBlendShapeTargetsCommand.h, строка 21 · prototype

```
DNACAPI dnac::PruneBlendShapeTargetsCommand::PruneBlendShapeTargetsCommand(MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54346"></a>

## dnac::PruneBlendShapeTargetsCommand::PruneBlendShapeTargetsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/PruneBlendShapeTargetsCommand.h, строка 22 · prototype

```
DNACAPI dnac::PruneBlendShapeTargetsCommand::PruneBlendShapeTargetsCommand(float threshold,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54347"></a>

## dnac::PruneBlendShapeTargetsCommand::~PruneBlendShapeTargetsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/PruneBlendShapeTargetsCommand.h, строка 24 · prototype

```
DNACAPI dnac::PruneBlendShapeTargetsCommand::~PruneBlendShapeTargetsCommand()
```

Реализация для этой записи пока не установлена.

<a id="sym-54348"></a>

## dnac::PruneBlendShapeTargetsCommand::PruneBlendShapeTargetsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/PruneBlendShapeTargetsCommand.h, строка 26 · prototype

```
dnac::PruneBlendShapeTargetsCommand::PruneBlendShapeTargetsCommand(const PruneBlendShapeTargetsCommand &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-54349"></a>

## dnac::PruneBlendShapeTargetsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/PruneBlendShapeTargetsCommand.h, строка 27 · prototype

```
PruneBlendShapeTargetsCommand & dnac::PruneBlendShapeTargetsCommand::operator =(const PruneBlendShapeTargetsCommand &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-54350"></a>

## dnac::PruneBlendShapeTargetsCommand::PruneBlendShapeTargetsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/PruneBlendShapeTargetsCommand.h, строка 29 · prototype

```
DNACAPI dnac::PruneBlendShapeTargetsCommand::PruneBlendShapeTargetsCommand(PruneBlendShapeTargetsCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54351"></a>

## dnac::PruneBlendShapeTargetsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/PruneBlendShapeTargetsCommand.h, строка 30 · prototype

```
DNACAPI PruneBlendShapeTargetsCommand & dnac::PruneBlendShapeTargetsCommand::operator =(PruneBlendShapeTargetsCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54352"></a>

## dnac::PruneBlendShapeTargetsCommand::setThreshold

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/PruneBlendShapeTargetsCommand.h, строка 37 · prototype

```
DNACAPI void dnac::PruneBlendShapeTargetsCommand::setThreshold(float threshold)
```

Комментарий исходника

```
@brief Method for setting the threshold for pruning blend shape target deltas.
@param threshold
The threshold to use.
```

<a id="sym-54353"></a>

## dnac::PruneBlendShapeTargetsCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/PruneBlendShapeTargetsCommand.h, строка 38 · prototype

```
DNACAPI void dnac::PruneBlendShapeTargetsCommand::run(DNACalibDNAReader * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-54354"></a>

## dnac::RemoveAnimatedMapCommand::RemoveAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveAnimatedMapCommand.h, строка 20 · prototype

```
DNACAPI dnac::RemoveAnimatedMapCommand::RemoveAnimatedMapCommand(MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54355"></a>

## dnac::RemoveAnimatedMapCommand::RemoveAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveAnimatedMapCommand.h, строка 21 · prototype

```
DNACAPI dnac::RemoveAnimatedMapCommand::RemoveAnimatedMapCommand(std::uint16_t animatedMapIndex,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54356"></a>

## dnac::RemoveAnimatedMapCommand::RemoveAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveAnimatedMapCommand.h, строка 22 · prototype

```
DNACAPI dnac::RemoveAnimatedMapCommand::RemoveAnimatedMapCommand(ConstArrayView<std::uint16_t> animatedMapIndices,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54357"></a>

## dnac::RemoveAnimatedMapCommand::~RemoveAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveAnimatedMapCommand.h, строка 24 · prototype

```
DNACAPI dnac::RemoveAnimatedMapCommand::~RemoveAnimatedMapCommand()
```

Реализация для этой записи пока не установлена.

<a id="sym-54358"></a>

## dnac::RemoveAnimatedMapCommand::RemoveAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveAnimatedMapCommand.h, строка 26 · prototype

```
dnac::RemoveAnimatedMapCommand::RemoveAnimatedMapCommand(const RemoveAnimatedMapCommand &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-54359"></a>

## dnac::RemoveAnimatedMapCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveAnimatedMapCommand.h, строка 27 · prototype

```
RemoveAnimatedMapCommand & dnac::RemoveAnimatedMapCommand::operator =(const RemoveAnimatedMapCommand &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-54360"></a>

## dnac::RemoveAnimatedMapCommand::RemoveAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveAnimatedMapCommand.h, строка 29 · prototype

```
DNACAPI dnac::RemoveAnimatedMapCommand::RemoveAnimatedMapCommand(RemoveAnimatedMapCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54361"></a>

## dnac::RemoveAnimatedMapCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveAnimatedMapCommand.h, строка 30 · prototype

```
DNACAPI RemoveAnimatedMapCommand & dnac::RemoveAnimatedMapCommand::operator =(RemoveAnimatedMapCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54362"></a>

## dnac::RemoveAnimatedMapCommand::setAnimatedMapIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveAnimatedMapCommand.h, строка 39 · prototype

```
DNACAPI void dnac::RemoveAnimatedMapCommand::setAnimatedMapIndex(std::uint16_t animatedMapIndex)
```

Комментарий исходника

```
@brief Method for setting the index of the animated map to remove.
@param animatedMapIndex
The index of the animated map.
@note Call to either setter overwrites previous setter calls. When running the command, the last set animated map(s) will
be removed.
```

<a id="sym-54363"></a>

## dnac::RemoveAnimatedMapCommand::setAnimatedMapIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveAnimatedMapCommand.h, строка 47 · prototype

```
DNACAPI void dnac::RemoveAnimatedMapCommand::setAnimatedMapIndices(ConstArrayView<std::uint16_t> animatedMapIndices)
```

Комментарий исходника

```
@brief Method for setting the indices of animated maps to remove.
@param animatedMapIndices
The animated map indices.
@note Call to either setter overwrites previous setter calls. When running the command, the last set animated map(s) will
be removed.
```

<a id="sym-54364"></a>

## dnac::RemoveAnimatedMapCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveAnimatedMapCommand.h, строка 48 · prototype

```
DNACAPI void dnac::RemoveAnimatedMapCommand::run(DNACalibDNAReader * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-54365"></a>

## dnac::RemoveBlendShapeCommand::RemoveBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveBlendShapeCommand.h, строка 20 · prototype

```
DNACAPI dnac::RemoveBlendShapeCommand::RemoveBlendShapeCommand(MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54366"></a>

## dnac::RemoveBlendShapeCommand::RemoveBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveBlendShapeCommand.h, строка 21 · prototype

```
DNACAPI dnac::RemoveBlendShapeCommand::RemoveBlendShapeCommand(std::uint16_t blendShapeIndex,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54367"></a>

## dnac::RemoveBlendShapeCommand::RemoveBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveBlendShapeCommand.h, строка 22 · prototype

```
DNACAPI dnac::RemoveBlendShapeCommand::RemoveBlendShapeCommand(ConstArrayView<std::uint16_t> blendShapeIndices,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54368"></a>

## dnac::RemoveBlendShapeCommand::~RemoveBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveBlendShapeCommand.h, строка 24 · prototype

```
DNACAPI dnac::RemoveBlendShapeCommand::~RemoveBlendShapeCommand()
```

Реализация для этой записи пока не установлена.

<a id="sym-54369"></a>

## dnac::RemoveBlendShapeCommand::RemoveBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveBlendShapeCommand.h, строка 26 · prototype

```
dnac::RemoveBlendShapeCommand::RemoveBlendShapeCommand(const RemoveBlendShapeCommand &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-54370"></a>

## dnac::RemoveBlendShapeCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveBlendShapeCommand.h, строка 27 · prototype

```
RemoveBlendShapeCommand & dnac::RemoveBlendShapeCommand::operator =(const RemoveBlendShapeCommand &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-54371"></a>

## dnac::RemoveBlendShapeCommand::RemoveBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveBlendShapeCommand.h, строка 29 · prototype

```
DNACAPI dnac::RemoveBlendShapeCommand::RemoveBlendShapeCommand(RemoveBlendShapeCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54372"></a>

## dnac::RemoveBlendShapeCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveBlendShapeCommand.h, строка 30 · prototype

```
DNACAPI RemoveBlendShapeCommand & dnac::RemoveBlendShapeCommand::operator =(RemoveBlendShapeCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54373"></a>

## dnac::RemoveBlendShapeCommand::setBlendShapeIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveBlendShapeCommand.h, строка 39 · prototype

```
DNACAPI void dnac::RemoveBlendShapeCommand::setBlendShapeIndex(std::uint16_t blendShapeIndex)
```

Комментарий исходника

```
@brief Method for setting the index of the blend shape to remove.
@param blendShapeIndex
The index of the blend shape.
@note Call to either setter overwrites previous setter calls. When running the command, the last set blend shape(s) will
be removed.
```

<a id="sym-54374"></a>

## dnac::RemoveBlendShapeCommand::setBlendShapeIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveBlendShapeCommand.h, строка 47 · prototype

```
DNACAPI void dnac::RemoveBlendShapeCommand::setBlendShapeIndices(ConstArrayView<std::uint16_t> blendShapeIndices)
```

Комментарий исходника

```
@brief Method for setting the indices of blend shapes to remove.
@param blendShapeIndices
The blend shape indices.
@note Call to either setter overwrites previous setter calls. When running the command, the last set blend shape(s) will
be removed.
```

<a id="sym-54375"></a>

## dnac::RemoveBlendShapeCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveBlendShapeCommand.h, строка 48 · prototype

```
DNACAPI void dnac::RemoveBlendShapeCommand::run(DNACalibDNAReader * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-54376"></a>

## dnac::RemoveJointAnimationCommand::RemoveJointAnimationCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveJointAnimationCommand.h, строка 20 · prototype

```
DNACAPI dnac::RemoveJointAnimationCommand::RemoveJointAnimationCommand(MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54377"></a>

## dnac::RemoveJointAnimationCommand::RemoveJointAnimationCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveJointAnimationCommand.h, строка 21 · prototype

```
DNACAPI dnac::RemoveJointAnimationCommand::RemoveJointAnimationCommand(std::uint16_t jointIndex,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54378"></a>

## dnac::RemoveJointAnimationCommand::RemoveJointAnimationCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveJointAnimationCommand.h, строка 22 · prototype

```
DNACAPI dnac::RemoveJointAnimationCommand::RemoveJointAnimationCommand(ConstArrayView<std::uint16_t> jointIndices,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54379"></a>

## dnac::RemoveJointAnimationCommand::~RemoveJointAnimationCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveJointAnimationCommand.h, строка 24 · prototype

```
DNACAPI dnac::RemoveJointAnimationCommand::~RemoveJointAnimationCommand()
```

Реализация для этой записи пока не установлена.

<a id="sym-54380"></a>

## dnac::RemoveJointAnimationCommand::RemoveJointAnimationCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveJointAnimationCommand.h, строка 26 · prototype

```
dnac::RemoveJointAnimationCommand::RemoveJointAnimationCommand(const RemoveJointAnimationCommand &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-54381"></a>

## dnac::RemoveJointAnimationCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveJointAnimationCommand.h, строка 27 · prototype

```
RemoveJointAnimationCommand & dnac::RemoveJointAnimationCommand::operator =(const RemoveJointAnimationCommand &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-54382"></a>

## dnac::RemoveJointAnimationCommand::RemoveJointAnimationCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveJointAnimationCommand.h, строка 29 · prototype

```
DNACAPI dnac::RemoveJointAnimationCommand::RemoveJointAnimationCommand(RemoveJointAnimationCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54383"></a>

## dnac::RemoveJointAnimationCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveJointAnimationCommand.h, строка 30 · prototype

```
DNACAPI RemoveJointAnimationCommand & dnac::RemoveJointAnimationCommand::operator =(RemoveJointAnimationCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54384"></a>

## dnac::RemoveJointAnimationCommand::setJointIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveJointAnimationCommand.h, строка 39 · prototype

```
DNACAPI void dnac::RemoveJointAnimationCommand::setJointIndex(std::uint16_t jointIndex)
```

Комментарий исходника

```
@brief Method for setting the index of a joint whose animation data to remove.
@param jointIndex
The index of the joint.
@note Call to either setter overwrites previous setter calls. When running the command, the last set joint animation(s)
will be removed.
```

<a id="sym-54385"></a>

## dnac::RemoveJointAnimationCommand::setJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveJointAnimationCommand.h, строка 47 · prototype

```
DNACAPI void dnac::RemoveJointAnimationCommand::setJointIndices(ConstArrayView<std::uint16_t> jointIndices)
```

Комментарий исходника

```
@brief Method for setting the indices of joints whose animation data to remove.
@param jointIndices
The joint indices.
@note Call to either setter overwrites previous setter calls. When running the command, the last set joint animation(s)
will be removed.
```

<a id="sym-54386"></a>

## dnac::RemoveJointAnimationCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveJointAnimationCommand.h, строка 48 · prototype

```
DNACAPI void dnac::RemoveJointAnimationCommand::run(DNACalibDNAReader * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-54387"></a>

## dnac::RemoveJointCommand::RemoveJointCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveJointCommand.h, строка 20 · prototype

```
DNACAPI dnac::RemoveJointCommand::RemoveJointCommand(MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54388"></a>

## dnac::RemoveJointCommand::RemoveJointCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveJointCommand.h, строка 21 · prototype

```
DNACAPI dnac::RemoveJointCommand::RemoveJointCommand(std::uint16_t jointIndex,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54389"></a>

## dnac::RemoveJointCommand::RemoveJointCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveJointCommand.h, строка 22 · prototype

```
DNACAPI dnac::RemoveJointCommand::RemoveJointCommand(ConstArrayView<std::uint16_t> jointIndices,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54390"></a>

## dnac::RemoveJointCommand::~RemoveJointCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveJointCommand.h, строка 24 · prototype

```
DNACAPI dnac::RemoveJointCommand::~RemoveJointCommand()
```

Реализация для этой записи пока не установлена.

<a id="sym-54391"></a>

## dnac::RemoveJointCommand::RemoveJointCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveJointCommand.h, строка 26 · prototype

```
dnac::RemoveJointCommand::RemoveJointCommand(const RemoveJointCommand &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-54392"></a>

## dnac::RemoveJointCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveJointCommand.h, строка 27 · prototype

```
RemoveJointCommand & dnac::RemoveJointCommand::operator =(const RemoveJointCommand &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-54393"></a>

## dnac::RemoveJointCommand::RemoveJointCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveJointCommand.h, строка 29 · prototype

```
DNACAPI dnac::RemoveJointCommand::RemoveJointCommand(RemoveJointCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54394"></a>

## dnac::RemoveJointCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveJointCommand.h, строка 30 · prototype

```
DNACAPI RemoveJointCommand & dnac::RemoveJointCommand::operator =(RemoveJointCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54395"></a>

## dnac::RemoveJointCommand::setJointIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveJointCommand.h, строка 39 · prototype

```
DNACAPI void dnac::RemoveJointCommand::setJointIndex(std::uint16_t jointIndex)
```

Комментарий исходника

```
@brief Method for setting the index of the joint to remove.
@param jointIndex
The index of the joint.
@note Call to either setter overwrites previous setter calls. When running the command, the last set joint(s) will be
removed.
```

<a id="sym-54396"></a>

## dnac::RemoveJointCommand::setJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveJointCommand.h, строка 47 · prototype

```
DNACAPI void dnac::RemoveJointCommand::setJointIndices(ConstArrayView<std::uint16_t> jointIndices)
```

Комментарий исходника

```
@brief Method for setting the indices of joints to remove.
@param jointIndices
The joint indices.
@note Call to either setter overwrites previous setter calls. When running the command, the last set joint(s) will be
removed.
```

<a id="sym-54397"></a>

## dnac::RemoveJointCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveJointCommand.h, строка 48 · prototype

```
DNACAPI void dnac::RemoveJointCommand::run(DNACalibDNAReader * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-54398"></a>

## dnac::RemoveMeshCommand::RemoveMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveMeshCommand.h, строка 20 · prototype

```
DNACAPI dnac::RemoveMeshCommand::RemoveMeshCommand(MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54399"></a>

## dnac::RemoveMeshCommand::RemoveMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveMeshCommand.h, строка 21 · prototype

```
DNACAPI dnac::RemoveMeshCommand::RemoveMeshCommand(std::uint16_t meshIndex,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54400"></a>

## dnac::RemoveMeshCommand::RemoveMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveMeshCommand.h, строка 22 · prototype

```
DNACAPI dnac::RemoveMeshCommand::RemoveMeshCommand(ConstArrayView<std::uint16_t> meshIndices,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54401"></a>

## dnac::RemoveMeshCommand::~RemoveMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveMeshCommand.h, строка 24 · prototype

```
DNACAPI dnac::RemoveMeshCommand::~RemoveMeshCommand()
```

Реализация для этой записи пока не установлена.

<a id="sym-54402"></a>

## dnac::RemoveMeshCommand::RemoveMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveMeshCommand.h, строка 26 · prototype

```
dnac::RemoveMeshCommand::RemoveMeshCommand(const RemoveMeshCommand &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-54403"></a>

## dnac::RemoveMeshCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveMeshCommand.h, строка 27 · prototype

```
RemoveMeshCommand & dnac::RemoveMeshCommand::operator =(const RemoveMeshCommand &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-54404"></a>

## dnac::RemoveMeshCommand::RemoveMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveMeshCommand.h, строка 29 · prototype

```
DNACAPI dnac::RemoveMeshCommand::RemoveMeshCommand(RemoveMeshCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54405"></a>

## dnac::RemoveMeshCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveMeshCommand.h, строка 30 · prototype

```
DNACAPI RemoveMeshCommand & dnac::RemoveMeshCommand::operator =(RemoveMeshCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54406"></a>

## dnac::RemoveMeshCommand::setMeshIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveMeshCommand.h, строка 37 · prototype

```
DNACAPI void dnac::RemoveMeshCommand::setMeshIndex(std::uint16_t meshIndex)
```

Комментарий исходника

```
@brief Method for setting the index of the mesh to remove.
@param meshIndex
The index of the mesh.
```

<a id="sym-54407"></a>

## dnac::RemoveMeshCommand::setMeshIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveMeshCommand.h, строка 45 · prototype

```
DNACAPI void dnac::RemoveMeshCommand::setMeshIndices(ConstArrayView<std::uint16_t> meshIndices)
```

Комментарий исходника

```
@brief Method for setting the indices of meshes to remove.
@param meshIndices
The mesh indices.
@note Call to either setter overwrites previous setter calls. When running the command, the last set mesh(es) will be
removed.
```

<a id="sym-54408"></a>

## dnac::RemoveMeshCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RemoveMeshCommand.h, строка 47 · prototype

```
DNACAPI void dnac::RemoveMeshCommand::run(DNACalibDNAReader * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-54409"></a>

## dnac::RenameAnimatedMapCommand::RenameAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameAnimatedMapCommand.h, строка 20 · prototype

```
DNACAPI dnac::RenameAnimatedMapCommand::RenameAnimatedMapCommand(MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54410"></a>

## dnac::RenameAnimatedMapCommand::RenameAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameAnimatedMapCommand.h, строка 21 · prototype

```
DNACAPI dnac::RenameAnimatedMapCommand::RenameAnimatedMapCommand(std::uint16_t animatedMapIndex,const char * newName,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54411"></a>

## dnac::RenameAnimatedMapCommand::RenameAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameAnimatedMapCommand.h, строка 22 · prototype

```
DNACAPI dnac::RenameAnimatedMapCommand::RenameAnimatedMapCommand(const char * oldName,const char * newName,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54412"></a>

## dnac::RenameAnimatedMapCommand::~RenameAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameAnimatedMapCommand.h, строка 24 · prototype

```
DNACAPI dnac::RenameAnimatedMapCommand::~RenameAnimatedMapCommand()
```

Реализация для этой записи пока не установлена.

<a id="sym-54413"></a>

## dnac::RenameAnimatedMapCommand::RenameAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameAnimatedMapCommand.h, строка 26 · prototype

```
dnac::RenameAnimatedMapCommand::RenameAnimatedMapCommand(const RenameAnimatedMapCommand &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-54414"></a>

## dnac::RenameAnimatedMapCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameAnimatedMapCommand.h, строка 27 · prototype

```
RenameAnimatedMapCommand & dnac::RenameAnimatedMapCommand::operator =(const RenameAnimatedMapCommand &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-54415"></a>

## dnac::RenameAnimatedMapCommand::RenameAnimatedMapCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameAnimatedMapCommand.h, строка 29 · prototype

```
DNACAPI dnac::RenameAnimatedMapCommand::RenameAnimatedMapCommand(RenameAnimatedMapCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54416"></a>

## dnac::RenameAnimatedMapCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameAnimatedMapCommand.h, строка 30 · prototype

```
DNACAPI RenameAnimatedMapCommand & dnac::RenameAnimatedMapCommand::operator =(RenameAnimatedMapCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54417"></a>

## dnac::RenameAnimatedMapCommand::setName

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameAnimatedMapCommand.h, строка 39 · prototype

```
DNACAPI void dnac::RenameAnimatedMapCommand::setName(std::uint16_t animatedMapIndex,const char * newName)
```

Комментарий исходника

```
@brief Method for setting a new name for animated map with given index.
@param animatedMapIndex
The index of the animated map whose name to change.
@param newName
The new name for the animated map.
```

<a id="sym-54418"></a>

## dnac::RenameAnimatedMapCommand::setName

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameAnimatedMapCommand.h, строка 50 · prototype

```
DNACAPI void dnac::RenameAnimatedMapCommand::setName(const char * oldName,const char * newName)
```

Комментарий исходника

```
@brief Method for setting a new name for animated map with given name.
@note
The renaming will not happen if there is no animated map with given current name.
@param oldName
The current name of the animated map whose name to change.
@param newName
The new name for the animated map.
```

<a id="sym-54419"></a>

## dnac::RenameAnimatedMapCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameAnimatedMapCommand.h, строка 51 · prototype

```
DNACAPI void dnac::RenameAnimatedMapCommand::run(DNACalibDNAReader * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-54420"></a>

## dnac::RenameBlendShapeCommand::RenameBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameBlendShapeCommand.h, строка 20 · prototype

```
DNACAPI dnac::RenameBlendShapeCommand::RenameBlendShapeCommand(MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54421"></a>

## dnac::RenameBlendShapeCommand::RenameBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameBlendShapeCommand.h, строка 21 · prototype

```
DNACAPI dnac::RenameBlendShapeCommand::RenameBlendShapeCommand(std::uint16_t blendShapeIndex,const char * newName,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54422"></a>

## dnac::RenameBlendShapeCommand::RenameBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameBlendShapeCommand.h, строка 22 · prototype

```
DNACAPI dnac::RenameBlendShapeCommand::RenameBlendShapeCommand(const char * oldName,const char * newName,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54423"></a>

## dnac::RenameBlendShapeCommand::~RenameBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameBlendShapeCommand.h, строка 24 · prototype

```
DNACAPI dnac::RenameBlendShapeCommand::~RenameBlendShapeCommand()
```

Реализация для этой записи пока не установлена.

<a id="sym-54424"></a>

## dnac::RenameBlendShapeCommand::RenameBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameBlendShapeCommand.h, строка 26 · prototype

```
dnac::RenameBlendShapeCommand::RenameBlendShapeCommand(const RenameBlendShapeCommand &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-54425"></a>

## dnac::RenameBlendShapeCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameBlendShapeCommand.h, строка 27 · prototype

```
RenameBlendShapeCommand & dnac::RenameBlendShapeCommand::operator =(const RenameBlendShapeCommand &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-54426"></a>

## dnac::RenameBlendShapeCommand::RenameBlendShapeCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameBlendShapeCommand.h, строка 29 · prototype

```
DNACAPI dnac::RenameBlendShapeCommand::RenameBlendShapeCommand(RenameBlendShapeCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54427"></a>

## dnac::RenameBlendShapeCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameBlendShapeCommand.h, строка 30 · prototype

```
DNACAPI RenameBlendShapeCommand & dnac::RenameBlendShapeCommand::operator =(RenameBlendShapeCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54428"></a>

## dnac::RenameBlendShapeCommand::setName

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameBlendShapeCommand.h, строка 39 · prototype

```
DNACAPI void dnac::RenameBlendShapeCommand::setName(std::uint16_t blendShapeIndex,const char * newName)
```

Комментарий исходника

```
@brief Method for setting a new name for blend shape channel with given index.
@param blendShapeIndex
The index of the blend shape channel whose name to change.
@param newName
The new name for the blend shape channel.
```

<a id="sym-54429"></a>

## dnac::RenameBlendShapeCommand::setName

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameBlendShapeCommand.h, строка 50 · prototype

```
DNACAPI void dnac::RenameBlendShapeCommand::setName(const char * oldName,const char * newName)
```

Комментарий исходника

```
@brief Method for setting a new name for blend shape channel with given name.
@note
The renaming will not happen if there is no blend shape channel with given current name.
@param oldName
The current name of the blend shape channel whose name to change.
@param newName
The new name for the blend shape channel.
```

<a id="sym-54430"></a>

## dnac::RenameBlendShapeCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameBlendShapeCommand.h, строка 51 · prototype

```
DNACAPI void dnac::RenameBlendShapeCommand::run(DNACalibDNAReader * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-54431"></a>

## dnac::RenameJointCommand::RenameJointCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameJointCommand.h, строка 20 · prototype

```
DNACAPI dnac::RenameJointCommand::RenameJointCommand(MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54432"></a>

## dnac::RenameJointCommand::RenameJointCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameJointCommand.h, строка 21 · prototype

```
DNACAPI dnac::RenameJointCommand::RenameJointCommand(std::uint16_t jointIndex,const char * newName,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54433"></a>

## dnac::RenameJointCommand::RenameJointCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameJointCommand.h, строка 22 · prototype

```
DNACAPI dnac::RenameJointCommand::RenameJointCommand(const char * oldName,const char * newName,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54434"></a>

## dnac::RenameJointCommand::~RenameJointCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameJointCommand.h, строка 24 · prototype

```
DNACAPI dnac::RenameJointCommand::~RenameJointCommand()
```

Реализация для этой записи пока не установлена.

<a id="sym-54435"></a>

## dnac::RenameJointCommand::RenameJointCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameJointCommand.h, строка 26 · prototype

```
dnac::RenameJointCommand::RenameJointCommand(const RenameJointCommand &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-54436"></a>

## dnac::RenameJointCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameJointCommand.h, строка 27 · prototype

```
RenameJointCommand & dnac::RenameJointCommand::operator =(const RenameJointCommand &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-54437"></a>

## dnac::RenameJointCommand::RenameJointCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameJointCommand.h, строка 29 · prototype

```
DNACAPI dnac::RenameJointCommand::RenameJointCommand(RenameJointCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54438"></a>

## dnac::RenameJointCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameJointCommand.h, строка 30 · prototype

```
DNACAPI RenameJointCommand & dnac::RenameJointCommand::operator =(RenameJointCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54439"></a>

## dnac::RenameJointCommand::setName

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameJointCommand.h, строка 39 · prototype

```
DNACAPI void dnac::RenameJointCommand::setName(std::uint16_t jointIndex,const char * newName)
```

Комментарий исходника

```
@brief Method for setting a new name for joint with given index.
@param jointIndex
The index of the joint whose name to change.
@param newName
The new name for the joint.
```

<a id="sym-54440"></a>

## dnac::RenameJointCommand::setName

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameJointCommand.h, строка 50 · prototype

```
DNACAPI void dnac::RenameJointCommand::setName(const char * oldName,const char * newName)
```

Комментарий исходника

```
@brief Method for setting a new name for joint with given name.
@note
The renaming will not happen if there is no joint with given current name.
@param oldName
The current name of the joint whose name to change.
@param newName
The new name for the joint.
```

<a id="sym-54441"></a>

## dnac::RenameJointCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameJointCommand.h, строка 51 · prototype

```
DNACAPI void dnac::RenameJointCommand::run(DNACalibDNAReader * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-54442"></a>

## dnac::RenameMeshCommand::RenameMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameMeshCommand.h, строка 20 · prototype

```
DNACAPI dnac::RenameMeshCommand::RenameMeshCommand(MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54443"></a>

## dnac::RenameMeshCommand::RenameMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameMeshCommand.h, строка 21 · prototype

```
DNACAPI dnac::RenameMeshCommand::RenameMeshCommand(std::uint16_t meshIndex,const char * newName,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54444"></a>

## dnac::RenameMeshCommand::RenameMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameMeshCommand.h, строка 22 · prototype

```
DNACAPI dnac::RenameMeshCommand::RenameMeshCommand(const char * oldName,const char * newName,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54445"></a>

## dnac::RenameMeshCommand::~RenameMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameMeshCommand.h, строка 24 · prototype

```
DNACAPI dnac::RenameMeshCommand::~RenameMeshCommand()
```

Реализация для этой записи пока не установлена.

<a id="sym-54446"></a>

## dnac::RenameMeshCommand::RenameMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameMeshCommand.h, строка 26 · prototype

```
dnac::RenameMeshCommand::RenameMeshCommand(const RenameMeshCommand &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-54447"></a>

## dnac::RenameMeshCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameMeshCommand.h, строка 27 · prototype

```
RenameMeshCommand & dnac::RenameMeshCommand::operator =(const RenameMeshCommand &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-54448"></a>

## dnac::RenameMeshCommand::RenameMeshCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameMeshCommand.h, строка 29 · prototype

```
DNACAPI dnac::RenameMeshCommand::RenameMeshCommand(RenameMeshCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54449"></a>

## dnac::RenameMeshCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameMeshCommand.h, строка 30 · prototype

```
DNACAPI RenameMeshCommand & dnac::RenameMeshCommand::operator =(RenameMeshCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54450"></a>

## dnac::RenameMeshCommand::setName

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameMeshCommand.h, строка 39 · prototype

```
DNACAPI void dnac::RenameMeshCommand::setName(std::uint16_t meshIndex,const char * newName)
```

Комментарий исходника

```
@brief Method for setting a new name for mesh with given index.
@param meshIndex
The index of the mesh whose name to change.
@param newName
The new name for the mesh.
```

<a id="sym-54451"></a>

## dnac::RenameMeshCommand::setName

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameMeshCommand.h, строка 50 · prototype

```
DNACAPI void dnac::RenameMeshCommand::setName(const char * oldName,const char * newName)
```

Комментарий исходника

```
@brief Method for setting a new name for mesh with given name.
@note
The renaming will not happen if there is no mesh with given current name.
@param oldName
The current name of the mesh whose name to change.
@param newName
The new name for the mesh.
```

<a id="sym-54452"></a>

## dnac::RenameMeshCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RenameMeshCommand.h, строка 51 · prototype

```
DNACAPI void dnac::RenameMeshCommand::run(DNACalibDNAReader * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-54453"></a>

## dnac::RotateCommand::RotateCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RotateCommand.h, строка 23 · prototype

```
DNACAPI dnac::RotateCommand::RotateCommand(MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54454"></a>

## dnac::RotateCommand::RotateCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RotateCommand.h, строка 24 · prototype

```
DNACAPI dnac::RotateCommand::RotateCommand(Vector3 degrees,Vector3 origin,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54455"></a>

## dnac::RotateCommand::~RotateCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RotateCommand.h, строка 26 · prototype

```
DNACAPI dnac::RotateCommand::~RotateCommand()
```

Реализация для этой записи пока не установлена.

<a id="sym-54456"></a>

## dnac::RotateCommand::RotateCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RotateCommand.h, строка 28 · prototype

```
dnac::RotateCommand::RotateCommand(const RotateCommand &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-54457"></a>

## dnac::RotateCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RotateCommand.h, строка 29 · prototype

```
RotateCommand & dnac::RotateCommand::operator =(const RotateCommand &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-54458"></a>

## dnac::RotateCommand::RotateCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RotateCommand.h, строка 31 · prototype

```
DNACAPI dnac::RotateCommand::RotateCommand(RotateCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54459"></a>

## dnac::RotateCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RotateCommand.h, строка 32 · prototype

```
DNACAPI RotateCommand & dnac::RotateCommand::operator =(RotateCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54460"></a>

## dnac::RotateCommand::setRotation

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RotateCommand.h, строка 39 · prototype

```
DNACAPI void dnac::RotateCommand::setRotation(Vector3 degrees)
```

Комментарий исходника

```
@brief Method for setting the rotation angles.
@param degrees
Rotation angles in degrees.
```

<a id="sym-54461"></a>

## dnac::RotateCommand::setOrigin

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RotateCommand.h, строка 46 · prototype

```
DNACAPI void dnac::RotateCommand::setOrigin(Vector3 origin)
```

Комментарий исходника

```
@brief Method for setting the rotation origin.
@param origin
Origin coordinates.
```

<a id="sym-54462"></a>

## dnac::RotateCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/RotateCommand.h, строка 47 · prototype

```
DNACAPI void dnac::RotateCommand::run(DNACalibDNAReader * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-54463"></a>

## dnac::ScaleCommand::ScaleCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ScaleCommand.h, строка 20 · prototype

```
DNACAPI dnac::ScaleCommand::ScaleCommand(MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54464"></a>

## dnac::ScaleCommand::ScaleCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ScaleCommand.h, строка 21 · prototype

```
DNACAPI dnac::ScaleCommand::ScaleCommand(float scale,Vector3 origin,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54465"></a>

## dnac::ScaleCommand::~ScaleCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ScaleCommand.h, строка 23 · prototype

```
DNACAPI dnac::ScaleCommand::~ScaleCommand()
```

Реализация для этой записи пока не установлена.

<a id="sym-54466"></a>

## dnac::ScaleCommand::ScaleCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ScaleCommand.h, строка 25 · prototype

```
dnac::ScaleCommand::ScaleCommand(const ScaleCommand &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-54467"></a>

## dnac::ScaleCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ScaleCommand.h, строка 26 · prototype

```
ScaleCommand & dnac::ScaleCommand::operator =(const ScaleCommand &)
```

Явное объявление · строки 26–26

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-54468"></a>

## dnac::ScaleCommand::ScaleCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ScaleCommand.h, строка 28 · prototype

```
DNACAPI dnac::ScaleCommand::ScaleCommand(ScaleCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54469"></a>

## dnac::ScaleCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ScaleCommand.h, строка 29 · prototype

```
DNACAPI ScaleCommand & dnac::ScaleCommand::operator =(ScaleCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54470"></a>

## dnac::ScaleCommand::setScale

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ScaleCommand.h, строка 36 · prototype

```
DNACAPI void dnac::ScaleCommand::setScale(float scale)
```

Комментарий исходника

```
@brief Method for setting the scale factor to multiply with.
@param scale
Scale factor.
```

<a id="sym-54471"></a>

## dnac::ScaleCommand::setOrigin

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ScaleCommand.h, строка 44 · prototype

```
DNACAPI void dnac::ScaleCommand::setOrigin(Vector3 origin)
```

Комментарий исходника

```
@brief Method for setting the origin.
@note The origin is used to properly scale position values (vertex positions and neutral joint translations).
@param origin
Origin coordinates.
```

<a id="sym-54472"></a>

## dnac::ScaleCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/ScaleCommand.h, строка 45 · prototype

```
DNACAPI void dnac::ScaleCommand::run(DNACalibDNAReader * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-54473"></a>

## dnac::SetBlendShapeTargetDeltasCommand::SetBlendShapeTargetDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetBlendShapeTargetDeltasCommand.h, строка 27 · prototype

```
DNACAPI dnac::SetBlendShapeTargetDeltasCommand::SetBlendShapeTargetDeltasCommand(MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54474"></a>

## dnac::SetBlendShapeTargetDeltasCommand::SetBlendShapeTargetDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetBlendShapeTargetDeltasCommand.h, строка 28 · prototype

```
DNACAPI dnac::SetBlendShapeTargetDeltasCommand::SetBlendShapeTargetDeltasCommand(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,ConstArrayView<Vector3> deltas,ConstArrayView<std::uint32_t> vertexIndices,VectorOperation operation,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54475"></a>

## dnac::SetBlendShapeTargetDeltasCommand::SetBlendShapeTargetDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetBlendShapeTargetDeltasCommand.h, строка 34 · prototype

```
DNACAPI dnac::SetBlendShapeTargetDeltasCommand::SetBlendShapeTargetDeltasCommand(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,ConstArrayView<float> xs,ConstArrayView<float> ys,ConstArrayView<float> zs,ConstArrayView<std::uint32_t> vertexIndices,VectorOperation operation,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54476"></a>

## dnac::SetBlendShapeTargetDeltasCommand::SetBlendShapeTargetDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetBlendShapeTargetDeltasCommand.h, строка 42 · prototype

```
DNACAPI dnac::SetBlendShapeTargetDeltasCommand::SetBlendShapeTargetDeltasCommand(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,ConstArrayView<Vector3> deltas,ConstArrayView<std::uint32_t> vertexIndices,ConstArrayView<float> masks,VectorOperation operation,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54477"></a>

## dnac::SetBlendShapeTargetDeltasCommand::SetBlendShapeTargetDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetBlendShapeTargetDeltasCommand.h, строка 49 · prototype

```
DNACAPI dnac::SetBlendShapeTargetDeltasCommand::SetBlendShapeTargetDeltasCommand(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,ConstArrayView<float> xs,ConstArrayView<float> ys,ConstArrayView<float> zs,ConstArrayView<std::uint32_t> vertexIndices,ConstArrayView<float> masks,VectorOperation operation,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54478"></a>

## dnac::SetBlendShapeTargetDeltasCommand::~SetBlendShapeTargetDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetBlendShapeTargetDeltasCommand.h, строка 59 · prototype

```
DNACAPI dnac::SetBlendShapeTargetDeltasCommand::~SetBlendShapeTargetDeltasCommand()
```

Реализация для этой записи пока не установлена.

<a id="sym-54479"></a>

## dnac::SetBlendShapeTargetDeltasCommand::SetBlendShapeTargetDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetBlendShapeTargetDeltasCommand.h, строка 61 · prototype

```
dnac::SetBlendShapeTargetDeltasCommand::SetBlendShapeTargetDeltasCommand(const SetBlendShapeTargetDeltasCommand &)
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-54480"></a>

## dnac::SetBlendShapeTargetDeltasCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetBlendShapeTargetDeltasCommand.h, строка 62 · prototype

```
SetBlendShapeTargetDeltasCommand & dnac::SetBlendShapeTargetDeltasCommand::operator =(const SetBlendShapeTargetDeltasCommand &)
```

Явное объявление · строки 62–62

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-54481"></a>

## dnac::SetBlendShapeTargetDeltasCommand::SetBlendShapeTargetDeltasCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetBlendShapeTargetDeltasCommand.h, строка 64 · prototype

```
DNACAPI dnac::SetBlendShapeTargetDeltasCommand::SetBlendShapeTargetDeltasCommand(SetBlendShapeTargetDeltasCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54482"></a>

## dnac::SetBlendShapeTargetDeltasCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetBlendShapeTargetDeltasCommand.h, строка 65 · prototype

```
DNACAPI SetBlendShapeTargetDeltasCommand & dnac::SetBlendShapeTargetDeltasCommand::operator =(SetBlendShapeTargetDeltasCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54483"></a>

## dnac::SetBlendShapeTargetDeltasCommand::setMeshIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetBlendShapeTargetDeltasCommand.h, строка 72 · prototype

```
DNACAPI void dnac::SetBlendShapeTargetDeltasCommand::setMeshIndex(std::uint16_t meshIndex)
```

Комментарий исходника

```
@brief Method for setting the index of the mesh whose blend shape target to change.
@param meshIndex
The mesh index.
```

<a id="sym-54484"></a>

## dnac::SetBlendShapeTargetDeltasCommand::setBlendShapeTargetIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetBlendShapeTargetDeltasCommand.h, строка 78 · prototype

```
DNACAPI void dnac::SetBlendShapeTargetDeltasCommand::setBlendShapeTargetIndex(std::uint16_t blendShapeTargetIndex)
```

Комментарий исходника

```
@brief Method for setting the index of the blend shape target to change.
@param blendShapeTargetIndex
The blend shape target index.
```

<a id="sym-54485"></a>

## dnac::SetBlendShapeTargetDeltasCommand::setDeltas

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetBlendShapeTargetDeltasCommand.h, строка 85 · prototype

```
DNACAPI void dnac::SetBlendShapeTargetDeltasCommand::setDeltas(ConstArrayView<Vector3> deltas)
```

Комментарий исходника

```
@brief Method for setting the values used to calculate new deltas for blend shape target.
@param deltas
The values used in calculation.
```

<a id="sym-54486"></a>

## dnac::SetBlendShapeTargetDeltasCommand::setDeltas

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetBlendShapeTargetDeltasCommand.h, строка 96 · prototype

```
DNACAPI void dnac::SetBlendShapeTargetDeltasCommand::setDeltas(ConstArrayView<float> xs,ConstArrayView<float> ys,ConstArrayView<float> zs)
```

Комментарий исходника

```
@brief Method for setting the values used to calculate new deltas for blend shape target.
@param xs
The X values for each delta.
@param ys
The Y values for each delta.
@param zs
The Z values for each delta.
```

<a id="sym-54487"></a>

## dnac::SetBlendShapeTargetDeltasCommand::setVertexIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetBlendShapeTargetDeltasCommand.h, строка 103 · prototype

```
DNACAPI void dnac::SetBlendShapeTargetDeltasCommand::setVertexIndices(ConstArrayView<std::uint32_t> vertexIndices)
```

Комментарий исходника

```
@brief Method for setting the vertex indices that correspond to new deltas.
@param vertexIndices
The vertexIndices.
```

<a id="sym-54488"></a>

## dnac::SetBlendShapeTargetDeltasCommand::setMasks

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetBlendShapeTargetDeltasCommand.h, строка 112 · prototype

```
DNACAPI void dnac::SetBlendShapeTargetDeltasCommand::setMasks(ConstArrayView<float> masks)
```

Комментарий исходника

```
@brief Method for setting masks used to calculate new deltas for blend shape target.
@note
If no masks are set, default weight value of 1 is used for each delta.
@param masks
The weights for each delta.
```

<a id="sym-54489"></a>

## dnac::SetBlendShapeTargetDeltasCommand::setOperation

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetBlendShapeTargetDeltasCommand.h, строка 129 · prototype

```
DNACAPI void dnac::SetBlendShapeTargetDeltasCommand::setOperation(VectorOperation operation)
```

Комментарий исходника

```
@brief Method for setting the type of operation used to calculate new deltas for blend shape target.
@note
Available operations are: Interpolate, Add, Subtract and Multiply. Each delta is calculated based on the provided
operation type in the following way:

Interpolate: \f$newValue = previousValue * (1 - weight) + setValue * weight\f$\n
Add: \f$newValue = previousValue + (setValue * weight)\f$\n
Subtract: \f$newValue = previousValue - (setValue * weight)\f$\n
Multiply: \f$newValue = previousValue * (setValue * weight)\f$\n

setValue is the value from new deltas that were set, and weight is the value from masks array.
@param operation
The operation to use.
```

<a id="sym-54490"></a>

## dnac::SetBlendShapeTargetDeltasCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetBlendShapeTargetDeltasCommand.h, строка 130 · prototype

```
DNACAPI void dnac::SetBlendShapeTargetDeltasCommand::run(DNACalibDNAReader * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-54491"></a>

## dnac::SetLODsCommand::SetLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetLODsCommand.h, строка 21 · prototype

```
DNACAPI dnac::SetLODsCommand::SetLODsCommand(MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54492"></a>

## dnac::SetLODsCommand::SetLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetLODsCommand.h, строка 22 · prototype

```
DNACAPI dnac::SetLODsCommand::SetLODsCommand(ConstArrayView<std::uint16_t> lods,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54493"></a>

## dnac::SetLODsCommand::~SetLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetLODsCommand.h, строка 24 · prototype

```
DNACAPI dnac::SetLODsCommand::~SetLODsCommand()
```

Реализация для этой записи пока не установлена.

<a id="sym-54494"></a>

## dnac::SetLODsCommand::SetLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetLODsCommand.h, строка 26 · prototype

```
dnac::SetLODsCommand::SetLODsCommand(const SetLODsCommand &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-54495"></a>

## dnac::SetLODsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetLODsCommand.h, строка 27 · prototype

```
SetLODsCommand & dnac::SetLODsCommand::operator =(const SetLODsCommand &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-54496"></a>

## dnac::SetLODsCommand::SetLODsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetLODsCommand.h, строка 29 · prototype

```
DNACAPI dnac::SetLODsCommand::SetLODsCommand(SetLODsCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54497"></a>

## dnac::SetLODsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetLODsCommand.h, строка 30 · prototype

```
DNACAPI SetLODsCommand & dnac::SetLODsCommand::operator =(SetLODsCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54498"></a>

## dnac::SetLODsCommand::setLODs

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetLODsCommand.h, строка 37 · prototype

```
DNACAPI void dnac::SetLODsCommand::setLODs(ConstArrayView<std::uint16_t> lods)
```

Комментарий исходника

```
@brief Method for setting the LODs to keep.
@param lods
New LODs to be used.
```

<a id="sym-54499"></a>

## dnac::SetLODsCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetLODsCommand.h, строка 38 · prototype

```
DNACAPI void dnac::SetLODsCommand::run(DNACalibDNAReader * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-54500"></a>

## dnac::SetNeutralJointRotationsCommand::SetNeutralJointRotationsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetNeutralJointRotationsCommand.h, строка 20 · prototype

```
DNACAPI dnac::SetNeutralJointRotationsCommand::SetNeutralJointRotationsCommand(MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54501"></a>

## dnac::SetNeutralJointRotationsCommand::SetNeutralJointRotationsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetNeutralJointRotationsCommand.h, строка 21 · prototype

```
DNACAPI dnac::SetNeutralJointRotationsCommand::SetNeutralJointRotationsCommand(ConstArrayView<Vector3> rotations,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54502"></a>

## dnac::SetNeutralJointRotationsCommand::SetNeutralJointRotationsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetNeutralJointRotationsCommand.h, строка 22 · prototype

```
DNACAPI dnac::SetNeutralJointRotationsCommand::SetNeutralJointRotationsCommand(ConstArrayView<float> xs,ConstArrayView<float> ys,ConstArrayView<float> zs,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54503"></a>

## dnac::SetNeutralJointRotationsCommand::~SetNeutralJointRotationsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetNeutralJointRotationsCommand.h, строка 27 · prototype

```
DNACAPI dnac::SetNeutralJointRotationsCommand::~SetNeutralJointRotationsCommand()
```

Реализация для этой записи пока не установлена.

<a id="sym-54504"></a>

## dnac::SetNeutralJointRotationsCommand::SetNeutralJointRotationsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetNeutralJointRotationsCommand.h, строка 29 · prototype

```
dnac::SetNeutralJointRotationsCommand::SetNeutralJointRotationsCommand(const SetNeutralJointRotationsCommand &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-54505"></a>

## dnac::SetNeutralJointRotationsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetNeutralJointRotationsCommand.h, строка 30 · prototype

```
SetNeutralJointRotationsCommand & dnac::SetNeutralJointRotationsCommand::operator =(const SetNeutralJointRotationsCommand &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-54506"></a>

## dnac::SetNeutralJointRotationsCommand::SetNeutralJointRotationsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetNeutralJointRotationsCommand.h, строка 32 · prototype

```
DNACAPI dnac::SetNeutralJointRotationsCommand::SetNeutralJointRotationsCommand(SetNeutralJointRotationsCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54507"></a>

## dnac::SetNeutralJointRotationsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetNeutralJointRotationsCommand.h, строка 33 · prototype

```
DNACAPI SetNeutralJointRotationsCommand & dnac::SetNeutralJointRotationsCommand::operator =(SetNeutralJointRotationsCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54508"></a>

## dnac::SetNeutralJointRotationsCommand::setRotations

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetNeutralJointRotationsCommand.h, строка 40 · prototype

```
DNACAPI void dnac::SetNeutralJointRotationsCommand::setRotations(ConstArrayView<Vector3> rotations)
```

Комментарий исходника

```
@brief Method for setting the neutral joint rotations.
@param rotations
Rotation values for each joint.
```

<a id="sym-54509"></a>

## dnac::SetNeutralJointRotationsCommand::setRotations

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetNeutralJointRotationsCommand.h, строка 51 · prototype

```
DNACAPI void dnac::SetNeutralJointRotationsCommand::setRotations(ConstArrayView<float> xs,ConstArrayView<float> ys,ConstArrayView<float> zs)
```

Комментарий исходника

```
@brief Method for setting the neutral joint rotations.
@param xs
The X rotation value for each joint.
@param ys
The Y rotation value for each joint.
@param zs
The Z rotation value for each joint.
```

<a id="sym-54510"></a>

## dnac::SetNeutralJointRotationsCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetNeutralJointRotationsCommand.h, строка 52 · prototype

```
DNACAPI void dnac::SetNeutralJointRotationsCommand::run(DNACalibDNAReader * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-54511"></a>

## dnac::SetNeutralJointTranslationsCommand::SetNeutralJointTranslationsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetNeutralJointTranslationsCommand.h, строка 20 · prototype

```
DNACAPI dnac::SetNeutralJointTranslationsCommand::SetNeutralJointTranslationsCommand(MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54512"></a>

## dnac::SetNeutralJointTranslationsCommand::SetNeutralJointTranslationsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetNeutralJointTranslationsCommand.h, строка 21 · prototype

```
DNACAPI dnac::SetNeutralJointTranslationsCommand::SetNeutralJointTranslationsCommand(ConstArrayView<Vector3> translations,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54513"></a>

## dnac::SetNeutralJointTranslationsCommand::SetNeutralJointTranslationsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetNeutralJointTranslationsCommand.h, строка 22 · prototype

```
DNACAPI dnac::SetNeutralJointTranslationsCommand::SetNeutralJointTranslationsCommand(ConstArrayView<float> xs,ConstArrayView<float> ys,ConstArrayView<float> zs,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54514"></a>

## dnac::SetNeutralJointTranslationsCommand::~SetNeutralJointTranslationsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetNeutralJointTranslationsCommand.h, строка 27 · prototype

```
DNACAPI dnac::SetNeutralJointTranslationsCommand::~SetNeutralJointTranslationsCommand()
```

Реализация для этой записи пока не установлена.

<a id="sym-54515"></a>

## dnac::SetNeutralJointTranslationsCommand::SetNeutralJointTranslationsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetNeutralJointTranslationsCommand.h, строка 29 · prototype

```
dnac::SetNeutralJointTranslationsCommand::SetNeutralJointTranslationsCommand(const SetNeutralJointTranslationsCommand &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-54516"></a>

## dnac::SetNeutralJointTranslationsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetNeutralJointTranslationsCommand.h, строка 30 · prototype

```
SetNeutralJointTranslationsCommand & dnac::SetNeutralJointTranslationsCommand::operator =(const SetNeutralJointTranslationsCommand &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-54517"></a>

## dnac::SetNeutralJointTranslationsCommand::SetNeutralJointTranslationsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetNeutralJointTranslationsCommand.h, строка 32 · prototype

```
DNACAPI dnac::SetNeutralJointTranslationsCommand::SetNeutralJointTranslationsCommand(SetNeutralJointTranslationsCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54518"></a>

## dnac::SetNeutralJointTranslationsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetNeutralJointTranslationsCommand.h, строка 33 · prototype

```
DNACAPI SetNeutralJointTranslationsCommand & dnac::SetNeutralJointTranslationsCommand::operator =(SetNeutralJointTranslationsCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54519"></a>

## dnac::SetNeutralJointTranslationsCommand::setTranslations

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetNeutralJointTranslationsCommand.h, строка 40 · prototype

```
DNACAPI void dnac::SetNeutralJointTranslationsCommand::setTranslations(ConstArrayView<Vector3> translations)
```

Комментарий исходника

```
@brief Method for setting the neutral joint translations.
@param translations
Translation values for each joint.
```

<a id="sym-54520"></a>

## dnac::SetNeutralJointTranslationsCommand::setTranslations

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetNeutralJointTranslationsCommand.h, строка 51 · prototype

```
DNACAPI void dnac::SetNeutralJointTranslationsCommand::setTranslations(ConstArrayView<float> xs,ConstArrayView<float> ys,ConstArrayView<float> zs)
```

Комментарий исходника

```
@brief Method for setting the neutral joint translations.
@param xs
The X translation value for each joint.
@param ys
The Y translation value for each joint.
@param zs
The Z translation value for each joint.
```

<a id="sym-54521"></a>

## dnac::SetNeutralJointTranslationsCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetNeutralJointTranslationsCommand.h, строка 52 · prototype

```
DNACAPI void dnac::SetNeutralJointTranslationsCommand::run(DNACalibDNAReader * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-54522"></a>

## dnac::SetSkinWeightsCommand::SetSkinWeightsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetSkinWeightsCommand.h, строка 20 · prototype

```
DNACAPI dnac::SetSkinWeightsCommand::SetSkinWeightsCommand(MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54523"></a>

## dnac::SetSkinWeightsCommand::SetSkinWeightsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetSkinWeightsCommand.h, строка 21 · prototype

```
DNACAPI dnac::SetSkinWeightsCommand::SetSkinWeightsCommand(std::uint16_t meshIndex,std::uint32_t vertexIndex,ConstArrayView<float> weights,ConstArrayView<std::uint16_t> jointIndices,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54524"></a>

## dnac::SetSkinWeightsCommand::~SetSkinWeightsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetSkinWeightsCommand.h, строка 27 · prototype

```
DNACAPI dnac::SetSkinWeightsCommand::~SetSkinWeightsCommand()
```

Реализация для этой записи пока не установлена.

<a id="sym-54525"></a>

## dnac::SetSkinWeightsCommand::SetSkinWeightsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetSkinWeightsCommand.h, строка 29 · prototype

```
dnac::SetSkinWeightsCommand::SetSkinWeightsCommand(const SetSkinWeightsCommand &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-54526"></a>

## dnac::SetSkinWeightsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetSkinWeightsCommand.h, строка 30 · prototype

```
SetSkinWeightsCommand & dnac::SetSkinWeightsCommand::operator =(const SetSkinWeightsCommand &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-54527"></a>

## dnac::SetSkinWeightsCommand::SetSkinWeightsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetSkinWeightsCommand.h, строка 32 · prototype

```
DNACAPI dnac::SetSkinWeightsCommand::SetSkinWeightsCommand(SetSkinWeightsCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54528"></a>

## dnac::SetSkinWeightsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetSkinWeightsCommand.h, строка 33 · prototype

```
DNACAPI SetSkinWeightsCommand & dnac::SetSkinWeightsCommand::operator =(SetSkinWeightsCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54529"></a>

## dnac::SetSkinWeightsCommand::setMeshIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetSkinWeightsCommand.h, строка 40 · prototype

```
DNACAPI void dnac::SetSkinWeightsCommand::setMeshIndex(std::uint16_t meshIndex)
```

Комментарий исходника

```
@brief Method for setting the index of the targeted mesh.
@param meshIndex
The mesh index.
```

<a id="sym-54530"></a>

## dnac::SetSkinWeightsCommand::setVertexIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetSkinWeightsCommand.h, строка 47 · prototype

```
DNACAPI void dnac::SetSkinWeightsCommand::setVertexIndex(std::uint32_t vertexIndex)
```

Комментарий исходника

```
@brief Method for setting the index of the vertex to change.
@param vertexIndex
The vertex index.
```

<a id="sym-54531"></a>

## dnac::SetSkinWeightsCommand::setWeights

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetSkinWeightsCommand.h, строка 54 · prototype

```
DNACAPI void dnac::SetSkinWeightsCommand::setWeights(ConstArrayView<float> weights)
```

Комментарий исходника

```
@brief Method for setting the weights with which joints influence the vertex in question.
@param weights
Weights for each joint that has an influence on the vertex.
```

<a id="sym-54532"></a>

## dnac::SetSkinWeightsCommand::setJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetSkinWeightsCommand.h, строка 61 · prototype

```
DNACAPI void dnac::SetSkinWeightsCommand::setJointIndices(ConstArrayView<std::uint16_t> jointIndices)
```

Комментарий исходника

```
@brief Method for setting the joint indices of joints that influence the vertex in question.
@param jointIndices
Joint indices of joints that have an influence on the vertex.
```

<a id="sym-54533"></a>

## dnac::SetSkinWeightsCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetSkinWeightsCommand.h, строка 62 · prototype

```
DNACAPI void dnac::SetSkinWeightsCommand::run(DNACalibDNAReader * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-54534"></a>

## dnac::SetVertexPositionsCommand::SetVertexPositionsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetVertexPositionsCommand.h, строка 24 · prototype

```
DNACAPI dnac::SetVertexPositionsCommand::SetVertexPositionsCommand(MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54535"></a>

## dnac::SetVertexPositionsCommand::SetVertexPositionsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetVertexPositionsCommand.h, строка 26 · prototype

```
DNACAPI dnac::SetVertexPositionsCommand::SetVertexPositionsCommand(std::uint16_t meshIndex,ConstArrayView<Vector3> positions,VectorOperation operation,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54536"></a>

## dnac::SetVertexPositionsCommand::SetVertexPositionsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetVertexPositionsCommand.h, строка 30 · prototype

```
DNACAPI dnac::SetVertexPositionsCommand::SetVertexPositionsCommand(std::uint16_t meshIndex,ConstArrayView<float> xs,ConstArrayView<float> ys,ConstArrayView<float> zs,VectorOperation operation,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54537"></a>

## dnac::SetVertexPositionsCommand::SetVertexPositionsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetVertexPositionsCommand.h, строка 36 · prototype

```
DNACAPI dnac::SetVertexPositionsCommand::SetVertexPositionsCommand(std::uint16_t meshIndex,ConstArrayView<Vector3> positions,ConstArrayView<float> masks,VectorOperation operation,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54538"></a>

## dnac::SetVertexPositionsCommand::SetVertexPositionsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetVertexPositionsCommand.h, строка 41 · prototype

```
DNACAPI dnac::SetVertexPositionsCommand::SetVertexPositionsCommand(std::uint16_t meshIndex,ConstArrayView<float> xs,ConstArrayView<float> ys,ConstArrayView<float> zs,ConstArrayView<float> masks,VectorOperation operation,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54539"></a>

## dnac::SetVertexPositionsCommand::~SetVertexPositionsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetVertexPositionsCommand.h, строка 49 · prototype

```
DNACAPI dnac::SetVertexPositionsCommand::~SetVertexPositionsCommand()
```

Реализация для этой записи пока не установлена.

<a id="sym-54540"></a>

## dnac::SetVertexPositionsCommand::SetVertexPositionsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetVertexPositionsCommand.h, строка 51 · prototype

```
dnac::SetVertexPositionsCommand::SetVertexPositionsCommand(const SetVertexPositionsCommand &)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-54541"></a>

## dnac::SetVertexPositionsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetVertexPositionsCommand.h, строка 52 · prototype

```
SetVertexPositionsCommand & dnac::SetVertexPositionsCommand::operator =(const SetVertexPositionsCommand &)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-54542"></a>

## dnac::SetVertexPositionsCommand::SetVertexPositionsCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetVertexPositionsCommand.h, строка 54 · prototype

```
DNACAPI dnac::SetVertexPositionsCommand::SetVertexPositionsCommand(SetVertexPositionsCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54543"></a>

## dnac::SetVertexPositionsCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetVertexPositionsCommand.h, строка 55 · prototype

```
DNACAPI SetVertexPositionsCommand & dnac::SetVertexPositionsCommand::operator =(SetVertexPositionsCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54544"></a>

## dnac::SetVertexPositionsCommand::setMeshIndex

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetVertexPositionsCommand.h, строка 62 · prototype

```
DNACAPI void dnac::SetVertexPositionsCommand::setMeshIndex(std::uint16_t meshIndex)
```

Комментарий исходника

```
@brief Method for setting the index of the mesh to change.
@param meshIndex
The mesh index.
```

<a id="sym-54545"></a>

## dnac::SetVertexPositionsCommand::setPositions

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetVertexPositionsCommand.h, строка 69 · prototype

```
DNACAPI void dnac::SetVertexPositionsCommand::setPositions(ConstArrayView<Vector3> positions)
```

Комментарий исходника

```
@brief Method for setting the vertex positions used to calculate new values.
@param positions
The vertex positions.
```

<a id="sym-54546"></a>

## dnac::SetVertexPositionsCommand::setPositions

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetVertexPositionsCommand.h, строка 80 · prototype

```
DNACAPI void dnac::SetVertexPositionsCommand::setPositions(ConstArrayView<float> xs,ConstArrayView<float> ys,ConstArrayView<float> zs)
```

Комментарий исходника

```
@brief Method for setting the vertex positions used to calculate new values.
@param xs
The X coordinates for each vertex.
@param ys
The Y coordinates for each vertex.
@param zs
The Z coordinates for each vertex.
```

<a id="sym-54547"></a>

## dnac::SetVertexPositionsCommand::setMasks

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetVertexPositionsCommand.h, строка 89 · prototype

```
DNACAPI void dnac::SetVertexPositionsCommand::setMasks(ConstArrayView<float> masks)
```

Комментарий исходника

```
@brief Method for setting vertex masks used to calculate new vertex position values.
@note
If no masks are set, default weight value of 1 is used for each vertex.
@param masks
The weights for each vertex.
```

<a id="sym-54548"></a>

## dnac::SetVertexPositionsCommand::setOperation

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetVertexPositionsCommand.h, строка 106 · prototype

```
DNACAPI void dnac::SetVertexPositionsCommand::setOperation(VectorOperation operation)
```

Комментарий исходника

```
@brief Method for setting the type of operation used to calculate new vertex position values.
@note
Available operations are: Interpolate, Add, Subtract and Multiply. Each position is calculated based on the provided
operation type in the following way:

Interpolate: \f$newValue = previousValue * (1 - weight) + setValue * weight\f$\n
Add: \f$newValue = previousValue + (setValue * weight)\f$\n
Subtract: \f$newValue = previousValue - (setValue * weight)\f$\n
Multiply: \f$newValue = previousValue * (setValue * weight)\f$\n

setValue is the value from new positions that were set, and weight is the value from masks array.
@param operation
The operation to use.
```

<a id="sym-54549"></a>

## dnac::SetVertexPositionsCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/SetVertexPositionsCommand.h, строка 107 · prototype

```
DNACAPI void dnac::SetVertexPositionsCommand::run(DNACalibDNAReader * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-54550"></a>

## dnac::TranslateCommand::TranslateCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/TranslateCommand.h, строка 21 · prototype

```
DNACAPI dnac::TranslateCommand::TranslateCommand(MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54551"></a>

## dnac::TranslateCommand::TranslateCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/TranslateCommand.h, строка 22 · prototype

```
DNACAPI dnac::TranslateCommand::TranslateCommand(Vector3 translation,MemoryResource * memRes=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-54552"></a>

## dnac::TranslateCommand::~TranslateCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/TranslateCommand.h, строка 24 · prototype

```
DNACAPI dnac::TranslateCommand::~TranslateCommand()
```

Реализация для этой записи пока не установлена.

<a id="sym-54553"></a>

## dnac::TranslateCommand::TranslateCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/TranslateCommand.h, строка 26 · prototype

```
dnac::TranslateCommand::TranslateCommand(const TranslateCommand &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-54554"></a>

## dnac::TranslateCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/TranslateCommand.h, строка 27 · prototype

```
TranslateCommand & dnac::TranslateCommand::operator =(const TranslateCommand &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-54555"></a>

## dnac::TranslateCommand::TranslateCommand

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/TranslateCommand.h, строка 29 · prototype

```
DNACAPI dnac::TranslateCommand::TranslateCommand(TranslateCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54556"></a>

## dnac::TranslateCommand::operator =

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/TranslateCommand.h, строка 30 · prototype

```
DNACAPI TranslateCommand & dnac::TranslateCommand::operator =(TranslateCommand &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-54557"></a>

## dnac::TranslateCommand::setTranslation

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/TranslateCommand.h, строка 37 · prototype

```
DNACAPI void dnac::TranslateCommand::setTranslation(Vector3 translation)
```

Комментарий исходника

```
@brief Method for setting the translation vector.
@param translation
The translation vector.
```

<a id="sym-54558"></a>

## dnac::TranslateCommand::run

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/commands/TranslateCommand.h, строка 38 · prototype

```
DNACAPI void dnac::TranslateCommand::run(DNACalibDNAReader * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-54559"></a>

## dnac::DNACalibDNAReader::create

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/dna/DNACalibDNAReader.h, строка 14 · prototype

```
DNACalibDNAReader * dnac::DNACalibDNAReader::create(MemoryResource * memRes=nullptr)
```

[Разбор связанной реализации](symbols-0054.md#sym-53283)

<a id="sym-54560"></a>

## dnac::DNACalibDNAReader::create

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/dna/DNACalibDNAReader.h, строка 15 · prototype

```
DNACalibDNAReader * dnac::DNACalibDNAReader::create(const dna::Reader * reader,MemoryResource * memRes=nullptr)
```

[Разбор связанной реализации](symbols-0054.md#sym-53284)

<a id="sym-54561"></a>

## dnac::DNACalibDNAReader::destroy

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/dna/DNACalibDNAReader.h, строка 16 · prototype

```
void dnac::DNACalibDNAReader::destroy(DNACalibDNAReader * instance)
```

[Разбор связанной реализации](symbols-0054.md#sym-53285)

<a id="sym-54562"></a>

## dnac::DNACalibDNAReader::~DNACalibDNAReader

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/dna/DNACalibDNAReader.h, строка 19 · prototype

```
dnac::DNACalibDNAReader::~DNACalibDNAReader()
```

[Разбор связанной реализации](symbols-0054.md#sym-53281)

<a id="sym-54563"></a>

## dnac::VersionInfo::getMajorVersion

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/version/VersionInfo.h, строка 11 · prototype

```
int dnac::VersionInfo::getMajorVersion()
```

[Разбор связанной реализации](symbols-0055.md#sym-54284)

<a id="sym-54564"></a>

## dnac::VersionInfo::getMinorVersion

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/version/VersionInfo.h, строка 12 · prototype

```
int dnac::VersionInfo::getMinorVersion()
```

[Разбор связанной реализации](symbols-0055.md#sym-54285)

<a id="sym-54565"></a>

## dnac::VersionInfo::getPatchVersion

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/version/VersionInfo.h, строка 13 · prototype

```
int dnac::VersionInfo::getPatchVersion()
```

[Разбор связанной реализации](symbols-0055.md#sym-54286)

<a id="sym-54566"></a>

## dnac::VersionInfo::getVersionString

Plugins/Animation/DNACalib/Source/DNACalibLib/Public/dnacalib/version/VersionInfo.h, строка 14 · prototype

```
StringView dnac::VersionInfo::getVersionString()
```

[Разбор связанной реализации](symbols-0055.md#sym-54287)

<a id="sym-54567"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/DNACalibLibTest.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogDNACalibLibTest)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-54568"></a>

## FDNACalibTestPrinter::OnTestStart

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/DNACalibLibTestSuite.cpp, строка 12 · function

```
void FDNACalibTestPrinter::OnTestStart(const::testing::TestInfo & InTestInfo)
```

AST · строки 12–15

```
14 Вызывает UE_LOGF(LogDNACalibLibTest, Verbose, "Test %ls.%ls Starting", *FString(InTestInfo.test_suite_name()), *FString(InTestInfo.name()))
```

<a id="sym-54569"></a>

## FDNACalibTestPrinter::OnTestPartResult

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/DNACalibLibTestSuite.cpp, строка 17 · function

```
void FDNACalibTestPrinter::OnTestPartResult(const::testing::TestPartResult & InTestPartResult)
```

AST · строки 17–27

```
19 Если (InTestPartResult.failed())
21   Вызывает UE_LOGF(LogDNACalibLibTest, Error, "FAILED in %ls:%d\n%ls", *FString(InTestPartResult.file_name()), InTestPartResult.line_number(), *FString(InTestPartResult.summary()))
23 Иначе
25   Вызывает UE_LOGF(LogDNACalibLibTest, Verbose, "Succeeded in %ls:%d\n%ls", *FString(InTestPartResult.file_name()), InTestPartResult.line_number(), *FString(InTestPartResult.summary()))
```

<a id="sym-54570"></a>

## FDNACalibTestPrinter::OnTestEnd

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/DNACalibLibTestSuite.cpp, строка 29 · function

```
void FDNACalibTestPrinter::OnTestEnd(const::testing::TestInfo & InTestInfo)
```

AST · строки 29–32

```
31 Вызывает UE_LOGF(LogDNACalibLibTest, Verbose, "Test %ls.%ls Ending", *FString(InTestInfo.test_suite_name()), *FString(InTestInfo.name()))
```

<a id="sym-54571"></a>

## FDNACalibLibTestSuite::GetTests

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/DNACalibLibTestSuite.cpp, строка 37 · function

```
IMPLEMENT_COMPLEX_AUTOMATION_TEST (FDNACalibLibTestSuite,"DNACalibLib",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)void FDNACalibLibTestSuite::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 37–50

```
39 Вызывает ::testing::InitGoogleTest()
41 Объявляет — const ::testing::UnitTest* Instance = ::testing::UnitTest::GetInstance();
42 Цикл — for (int32 TestSuiteIndex = 0; TestSuiteIndex < Instance->total_test_suite_count(); ++TestSuiteIndex)
44   Объявляет — const ::testing::TestSuite* TestSuite = Instance->GetTestSuite(TestSuiteIndex);
45   Объявляет — const FString TestCaseName = FString::Format(TEXT("{0}"), { TestSuite->name() });
46   Вызывает OutBeautifiedNames.Add(TestCaseName)
49 Записывает в OutTestCommands значение OutBeautifiedNames
```

<a id="sym-54572"></a>

## FDNACalibLibTestSuite::RunTest

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/DNACalibLibTestSuite.cpp, строка 52 · function

```
bool FDNACalibLibTestSuite::RunTest(const FString & Parameters)
```

AST · строки 52–68

```
54 Объявляет — ::testing::TestEventListeners& Listeners = ::testing::UnitTest::GetInstance()->listeners();
56 Объявляет — FDNACalibTestPrinter TestPrinter;
57 Вызывает Listeners.Append(&TestPrinter)
59 Объявляет — const FString Filter = FString::Format(TEXT("{0}*"), { Parameters });
60 Объявляет — const TArray<ANSICHAR> TestFilter{ TCHAR_TO_ANSI(*Filter), Filter.Len() + 1 };
61 Записывает в ::testing::GTEST_FLAG(filter) значение TestFilter.GetData()
63 Вызывает TestTrue("DNACalibLib Tests", RUN_ALL_TESTS() == 0)
65 Вызывает Listeners.Release(&TestPrinter)
67 Возвращает true
```

<a id="sym-54573"></a>

## AnimatedMapDNAReader::~AnimatedMapDNAReader

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/AnimatedMapDNAReader.cpp, строка 5 · prototype

```
AnimatedMapDNAReader::~AnimatedMapDNAReader()
```

Явное объявление · строки 5–5

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-54574"></a>

## AnimatedMapDNAReader::AnimatedMapDNAReader

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/AnimatedMapDNAReader.h, строка 16 · function

```
AnimatedMapDNAReader::AnimatedMapDNAReader(dnac::MemoryResource * memRes=nullptr)
```

AST · строки 16–44

```
16 Инициализирует — : animatedMapNames{memRes}, animatedMapIndicesPerLOD{memRes}, animatedMapLODs{memRes}, animatedMapInputIndices{memRes}, animatedMapOutputIndices{memRes}, animatedMapFromValues{memRes}, animatedMapToValues{memRes}, animatedMapSlopeValues{memRes}, animatedMapCutValues{memRes}
27 Записывает в lodCount значение 2u
29 Вызывает animatedMapNames.assign({{"animatedMap1", memRes}, {"animatedMap2", memRes}, {"animatedMap3", memRes}, {"animatedMap4", memRes}, {"animatedMap5", memRes}})
34 Вызывает animatedMapIndicesPerLOD.resize(lodCount)
35 Вызывает animatedMapIndicesPerLOD[0].assign({0u, 1u, 2u, 3u, 4u})
36 Вызывает animatedMapIndicesPerLOD[1].assign({0u, 2u, 3u})
37 Вызывает animatedMapLODs.assign({12u, 8u})
38 Вызывает animatedMapInputIndices.assign({1u, 263u, 21u, 320u, 2u, 20u, 319u, 3u, 21u, 320u, 4u, 5u})
39 Вызывает animatedMapOutputIndices.assign({0u, 0u, 0u, 0u, 1u, 1u, 1u, 2u, 2u, 2u, 3u, 4u})
40 Вызывает animatedMapCutValues.assign({0.0f, 0.0f, 0.0f, -0.066667f, 0.0f, 0.0f, -0.1f, 0.0f, 0.0f, -0.1f, -0.333333f, -0.333333f})
41 Вызывает animatedMapSlopeValues.assign({1.0f, -1.0f, 1.0f, 0.266667f, 1.0f, 0.5f, 0.4f, 1.0f, 0.5f, 0.4f, 1.333333f, 1.333333f})
42 Вызывает animatedMapFromValues.assign({0.0f, 0.0f, 0.0f, 0.25f, 0.0f, 0.0f, 0.25f, 0.0f, 0.0f, 0.25f, 0.25f, 0.25f})
43 Вызывает animatedMapToValues.assign({1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f})
```

<a id="sym-54575"></a>

## AnimatedMapDNAReader::~AnimatedMapDNAReader

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/AnimatedMapDNAReader.h, строка 46 · prototype

```
AnimatedMapDNAReader::~AnimatedMapDNAReader()
```

[Разбор связанной реализации](symbols-0055.md#sym-54573)

<a id="sym-54576"></a>

## AnimatedMapDNAReader::getLODCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/AnimatedMapDNAReader.h, строка 48 · function

```
std::uint16_t AnimatedMapDNAReader::getLODCount() const
```

AST · строки 48–50

```
49 Возвращает lodCount
```

<a id="sym-54577"></a>

## AnimatedMapDNAReader::getAnimatedMapCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/AnimatedMapDNAReader.h, строка 52 · function

```
std::uint16_t AnimatedMapDNAReader::getAnimatedMapCount() const
```

AST · строки 52–54

```
53 Возвращает static_cast<std::uint16_t>(animatedMapNames.size())
```

<a id="sym-54578"></a>

## AnimatedMapDNAReader::getAnimatedMapName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/AnimatedMapDNAReader.h, строка 56 · function

```
dnac::StringView AnimatedMapDNAReader::getAnimatedMapName(std::uint16_t index) const
```

AST · строки 56–58

```
57 Возвращает dnac::StringView{animatedMapNames[index]}
```

<a id="sym-54579"></a>

## AnimatedMapDNAReader::getAnimatedMapIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/AnimatedMapDNAReader.h, строка 60 · function

```
dnac::ConstArrayView<std::uint16_t> AnimatedMapDNAReader::getAnimatedMapIndicesForLOD(std::uint16_t lod) const
```

AST · строки 60–65

```
61 Если (lod < getLODCount())
62   Возвращает dnac::ConstArrayView<std::uint16_t>{animatedMapIndicesPerLOD[lod]}
64 Возвращает {}
```

<a id="sym-54580"></a>

## AnimatedMapDNAReader::getAnimatedMapLODs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/AnimatedMapDNAReader.h, строка 67 · function

```
dnac::ConstArrayView<std::uint16_t> AnimatedMapDNAReader::getAnimatedMapLODs() const
```

AST · строки 67–69

```
68 Возвращает dnac::ConstArrayView<std::uint16_t>{animatedMapLODs}
```

<a id="sym-54581"></a>

## AnimatedMapDNAReader::getAnimatedMapInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/AnimatedMapDNAReader.h, строка 71 · function

```
dnac::ConstArrayView<std::uint16_t> AnimatedMapDNAReader::getAnimatedMapInputIndices() const
```

AST · строки 71–73

```
72 Возвращает dnac::ConstArrayView<std::uint16_t>{animatedMapInputIndices}
```

<a id="sym-54582"></a>

## AnimatedMapDNAReader::getAnimatedMapOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/AnimatedMapDNAReader.h, строка 75 · function

```
dnac::ConstArrayView<std::uint16_t> AnimatedMapDNAReader::getAnimatedMapOutputIndices() const
```

AST · строки 75–77

```
76 Возвращает dnac::ConstArrayView<std::uint16_t>{animatedMapOutputIndices}
```

<a id="sym-54583"></a>

## AnimatedMapDNAReader::getAnimatedMapFromValues

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/AnimatedMapDNAReader.h, строка 79 · function

```
dnac::ConstArrayView<float> AnimatedMapDNAReader::getAnimatedMapFromValues() const
```

AST · строки 79–81

```
80 Возвращает dnac::ConstArrayView<float>{animatedMapFromValues}
```

<a id="sym-54584"></a>

## AnimatedMapDNAReader::getAnimatedMapToValues

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/AnimatedMapDNAReader.h, строка 83 · function

```
dnac::ConstArrayView<float> AnimatedMapDNAReader::getAnimatedMapToValues() const
```

AST · строки 83–85

```
84 Возвращает dnac::ConstArrayView<float>{animatedMapToValues}
```

<a id="sym-54585"></a>

## AnimatedMapDNAReader::getAnimatedMapSlopeValues

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/AnimatedMapDNAReader.h, строка 87 · function

```
dnac::ConstArrayView<float> AnimatedMapDNAReader::getAnimatedMapSlopeValues() const
```

AST · строки 87–89

```
88 Возвращает dnac::ConstArrayView<float>{animatedMapSlopeValues}
```

<a id="sym-54586"></a>

## AnimatedMapDNAReader::getAnimatedMapCutValues

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/AnimatedMapDNAReader.h, строка 91 · function

```
dnac::ConstArrayView<float> AnimatedMapDNAReader::getAnimatedMapCutValues() const
```

AST · строки 91–93

```
92 Возвращает dnac::ConstArrayView<float>{animatedMapCutValues}
```

<a id="sym-54587"></a>

## BlendShapeDNAReader::~BlendShapeDNAReader

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/BlendShapeDNAReader.cpp, строка 5 · prototype

```
BlendShapeDNAReader::~BlendShapeDNAReader()
```

Явное объявление · строки 5–5

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-54588"></a>

## BlendShapeDNAReader::BlendShapeDNAReader

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/BlendShapeDNAReader.h, строка 16 · function

```
BlendShapeDNAReader::BlendShapeDNAReader(dnac::MemoryResource * memRes=nullptr)
```

AST · строки 16–84

```
16 Инициализирует — : blendShapeNames{memRes}, meshNames{memRes}, bsChannelIndicesPerLOD{memRes}, bsChannelLODs{memRes}, bsChannelInputIndices{memRes}, bsChannelOutputIndices{memRes}, bsChannelIndices{memRes}, bsTargetDeltas{memRes}, bsTargetVertexIndices{memRes}
27 Записывает в lodCount значение 2u
29 Вызывает blendShapeNames.assign( {{"blendshape1", memRes}, {"blendshape2", memRes}, {"blendshape3", memRes}, {"blendshape4", memRes}})
31 Вызывает meshNames.assign({{"mesh1", memRes}, {"mesh2", memRes}})
32 Вызывает bsChannelIndicesPerLOD.resize(lodCount)
33 Вызывает bsChannelIndicesPerLOD[0].assign({0u, 1u, 2u, 3u})
34 Вызывает bsChannelIndicesPerLOD[1].assign({0u, 2u})
35 Вызывает bsChannelLODs.assign({4u, 2u})
36 Вызывает bsChannelInputIndices.assign({0u, 0u, 1u, 1u})
37 Вызывает bsChannelOutputIndices.assign({1u, 0u, 2u, 3u})
39 Вызывает bsChannelIndices.assign({{0u, 1u, 2u}, {3u}})
41 Объявляет — const auto meshCount = BlendShapeDNAReader::getMeshCount();
42 Вызывает bsTargetDeltas.resize(meshCount)
43 Вызывает bsTargetDeltas[0].resize(3u, dnac::RawVector3Vector{memRes})
44 Объявляет — float xs1[] = {1.0f, 1.0f, 1.0f, 1.0f, 1.0f};
45 Объявляет — float ys1[] = {2.0f, 2.0f, 2.0f, 2.0f, 2.0f};
46 Объявляет — float zs1[] = {3.0f, 3.0f, 3.0f, 3.0f, 3.0f};
48 Объявляет — float xs2[] = {4.0f, 4.0f, 4.0f, 4.0f, 4.0f};
49 Объявляет — float ys2[] = {5.0f, 5.0f, 5.0f, 5.0f, 5.0f};
50 Объявляет — float zs2[] = {6.0f, 6.0f, 6.0f, 6.0f, 6.0f};
52 Объявляет — float xs3[] = {7.0f, 7.0f, 7.0f, 7.0f, 7.0f};
53 Объявляет — float ys3[] = {8.0f, 8.0f, 8.0f, 8.0f, 8.0f};
54 Объявляет — float zs3[] = {9.0f, 9.0f, 9.0f, 9.0f, 9.0f};
56 Объявляет — float xs4[] = {10.0f, 10.0f, 10.0f};
57 Объявляет — float ys4[] = {11.0f, 11.0f, 11.0f};
58 Объявляет — float zs4[] = {12.0f, 12.0f, 12.0f};
60 Вызывает bsTargetDeltas[0][0].xs.assign(xs1, xs1 + 5u)
61 Вызывает bsTargetDeltas[0][0].ys.assign(ys1, ys1 + 5u)
62 Вызывает bsTargetDeltas[0][0].zs.assign(zs1, zs1 + 5u)
64 Вызывает bsTargetDeltas[0][1].xs.assign(xs2, xs2 + 5u)
65 Вызывает bsTargetDeltas[0][1].ys.assign(ys2, ys2 + 5u)
66 Вызывает bsTargetDeltas[0][1].zs.assign(zs2, zs2 + 5u)
68 Вызывает bsTargetDeltas[0][2].xs.assign(xs3, xs3 + 5u)
69 Вызывает bsTargetDeltas[0][2].ys.assign(ys3, ys3 + 5u)
70 Вызывает bsTargetDeltas[0][2].zs.assign(zs3, zs3 + 5u)
72 Вызывает bsTargetDeltas[1].resize(1u, dnac::RawVector3Vector{memRes})
73 Вызывает bsTargetDeltas[1][0].xs.assign(xs4, xs4 + 3u)
74 Вызывает bsTargetDeltas[1][0].ys.assign(ys4, ys4 + 3u)
75 Вызывает bsTargetDeltas[1][0].zs.assign(zs4, zs4 + 3u)
77 Вызывает bsTargetVertexIndices.resize(meshCount)
78 Вызывает bsTargetVertexIndices[0].resize(3u)
79 Вызывает bsTargetVertexIndices[0][0].assign({0u, 1u, 2u, 3u, 4u})
80 Вызывает bsTargetVertexIndices[0][1].assign({0u, 1u, 2u, 3u, 4u})
81 Вызывает bsTargetVertexIndices[0][2].assign({0u, 1u, 2u, 3u, 4u})
82 Вызывает bsTargetVertexIndices[1].resize(1u)
83 Вызывает bsTargetVertexIndices[1][0].assign({0u, 1u, 2u})
```

<a id="sym-54589"></a>

## BlendShapeDNAReader::~BlendShapeDNAReader

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/BlendShapeDNAReader.h, строка 86 · prototype

```
BlendShapeDNAReader::~BlendShapeDNAReader()
```

[Разбор связанной реализации](symbols-0055.md#sym-54587)

<a id="sym-54590"></a>

## BlendShapeDNAReader::getLODCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/BlendShapeDNAReader.h, строка 88 · function

```
std::uint16_t BlendShapeDNAReader::getLODCount() const
```

AST · строки 88–90

```
89 Возвращает lodCount
```

<a id="sym-54591"></a>

## BlendShapeDNAReader::getMeshCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/BlendShapeDNAReader.h, строка 92 · function

```
std::uint16_t BlendShapeDNAReader::getMeshCount() const
```

AST · строки 92–94

```
93 Возвращает static_cast<std::uint16_t>(meshNames.size())
```

<a id="sym-54592"></a>

## BlendShapeDNAReader::getMeshName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/BlendShapeDNAReader.h, строка 96 · function

```
dnac::StringView BlendShapeDNAReader::getMeshName(std::uint16_t index) const
```

AST · строки 96–98

```
97 Возвращает dnac::StringView{meshNames[index]}
```

<a id="sym-54593"></a>

## BlendShapeDNAReader::getBlendShapeChannelCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/BlendShapeDNAReader.h, строка 100 · function

```
std::uint16_t BlendShapeDNAReader::getBlendShapeChannelCount() const
```

AST · строки 100–102

```
101 Возвращает static_cast<std::uint16_t>(blendShapeNames.size())
```

<a id="sym-54594"></a>

## BlendShapeDNAReader::getBlendShapeChannelName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/BlendShapeDNAReader.h, строка 104 · function

```
dnac::StringView BlendShapeDNAReader::getBlendShapeChannelName(std::uint16_t index) const
```

AST · строки 104–106

```
105 Возвращает dnac::StringView{blendShapeNames[index]}
```

<a id="sym-54595"></a>

## BlendShapeDNAReader::getBlendShapeChannelIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/BlendShapeDNAReader.h, строка 108 · function

```
dnac::ConstArrayView<std::uint16_t> BlendShapeDNAReader::getBlendShapeChannelIndicesForLOD(std::uint16_t lod) const
```

AST · строки 108–113

```
109 Если (lod < getLODCount())
110   Возвращает dnac::ConstArrayView<std::uint16_t>{bsChannelIndicesPerLOD[lod]}
112 Возвращает {}
```

<a id="sym-54596"></a>

## BlendShapeDNAReader::getBlendShapeChannelLODs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/BlendShapeDNAReader.h, строка 115 · function

```
dnac::ConstArrayView<std::uint16_t> BlendShapeDNAReader::getBlendShapeChannelLODs() const
```

AST · строки 115–117

```
116 Возвращает dnac::ConstArrayView<std::uint16_t>{bsChannelLODs}
```

<a id="sym-54597"></a>

## BlendShapeDNAReader::getBlendShapeChannelInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/BlendShapeDNAReader.h, строка 119 · function

```
dnac::ConstArrayView<std::uint16_t> BlendShapeDNAReader::getBlendShapeChannelInputIndices() const
```

AST · строки 119–121

```
120 Возвращает dnac::ConstArrayView<std::uint16_t>{bsChannelInputIndices}
```

<a id="sym-54598"></a>

## BlendShapeDNAReader::getBlendShapeChannelOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/BlendShapeDNAReader.h, строка 123 · function

```
dnac::ConstArrayView<std::uint16_t> BlendShapeDNAReader::getBlendShapeChannelOutputIndices() const
```

AST · строки 123–125

```
124 Возвращает dnac::ConstArrayView<std::uint16_t>{bsChannelOutputIndices}
```

<a id="sym-54599"></a>

## BlendShapeDNAReader::getBlendShapeTargetCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/BlendShapeDNAReader.h, строка 127 · function

```
std::uint16_t BlendShapeDNAReader::getBlendShapeTargetCount(std::uint16_t meshIndex) const
```

AST · строки 127–132

```
128 Если (meshIndex < getMeshCount())
129   Возвращает static_cast<std::uint16_t>(bsChannelIndices[meshIndex].size())
131 Возвращает {}
```

<a id="sym-54600"></a>

## BlendShapeDNAReader::getBlendShapeChannelIndex

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/BlendShapeDNAReader.h, строка 134 · function

```
std::uint16_t BlendShapeDNAReader::getBlendShapeChannelIndex(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 134–141

```
135 Если (meshIndex < getMeshCount())
136   Если (blendShapeTargetIndex < getBlendShapeTargetCount(meshIndex))
137     Возвращает bsChannelIndices[meshIndex][blendShapeTargetIndex]
140 Возвращает {}
```

<a id="sym-54601"></a>

## BlendShapeDNAReader::getBlendShapeTargetDeltaCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/BlendShapeDNAReader.h, строка 143 · function

```
std::uint32_t BlendShapeDNAReader::getBlendShapeTargetDeltaCount(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 143–150

```
144 Если (meshIndex < getMeshCount())
145   Если (blendShapeTargetIndex < getBlendShapeTargetCount(meshIndex))
146     Возвращает static_cast<std::uint32_t>(bsTargetDeltas[meshIndex][blendShapeTargetIndex].size())
149 Возвращает {}
```

<a id="sym-54602"></a>

## BlendShapeDNAReader::getBlendShapeTargetDelta

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/BlendShapeDNAReader.h, строка 152 · function

```
dnac::Vector3 BlendShapeDNAReader::getBlendShapeTargetDelta(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,std::uint32_t deltaIndex) const
```

AST · строки 152–165

```
155 Если (meshIndex < getMeshCount())
156   Если (blendShapeTargetIndex < getBlendShapeTargetCount(meshIndex))
157     Если (deltaIndex < getBlendShapeTargetDeltaCount(meshIndex, blendShapeTargetIndex))
158       Возвращает dnac::Vector3{bsTargetDeltas[meshIndex][blendShapeTargetIndex].xs[deltaIndex], bsTargetDeltas[meshIndex][blendShapeTargetIndex].ys[deltaIndex], bsTargetDeltas[meshIndex][blendShapeTargetIndex].zs[deltaIndex]}
164 Возвращает {}
```

<a id="sym-54603"></a>

## BlendShapeDNAReader::getBlendShapeTargetDeltaXs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/BlendShapeDNAReader.h, строка 167 · function

```
dnac::ConstArrayView<float> BlendShapeDNAReader::getBlendShapeTargetDeltaXs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 167–175

```
169 Если (meshIndex < getMeshCount())
170   Если (blendShapeTargetIndex < getBlendShapeTargetCount(meshIndex))
171     Возвращает dnac::ConstArrayView<float>{bsTargetDeltas[meshIndex][blendShapeTargetIndex].xs}
174 Возвращает {}
```

<a id="sym-54604"></a>

## BlendShapeDNAReader::getBlendShapeTargetDeltaYs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/BlendShapeDNAReader.h, строка 177 · function

```
dnac::ConstArrayView<float> BlendShapeDNAReader::getBlendShapeTargetDeltaYs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 177–185

```
179 Если (meshIndex < getMeshCount())
180   Если (blendShapeTargetIndex < getBlendShapeTargetCount(meshIndex))
181     Возвращает dnac::ConstArrayView<float>{bsTargetDeltas[meshIndex][blendShapeTargetIndex].ys}
184 Возвращает {}
```

<a id="sym-54605"></a>

## BlendShapeDNAReader::getBlendShapeTargetDeltaZs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/BlendShapeDNAReader.h, строка 187 · function

```
dnac::ConstArrayView<float> BlendShapeDNAReader::getBlendShapeTargetDeltaZs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 187–195

```
189 Если (meshIndex < getMeshCount())
190   Если (blendShapeTargetIndex < getBlendShapeTargetCount(meshIndex))
191     Возвращает dnac::ConstArrayView<float>{bsTargetDeltas[meshIndex][blendShapeTargetIndex].zs}
194 Возвращает {}
```

<a id="sym-54606"></a>

## BlendShapeDNAReader::getBlendShapeTargetVertexIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/BlendShapeDNAReader.h, строка 197 · function

```
dnac::ConstArrayView<std::uint32_t> BlendShapeDNAReader::getBlendShapeTargetVertexIndices(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 197–205

```
199 Если (meshIndex < getMeshCount())
200   Если (blendShapeTargetIndex < getBlendShapeTargetCount(meshIndex))
201     Возвращает dnac::ConstArrayView<std::uint32_t>{bsTargetVertexIndices[meshIndex][blendShapeTargetIndex]}
204 Возвращает {}
```

<a id="sym-54607"></a>

## dna::FakeDNACReader::~FakeDNACReader

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.cpp, строка 7 · prototype

```
dna::FakeDNACReader::~FakeDNACReader()
```

Явное объявление · строки 7–7

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-54608"></a>

## dna::FakeDNACReader::getFileFormatGeneration

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 27 · function

```
std::uint16_t dna::FakeDNACReader::getFileFormatGeneration() const
```

AST · строки 27–29

```
28 Возвращает static_cast<std::uint16_t>(2)
```

<a id="sym-54609"></a>

## dna::FakeDNACReader::getFileFormatVersion

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 31 · function

```
std::uint16_t dna::FakeDNACReader::getFileFormatVersion() const
```

AST · строки 31–33

```
32 Возвращает static_cast<std::uint16_t>(1)
```

<a id="sym-54610"></a>

## dna::FakeDNACReader::getName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 36 · function

```
StringView dna::FakeDNACReader::getName() const
```

AST · строки 36–38

```
37 Возвращает {}
```

<a id="sym-54611"></a>

## dna::FakeDNACReader::getArchetype

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 40 · function

```
Archetype dna::FakeDNACReader::getArchetype() const
```

AST · строки 40–42

```
41 Возвращает {}
```

<a id="sym-54612"></a>

## dna::FakeDNACReader::getGender

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 44 · function

```
Gender dna::FakeDNACReader::getGender() const
```

AST · строки 44–46

```
45 Возвращает {}
```

<a id="sym-54613"></a>

## dna::FakeDNACReader::getAge

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 48 · function

```
std::uint16_t dna::FakeDNACReader::getAge() const
```

AST · строки 48–50

```
49 Возвращает {}
```

<a id="sym-54614"></a>

## dna::FakeDNACReader::getMetaDataCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 52 · function

```
std::uint32_t dna::FakeDNACReader::getMetaDataCount() const
```

AST · строки 52–54

```
53 Возвращает {}
```

<a id="sym-54615"></a>

## dna::FakeDNACReader::getMetaDataKey

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 56 · function

```
StringView dna::FakeDNACReader::getMetaDataKey(std::uint32_t index) const
```

AST · строки 56–58

```
57 Возвращает {}
```

<a id="sym-54616"></a>

## dna::FakeDNACReader::getMetaDataValue

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 60 · function

```
StringView dna::FakeDNACReader::getMetaDataValue(const char * key) const
```

AST · строки 60–62

```
61 Возвращает {}
```

<a id="sym-54617"></a>

## dna::FakeDNACReader::getTranslationUnit

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 64 · function

```
TranslationUnit dna::FakeDNACReader::getTranslationUnit() const
```

AST · строки 64–66

```
65 Возвращает {}
```

<a id="sym-54618"></a>

## dna::FakeDNACReader::getRotationUnit

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 68 · function

```
RotationUnit dna::FakeDNACReader::getRotationUnit() const
```

AST · строки 68–70

```
69 Возвращает {}
```

<a id="sym-54619"></a>

## dna::FakeDNACReader::getCoordinateSystem

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 72 · function

```
CoordinateSystem dna::FakeDNACReader::getCoordinateSystem() const
```

AST · строки 72–74

```
73 Возвращает {}
```

<a id="sym-54620"></a>

## dna::FakeDNACReader::getRotationSequence

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 76 · function

```
RotationSequence dna::FakeDNACReader::getRotationSequence() const
```

AST · строки 76–78

```
77 Возвращает {}
```

<a id="sym-54621"></a>

## dna::FakeDNACReader::getRotationSign

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 80 · function

```
RotationSign dna::FakeDNACReader::getRotationSign() const
```

AST · строки 80–82

```
81 Возвращает {RotationDirection::positive, RotationDirection::positive, RotationDirection::positive}
```

<a id="sym-54622"></a>

## dna::FakeDNACReader::getFaceWindingOrder

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 84 · function

```
FaceWindingOrder dna::FakeDNACReader::getFaceWindingOrder() const
```

AST · строки 84–86

```
85 Возвращает {}
```

<a id="sym-54623"></a>

## dna::FakeDNACReader::getLODCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 88 · function

```
std::uint16_t dna::FakeDNACReader::getLODCount() const
```

AST · строки 88–90

```
89 Возвращает {}
```

<a id="sym-54624"></a>

## dna::FakeDNACReader::getDBMaxLOD

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 92 · function

```
std::uint16_t dna::FakeDNACReader::getDBMaxLOD() const
```

AST · строки 92–94

```
93 Возвращает {}
```

<a id="sym-54625"></a>

## dna::FakeDNACReader::getDBComplexity

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 96 · function

```
StringView dna::FakeDNACReader::getDBComplexity() const
```

AST · строки 96–98

```
97 Возвращает {}
```

<a id="sym-54626"></a>

## dna::FakeDNACReader::getDBName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 100 · function

```
StringView dna::FakeDNACReader::getDBName() const
```

AST · строки 100–102

```
101 Возвращает {}
```

<a id="sym-54627"></a>

## dna::FakeDNACReader::getGUIControlCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 105 · function

```
std::uint16_t dna::FakeDNACReader::getGUIControlCount() const
```

AST · строки 105–107

```
106 Возвращает {}
```

<a id="sym-54628"></a>

## dna::FakeDNACReader::getGUIControlName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 109 · function

```
StringView dna::FakeDNACReader::getGUIControlName(std::uint16_t index) const
```

AST · строки 109–111

```
110 Возвращает {}
```

<a id="sym-54629"></a>

## dna::FakeDNACReader::getRawControlCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 113 · function

```
std::uint16_t dna::FakeDNACReader::getRawControlCount() const
```

AST · строки 113–115

```
114 Возвращает {}
```

<a id="sym-54630"></a>

## dna::FakeDNACReader::getRawControlName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 117 · function

```
StringView dna::FakeDNACReader::getRawControlName(std::uint16_t index) const
```

AST · строки 117–119

```
118 Возвращает {}
```

<a id="sym-54631"></a>

## dna::FakeDNACReader::getJointCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 121 · function

```
std::uint16_t dna::FakeDNACReader::getJointCount() const
```

AST · строки 121–123

```
122 Возвращает {}
```

<a id="sym-54632"></a>

## dna::FakeDNACReader::getJointName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 125 · function

```
StringView dna::FakeDNACReader::getJointName(std::uint16_t index) const
```

AST · строки 125–127

```
126 Возвращает {}
```

<a id="sym-54633"></a>

## dna::FakeDNACReader::getJointIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 129 · function

```
std::uint16_t dna::FakeDNACReader::getJointIndexListCount() const
```

AST · строки 129–131

```
130 Возвращает {}
```

<a id="sym-54634"></a>

## dna::FakeDNACReader::getJointIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 133 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getJointIndicesForLOD(std::uint16_t lod) const
```

AST · строки 133–135

```
134 Возвращает {}
```

<a id="sym-54635"></a>

## dna::FakeDNACReader::getJointParentIndex

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 137 · function

```
std::uint16_t dna::FakeDNACReader::getJointParentIndex(std::uint16_t index) const
```

AST · строки 137–139

```
138 Возвращает {}
```

<a id="sym-54636"></a>

## dna::FakeDNACReader::getBlendShapeChannelCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 141 · function

```
std::uint16_t dna::FakeDNACReader::getBlendShapeChannelCount() const
```

AST · строки 141–143

```
142 Возвращает {}
```

<a id="sym-54637"></a>

## dna::FakeDNACReader::getBlendShapeChannelName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 145 · function

```
StringView dna::FakeDNACReader::getBlendShapeChannelName(std::uint16_t index) const
```

AST · строки 145–147

```
146 Возвращает {}
```

<a id="sym-54638"></a>

## dna::FakeDNACReader::getBlendShapeChannelIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 149 · function

```
std::uint16_t dna::FakeDNACReader::getBlendShapeChannelIndexListCount() const
```

AST · строки 149–151

```
150 Возвращает {}
```

<a id="sym-54639"></a>

## dna::FakeDNACReader::getBlendShapeChannelIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 153 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getBlendShapeChannelIndicesForLOD(std::uint16_t lod) const
```

AST · строки 153–155

```
154 Возвращает {}
```

<a id="sym-54640"></a>

## dna::FakeDNACReader::getAnimatedMapCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 157 · function

```
std::uint16_t dna::FakeDNACReader::getAnimatedMapCount() const
```

AST · строки 157–159

```
158 Возвращает {}
```

<a id="sym-54641"></a>

## dna::FakeDNACReader::getAnimatedMapIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 161 · function

```
std::uint16_t dna::FakeDNACReader::getAnimatedMapIndexListCount() const
```

AST · строки 161–163

```
162 Возвращает {}
```

<a id="sym-54642"></a>

## dna::FakeDNACReader::getAnimatedMapIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 165 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getAnimatedMapIndicesForLOD(std::uint16_t lod) const
```

AST · строки 165–167

```
166 Возвращает {}
```

<a id="sym-54643"></a>

## dna::FakeDNACReader::getAnimatedMapName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 169 · function

```
StringView dna::FakeDNACReader::getAnimatedMapName(std::uint16_t index) const
```

AST · строки 169–171

```
170 Возвращает {}
```

<a id="sym-54644"></a>

## dna::FakeDNACReader::getMeshCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 173 · function

```
std::uint16_t dna::FakeDNACReader::getMeshCount() const
```

AST · строки 173–175

```
174 Возвращает {}
```

<a id="sym-54645"></a>

## dna::FakeDNACReader::getMeshName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 177 · function

```
StringView dna::FakeDNACReader::getMeshName(std::uint16_t index) const
```

AST · строки 177–179

```
178 Возвращает {}
```

<a id="sym-54646"></a>

## dna::FakeDNACReader::getMeshBlendShapeChannelMappingCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 181 · function

```
std::uint16_t dna::FakeDNACReader::getMeshBlendShapeChannelMappingCount() const
```

AST · строки 181–183

```
182 Возвращает {}
```

<a id="sym-54647"></a>

## dna::FakeDNACReader::getMeshBlendShapeChannelMapping

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 185 · function

```
MeshBlendShapeChannelMapping dna::FakeDNACReader::getMeshBlendShapeChannelMapping(std::uint16_t index) const
```

AST · строки 185–187

```
186 Возвращает {}
```

<a id="sym-54648"></a>

## dna::FakeDNACReader::getMeshBlendShapeChannelMappingIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 189 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getMeshBlendShapeChannelMappingIndicesForLOD(std::uint16_t lod) const
```

AST · строки 189–191

```
190 Возвращает {}
```

<a id="sym-54649"></a>

## dna::FakeDNACReader::getMeshIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 193 · function

```
std::uint16_t dna::FakeDNACReader::getMeshIndexListCount() const
```

AST · строки 193–195

```
194 Возвращает {}
```

<a id="sym-54650"></a>

## dna::FakeDNACReader::getMeshIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 197 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getMeshIndicesForLOD(std::uint16_t lod) const
```

AST · строки 197–199

```
198 Возвращает {}
```

<a id="sym-54651"></a>

## dna::FakeDNACReader::getNeutralJointTranslation

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 201 · function

```
Vector3 dna::FakeDNACReader::getNeutralJointTranslation(std::uint16_t index) const
```

AST · строки 201–203

```
202 Возвращает {}
```

<a id="sym-54652"></a>

## dna::FakeDNACReader::getNeutralJointTranslationXs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 205 · function

```
ConstArrayView<float> dna::FakeDNACReader::getNeutralJointTranslationXs() const
```

AST · строки 205–207

```
206 Возвращает {}
```

<a id="sym-54653"></a>

## dna::FakeDNACReader::getNeutralJointTranslationYs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 209 · function

```
ConstArrayView<float> dna::FakeDNACReader::getNeutralJointTranslationYs() const
```

AST · строки 209–211

```
210 Возвращает {}
```

<a id="sym-54654"></a>

## dna::FakeDNACReader::getNeutralJointTranslationZs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 213 · function

```
ConstArrayView<float> dna::FakeDNACReader::getNeutralJointTranslationZs() const
```

AST · строки 213–215

```
214 Возвращает {}
```

<a id="sym-54655"></a>

## dna::FakeDNACReader::getNeutralJointRotation

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 217 · function

```
Vector3 dna::FakeDNACReader::getNeutralJointRotation(std::uint16_t index) const
```

AST · строки 217–219

```
218 Возвращает {}
```

<a id="sym-54656"></a>

## dna::FakeDNACReader::getNeutralJointRotationXs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 221 · function

```
ConstArrayView<float> dna::FakeDNACReader::getNeutralJointRotationXs() const
```

AST · строки 221–223

```
222 Возвращает {}
```

<a id="sym-54657"></a>

## dna::FakeDNACReader::getNeutralJointRotationYs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 225 · function

```
ConstArrayView<float> dna::FakeDNACReader::getNeutralJointRotationYs() const
```

AST · строки 225–227

```
226 Возвращает {}
```

<a id="sym-54658"></a>

## dna::FakeDNACReader::getNeutralJointRotationZs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 229 · function

```
ConstArrayView<float> dna::FakeDNACReader::getNeutralJointRotationZs() const
```

AST · строки 229–231

```
230 Возвращает {}
```

<a id="sym-54659"></a>

## dna::FakeDNACReader::getGUIToRawInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 234 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getGUIToRawInputIndices() const
```

AST · строки 234–236

```
235 Возвращает {}
```

<a id="sym-54660"></a>

## dna::FakeDNACReader::getGUIToRawOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 238 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getGUIToRawOutputIndices() const
```

AST · строки 238–240

```
239 Возвращает {}
```

<a id="sym-54661"></a>

## dna::FakeDNACReader::getGUIToRawFromValues

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 242 · function

```
ConstArrayView<float> dna::FakeDNACReader::getGUIToRawFromValues() const
```

AST · строки 242–244

```
243 Возвращает {}
```

<a id="sym-54662"></a>

## dna::FakeDNACReader::getGUIToRawToValues

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 246 · function

```
ConstArrayView<float> dna::FakeDNACReader::getGUIToRawToValues() const
```

AST · строки 246–248

```
247 Возвращает {}
```

<a id="sym-54663"></a>

## dna::FakeDNACReader::getGUIToRawSlopeValues

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 250 · function

```
ConstArrayView<float> dna::FakeDNACReader::getGUIToRawSlopeValues() const
```

AST · строки 250–252

```
251 Возвращает {}
```

<a id="sym-54664"></a>

## dna::FakeDNACReader::getGUIToRawCutValues

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 254 · function

```
ConstArrayView<float> dna::FakeDNACReader::getGUIToRawCutValues() const
```

AST · строки 254–256

```
255 Возвращает {}
```

<a id="sym-54665"></a>

## dna::FakeDNACReader::getPSDCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 258 · function

```
std::uint16_t dna::FakeDNACReader::getPSDCount() const
```

AST · строки 258–260

```
259 Возвращает {}
```

<a id="sym-54666"></a>

## dna::FakeDNACReader::getPSDRowIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 262 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getPSDRowIndices() const
```

AST · строки 262–264

```
263 Возвращает {}
```

<a id="sym-54667"></a>

## dna::FakeDNACReader::getPSDColumnIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 266 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getPSDColumnIndices() const
```

AST · строки 266–268

```
267 Возвращает {}
```

<a id="sym-54668"></a>

## dna::FakeDNACReader::getPSDValues

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 270 · function

```
ConstArrayView<float> dna::FakeDNACReader::getPSDValues() const
```

AST · строки 270–272

```
271 Возвращает {}
```

<a id="sym-54669"></a>

## dna::FakeDNACReader::getJointVariableAttributeIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 274 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getJointVariableAttributeIndices(std::uint16_t lod) const
```

AST · строки 274–276

```
275 Возвращает {}
```

<a id="sym-54670"></a>

## dna::FakeDNACReader::getJointRowCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 278 · function

```
std::uint16_t dna::FakeDNACReader::getJointRowCount() const
```

AST · строки 278–280

```
279 Возвращает {}
```

<a id="sym-54671"></a>

## dna::FakeDNACReader::getJointColumnCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 282 · function

```
std::uint16_t dna::FakeDNACReader::getJointColumnCount() const
```

AST · строки 282–284

```
283 Возвращает {}
```

<a id="sym-54672"></a>

## dna::FakeDNACReader::getJointGroupCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 286 · function

```
std::uint16_t dna::FakeDNACReader::getJointGroupCount() const
```

AST · строки 286–288

```
287 Возвращает {}
```

<a id="sym-54673"></a>

## dna::FakeDNACReader::getJointGroupLODs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 290 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getJointGroupLODs(std::uint16_t jointGroupIndex) const
```

AST · строки 290–292

```
291 Возвращает {}
```

<a id="sym-54674"></a>

## dna::FakeDNACReader::getJointGroupInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 294 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getJointGroupInputIndices(std::uint16_t jointGroupIndex) const
```

AST · строки 294–296

```
295 Возвращает {}
```

<a id="sym-54675"></a>

## dna::FakeDNACReader::getJointGroupOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 298 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getJointGroupOutputIndices(std::uint16_t jointGroupIndex) const
```

AST · строки 298–300

```
299 Возвращает {}
```

<a id="sym-54676"></a>

## dna::FakeDNACReader::getJointGroupValues

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 302 · function

```
ConstArrayView<float> dna::FakeDNACReader::getJointGroupValues(std::uint16_t jointGroupIndex) const
```

AST · строки 302–304

```
303 Возвращает {}
```

<a id="sym-54677"></a>

## dna::FakeDNACReader::getJointGroupJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 306 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getJointGroupJointIndices(std::uint16_t jointGroupIndex) const
```

AST · строки 306–308

```
307 Возвращает {}
```

<a id="sym-54678"></a>

## dna::FakeDNACReader::getBlendShapeChannelLODs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 310 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getBlendShapeChannelLODs() const
```

AST · строки 310–312

```
311 Возвращает {}
```

<a id="sym-54679"></a>

## dna::FakeDNACReader::getBlendShapeChannelInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 314 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getBlendShapeChannelInputIndices() const
```

AST · строки 314–316

```
315 Возвращает {}
```

<a id="sym-54680"></a>

## dna::FakeDNACReader::getBlendShapeChannelOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 318 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getBlendShapeChannelOutputIndices() const
```

AST · строки 318–320

```
319 Возвращает {}
```

<a id="sym-54681"></a>

## dna::FakeDNACReader::getAnimatedMapLODs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 322 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getAnimatedMapLODs() const
```

AST · строки 322–324

```
323 Возвращает {}
```

<a id="sym-54682"></a>

## dna::FakeDNACReader::getAnimatedMapInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 326 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getAnimatedMapInputIndices() const
```

AST · строки 326–328

```
327 Возвращает {}
```

<a id="sym-54683"></a>

## dna::FakeDNACReader::getAnimatedMapOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 330 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getAnimatedMapOutputIndices() const
```

AST · строки 330–332

```
331 Возвращает {}
```

<a id="sym-54684"></a>

## dna::FakeDNACReader::getAnimatedMapFromValues

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 334 · function

```
ConstArrayView<float> dna::FakeDNACReader::getAnimatedMapFromValues() const
```

AST · строки 334–336

```
335 Возвращает {}
```

<a id="sym-54685"></a>

## dna::FakeDNACReader::getAnimatedMapToValues

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 338 · function

```
ConstArrayView<float> dna::FakeDNACReader::getAnimatedMapToValues() const
```

AST · строки 338–340

```
339 Возвращает {}
```

<a id="sym-54686"></a>

## dna::FakeDNACReader::getAnimatedMapSlopeValues

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 342 · function

```
ConstArrayView<float> dna::FakeDNACReader::getAnimatedMapSlopeValues() const
```

AST · строки 342–344

```
343 Возвращает {}
```

<a id="sym-54687"></a>

## dna::FakeDNACReader::getAnimatedMapCutValues

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 346 · function

```
ConstArrayView<float> dna::FakeDNACReader::getAnimatedMapCutValues() const
```

AST · строки 346–348

```
347 Возвращает {}
```

<a id="sym-54688"></a>

## dna::FakeDNACReader::getVertexPositionCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 351 · function

```
std::uint32_t dna::FakeDNACReader::getVertexPositionCount(std::uint16_t meshIndex) const
```

AST · строки 351–353

```
352 Возвращает {}
```

<a id="sym-54689"></a>

## dna::FakeDNACReader::getVertexPosition

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 355 · function

```
Position dna::FakeDNACReader::getVertexPosition(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

AST · строки 355–357

```
356 Возвращает {}
```

<a id="sym-54690"></a>

## dna::FakeDNACReader::getVertexPositionXs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 359 · function

```
ConstArrayView<float> dna::FakeDNACReader::getVertexPositionXs(std::uint16_t meshIndex) const
```

AST · строки 359–361

```
360 Возвращает {}
```

<a id="sym-54691"></a>

## dna::FakeDNACReader::getVertexPositionYs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 363 · function

```
ConstArrayView<float> dna::FakeDNACReader::getVertexPositionYs(std::uint16_t meshIndex) const
```

AST · строки 363–365

```
364 Возвращает {}
```

<a id="sym-54692"></a>

## dna::FakeDNACReader::getVertexPositionZs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 367 · function

```
ConstArrayView<float> dna::FakeDNACReader::getVertexPositionZs(std::uint16_t meshIndex) const
```

AST · строки 367–369

```
368 Возвращает {}
```

<a id="sym-54693"></a>

## dna::FakeDNACReader::getVertexTextureCoordinateCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 371 · function

```
std::uint32_t dna::FakeDNACReader::getVertexTextureCoordinateCount(std::uint16_t meshIndex) const
```

AST · строки 371–373

```
372 Возвращает {}
```

<a id="sym-54694"></a>

## dna::FakeDNACReader::getVertexTextureCoordinate

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 375 · function

```
TextureCoordinate dna::FakeDNACReader::getVertexTextureCoordinate(std::uint16_t meshIndex,std::uint32_t textureCoordinateIndex) const
```

AST · строки 375–377

```
376 Возвращает {}
```

<a id="sym-54695"></a>

## dna::FakeDNACReader::getVertexTextureCoordinateUs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 379 · function

```
ConstArrayView<float> dna::FakeDNACReader::getVertexTextureCoordinateUs(std::uint16_t meshIndex) const
```

AST · строки 379–381

```
380 Возвращает {}
```

<a id="sym-54696"></a>

## dna::FakeDNACReader::getVertexTextureCoordinateVs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 383 · function

```
ConstArrayView<float> dna::FakeDNACReader::getVertexTextureCoordinateVs(std::uint16_t meshIndex) const
```

AST · строки 383–385

```
384 Возвращает {}
```

<a id="sym-54697"></a>

## dna::FakeDNACReader::getVertexNormalCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 387 · function

```
std::uint32_t dna::FakeDNACReader::getVertexNormalCount(std::uint16_t meshIndex) const
```

AST · строки 387–389

```
388 Возвращает {}
```

<a id="sym-54698"></a>

## dna::FakeDNACReader::getVertexNormal

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 391 · function

```
Normal dna::FakeDNACReader::getVertexNormal(std::uint16_t meshIndex,std::uint32_t normalIndex) const
```

AST · строки 391–393

```
392 Возвращает {}
```

<a id="sym-54699"></a>

## dna::FakeDNACReader::getVertexNormalXs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 395 · function

```
ConstArrayView<float> dna::FakeDNACReader::getVertexNormalXs(std::uint16_t meshIndex) const
```

AST · строки 395–397

```
396 Возвращает {}
```

<a id="sym-54700"></a>

## dna::FakeDNACReader::getVertexNormalYs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 399 · function

```
ConstArrayView<float> dna::FakeDNACReader::getVertexNormalYs(std::uint16_t meshIndex) const
```

AST · строки 399–401

```
400 Возвращает {}
```

<a id="sym-54701"></a>

## dna::FakeDNACReader::getVertexNormalZs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 403 · function

```
ConstArrayView<float> dna::FakeDNACReader::getVertexNormalZs(std::uint16_t meshIndex) const
```

AST · строки 403–405

```
404 Возвращает {}
```

<a id="sym-54702"></a>

## dna::FakeDNACReader::getFaceCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 407 · function

```
std::uint32_t dna::FakeDNACReader::getFaceCount(std::uint16_t meshIndex) const
```

AST · строки 407–409

```
408 Возвращает {}
```

<a id="sym-54703"></a>

## dna::FakeDNACReader::getFaceVertexLayoutIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 411 · function

```
ConstArrayView<std::uint32_t> dna::FakeDNACReader::getFaceVertexLayoutIndices(std::uint16_t meshIndex,std::uint32_t faceIndex) const
```

AST · строки 411–413

```
412 Возвращает {}
```

<a id="sym-54704"></a>

## dna::FakeDNACReader::getVertexLayoutCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 415 · function

```
std::uint32_t dna::FakeDNACReader::getVertexLayoutCount(std::uint16_t meshIndex) const
```

AST · строки 415–417

```
416 Возвращает {}
```

<a id="sym-54705"></a>

## dna::FakeDNACReader::getVertexLayout

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 419 · function

```
VertexLayout dna::FakeDNACReader::getVertexLayout(std::uint16_t meshIndex,std::uint32_t layoutIndex) const
```

AST · строки 419–421

```
420 Возвращает {}
```

<a id="sym-54706"></a>

## dna::FakeDNACReader::getVertexLayoutPositionIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 423 · function

```
ConstArrayView<std::uint32_t> dna::FakeDNACReader::getVertexLayoutPositionIndices(std::uint16_t meshIndex) const
```

AST · строки 423–425

```
424 Возвращает {}
```

<a id="sym-54707"></a>

## dna::FakeDNACReader::getVertexLayoutTextureCoordinateIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 427 · function

```
ConstArrayView<std::uint32_t> dna::FakeDNACReader::getVertexLayoutTextureCoordinateIndices(std::uint16_t meshIndex) const
```

AST · строки 427–429

```
428 Возвращает {}
```

<a id="sym-54708"></a>

## dna::FakeDNACReader::getVertexLayoutNormalIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 431 · function

```
ConstArrayView<std::uint32_t> dna::FakeDNACReader::getVertexLayoutNormalIndices(std::uint16_t meshIndex) const
```

AST · строки 431–433

```
432 Возвращает {}
```

<a id="sym-54709"></a>

## dna::FakeDNACReader::getMaximumInfluencePerVertex

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 435 · function

```
std::uint16_t dna::FakeDNACReader::getMaximumInfluencePerVertex(std::uint16_t meshIndex) const
```

AST · строки 435–437

```
436 Возвращает {}
```

<a id="sym-54710"></a>

## dna::FakeDNACReader::getSkinWeightsCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 439 · function

```
std::uint32_t dna::FakeDNACReader::getSkinWeightsCount(std::uint16_t meshIndex) const
```

AST · строки 439–441

```
440 Возвращает {}
```

<a id="sym-54711"></a>

## dna::FakeDNACReader::getSkinWeightsValues

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 443 · function

```
ConstArrayView<float> dna::FakeDNACReader::getSkinWeightsValues(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

AST · строки 443–445

```
444 Возвращает {}
```

<a id="sym-54712"></a>

## dna::FakeDNACReader::getSkinWeightsJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 447 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getSkinWeightsJointIndices(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

AST · строки 447–449

```
448 Возвращает {}
```

<a id="sym-54713"></a>

## dna::FakeDNACReader::getBlendShapeTargetCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 451 · function

```
std::uint16_t dna::FakeDNACReader::getBlendShapeTargetCount(std::uint16_t meshIndex) const
```

AST · строки 451–453

```
452 Возвращает {}
```

<a id="sym-54714"></a>

## dna::FakeDNACReader::getBlendShapeChannelIndex

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 455 · function

```
std::uint16_t dna::FakeDNACReader::getBlendShapeChannelIndex(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 455–457

```
456 Возвращает {}
```

<a id="sym-54715"></a>

## dna::FakeDNACReader::getBlendShapeTargetDeltaCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 459 · function

```
std::uint32_t dna::FakeDNACReader::getBlendShapeTargetDeltaCount(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 459–461

```
460 Возвращает {}
```

<a id="sym-54716"></a>

## dna::FakeDNACReader::getBlendShapeTargetDelta

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 463 · function

```
Delta dna::FakeDNACReader::getBlendShapeTargetDelta(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,std::uint32_t deltaIndex) const
```

AST · строки 463–467

```
466 Возвращает {}
```

<a id="sym-54717"></a>

## dna::FakeDNACReader::getBlendShapeTargetDeltaXs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 469 · function

```
ConstArrayView<float> dna::FakeDNACReader::getBlendShapeTargetDeltaXs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 469–472

```
471 Возвращает {}
```

<a id="sym-54718"></a>

## dna::FakeDNACReader::getBlendShapeTargetDeltaYs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 474 · function

```
ConstArrayView<float> dna::FakeDNACReader::getBlendShapeTargetDeltaYs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 474–477

```
476 Возвращает {}
```

<a id="sym-54719"></a>

## dna::FakeDNACReader::getBlendShapeTargetDeltaZs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 479 · function

```
ConstArrayView<float> dna::FakeDNACReader::getBlendShapeTargetDeltaZs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 479–482

```
481 Возвращает {}
```

<a id="sym-54720"></a>

## dna::FakeDNACReader::getBlendShapeTargetVertexIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 484 · function

```
ConstArrayView<std::uint32_t> dna::FakeDNACReader::getBlendShapeTargetVertexIndices(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 484–487

```
486 Возвращает {}
```

<a id="sym-54721"></a>

## dna::FakeDNACReader::getMLControlCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 490 · function

```
std::uint16_t dna::FakeDNACReader::getMLControlCount() const
```

AST · строки 490–492

```
491 Возвращает {}
```

<a id="sym-54722"></a>

## dna::FakeDNACReader::getMLControlName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 494 · function

```
StringView dna::FakeDNACReader::getMLControlName(std::uint16_t index) const
```

AST · строки 494–496

```
495 Возвращает {}
```

<a id="sym-54723"></a>

## dna::FakeDNACReader::getNeuralNetworkCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 498 · function

```
std::uint16_t dna::FakeDNACReader::getNeuralNetworkCount() const
```

AST · строки 498–500

```
499 Возвращает {}
```

<a id="sym-54724"></a>

## dna::FakeDNACReader::getNeuralNetworkIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 502 · function

```
std::uint16_t dna::FakeDNACReader::getNeuralNetworkIndexListCount() const
```

AST · строки 502–504

```
503 Возвращает {}
```

<a id="sym-54725"></a>

## dna::FakeDNACReader::getNeuralNetworkIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 506 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getNeuralNetworkIndicesForLOD(std::uint16_t lod) const
```

AST · строки 506–508

```
507 Возвращает {}
```

<a id="sym-54726"></a>

## dna::FakeDNACReader::getMeshRegionCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 510 · function

```
std::uint16_t dna::FakeDNACReader::getMeshRegionCount(std::uint16_t meshIndex) const
```

AST · строки 510–512

```
511 Возвращает {}
```

<a id="sym-54727"></a>

## dna::FakeDNACReader::getMeshRegionName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 514 · function

```
StringView dna::FakeDNACReader::getMeshRegionName(std::uint16_t meshIndex,std::uint16_t regionIndex) const
```

AST · строки 514–516

```
515 Возвращает {}
```

<a id="sym-54728"></a>

## dna::FakeDNACReader::getNeuralNetworkIndicesForMeshRegion

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 518 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getNeuralNetworkIndicesForMeshRegion(std::uint16_t meshIndex,std::uint16_t regionIndex) const
```

AST · строки 518–521

```
520 Возвращает {}
```

<a id="sym-54729"></a>

## dna::FakeDNACReader::getNeuralNetworkInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 523 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getNeuralNetworkInputIndices(std::uint16_t neuralNetIndex) const
```

AST · строки 523–525

```
524 Возвращает {}
```

<a id="sym-54730"></a>

## dna::FakeDNACReader::getNeuralNetworkOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 527 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getNeuralNetworkOutputIndices(std::uint16_t neuralNetIndex) const
```

AST · строки 527–529

```
528 Возвращает {}
```

<a id="sym-54731"></a>

## dna::FakeDNACReader::getNeuralNetworkLayerCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 531 · function

```
std::uint16_t dna::FakeDNACReader::getNeuralNetworkLayerCount(std::uint16_t neuralNetIndex) const
```

AST · строки 531–533

```
532 Возвращает {}
```

<a id="sym-54732"></a>

## dna::FakeDNACReader::getNeuralNetworkLayerActivationFunction

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 535 · function

```
ActivationFunction dna::FakeDNACReader::getNeuralNetworkLayerActivationFunction(std::uint16_t neuralNetIndex,std::uint16_t layerIndex) const
```

AST · строки 535–538

```
537 Возвращает {}
```

<a id="sym-54733"></a>

## dna::FakeDNACReader::getNeuralNetworkLayerActivationFunctionParameters

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 540 · function

```
ConstArrayView<float> dna::FakeDNACReader::getNeuralNetworkLayerActivationFunctionParameters(std::uint16_t neuralNetIndex,std::uint16_t layerIndex) const
```

AST · строки 540–543

```
542 Возвращает {}
```

<a id="sym-54734"></a>

## dna::FakeDNACReader::getNeuralNetworkLayerBiases

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 545 · function

```
ConstArrayView<float> dna::FakeDNACReader::getNeuralNetworkLayerBiases(std::uint16_t neuralNetIndex,std::uint16_t layerIndex) const
```

AST · строки 545–547

```
546 Возвращает {}
```

<a id="sym-54735"></a>

## dna::FakeDNACReader::getNeuralNetworkLayerWeights

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 549 · function

```
ConstArrayView<float> dna::FakeDNACReader::getNeuralNetworkLayerWeights(std::uint16_t neuralNetIndex,std::uint16_t layerIndex) const
```

AST · строки 549–551

```
550 Возвращает {}
```

<a id="sym-54736"></a>

## dna::FakeDNACReader::getRBFPoseCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 553 · function

```
std::uint16_t dna::FakeDNACReader::getRBFPoseCount() const
```

AST · строки 553–555

```
554 Возвращает {}
```

<a id="sym-54737"></a>

## dna::FakeDNACReader::getRBFPoseName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 557 · function

```
StringView dna::FakeDNACReader::getRBFPoseName(std::uint16_t poseIndex) const
```

AST · строки 557–559

```
558 Возвращает {}
```

<a id="sym-54738"></a>

## dna::FakeDNACReader::getRBFPoseJointOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 561 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getRBFPoseJointOutputIndices(std::uint16_t poseIndex) const
```

AST · строки 561–563

```
562 Возвращает {}
```

<a id="sym-54739"></a>

## dna::FakeDNACReader::getRBFPoseBlendShapeChannelOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 565 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getRBFPoseBlendShapeChannelOutputIndices(std::uint16_t poseIndex) const
```

AST · строки 565–567

```
566 Возвращает {}
```

<a id="sym-54740"></a>

## dna::FakeDNACReader::getRBFPoseAnimatedMapOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 569 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getRBFPoseAnimatedMapOutputIndices(std::uint16_t poseIndex) const
```

AST · строки 569–571

```
570 Возвращает {}
```

<a id="sym-54741"></a>

## dna::FakeDNACReader::getRBFPoseJointOutputValues

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 573 · function

```
ConstArrayView<float> dna::FakeDNACReader::getRBFPoseJointOutputValues(std::uint16_t poseIndex) const
```

AST · строки 573–575

```
574 Возвращает {}
```

<a id="sym-54742"></a>

## dna::FakeDNACReader::getRBFPoseScale

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 577 · function

```
float dna::FakeDNACReader::getRBFPoseScale(std::uint16_t poseIndex) const
```

AST · строки 577–579

```
578 Возвращает {}
```

<a id="sym-54743"></a>

## dna::FakeDNACReader::getRBFPoseControlCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 581 · function

```
std::uint16_t dna::FakeDNACReader::getRBFPoseControlCount() const
```

AST · строки 581–583

```
582 Возвращает {}
```

<a id="sym-54744"></a>

## dna::FakeDNACReader::getRBFPoseControlName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 585 · function

```
StringView dna::FakeDNACReader::getRBFPoseControlName(std::uint16_t poseControlIndex) const
```

AST · строки 585–587

```
586 Возвращает {}
```

<a id="sym-54745"></a>

## dna::FakeDNACReader::getRBFPoseInputControlIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 589 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getRBFPoseInputControlIndices(std::uint16_t poseIndex) const
```

AST · строки 589–591

```
590 Возвращает {}
```

<a id="sym-54746"></a>

## dna::FakeDNACReader::getRBFPoseOutputControlIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 593 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getRBFPoseOutputControlIndices(std::uint16_t poseIndex) const
```

AST · строки 593–595

```
594 Возвращает {}
```

<a id="sym-54747"></a>

## dna::FakeDNACReader::getRBFPoseOutputControlWeights

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 597 · function

```
ConstArrayView<float> dna::FakeDNACReader::getRBFPoseOutputControlWeights(std::uint16_t poseIndex) const
```

AST · строки 597–599

```
598 Возвращает {}
```

<a id="sym-54748"></a>

## dna::FakeDNACReader::getRBFSolverCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 601 · function

```
std::uint16_t dna::FakeDNACReader::getRBFSolverCount() const
```

AST · строки 601–603

```
602 Возвращает {}
```

<a id="sym-54749"></a>

## dna::FakeDNACReader::getRBFSolverIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 605 · function

```
std::uint16_t dna::FakeDNACReader::getRBFSolverIndexListCount() const
```

AST · строки 605–607

```
606 Возвращает {}
```

<a id="sym-54750"></a>

## dna::FakeDNACReader::getRBFSolverIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 609 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getRBFSolverIndicesForLOD(std::uint16_t lod) const
```

AST · строки 609–611

```
610 Возвращает {}
```

<a id="sym-54751"></a>

## dna::FakeDNACReader::getRBFSolverName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 613 · function

```
StringView dna::FakeDNACReader::getRBFSolverName(std::uint16_t solverIndex) const
```

AST · строки 613–615

```
614 Возвращает {}
```

<a id="sym-54752"></a>

## dna::FakeDNACReader::getRBFSolverRawControlIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 617 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getRBFSolverRawControlIndices(std::uint16_t solverIndex) const
```

AST · строки 617–619

```
618 Возвращает {}
```

<a id="sym-54753"></a>

## dna::FakeDNACReader::getRBFSolverPoseIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 621 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getRBFSolverPoseIndices(std::uint16_t solverIndex) const
```

AST · строки 621–623

```
622 Возвращает {}
```

<a id="sym-54754"></a>

## dna::FakeDNACReader::getRBFSolverRawControlValues

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 625 · function

```
ConstArrayView<float> dna::FakeDNACReader::getRBFSolverRawControlValues(std::uint16_t solverIndex) const
```

AST · строки 625–627

```
626 Возвращает {}
```

<a id="sym-54755"></a>

## dna::FakeDNACReader::getRBFSolverType

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 629 · function

```
RBFSolverType dna::FakeDNACReader::getRBFSolverType(std::uint16_t solverIndex) const
```

AST · строки 629–631

```
630 Возвращает {}
```

<a id="sym-54756"></a>

## dna::FakeDNACReader::getRBFSolverRadius

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 633 · function

```
float dna::FakeDNACReader::getRBFSolverRadius(std::uint16_t solverIndex) const
```

AST · строки 633–635

```
634 Возвращает {}
```

<a id="sym-54757"></a>

## dna::FakeDNACReader::getRBFSolverAutomaticRadius

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 637 · function

```
AutomaticRadius dna::FakeDNACReader::getRBFSolverAutomaticRadius(std::uint16_t solverIndex) const
```

AST · строки 637–639

```
638 Возвращает {}
```

<a id="sym-54758"></a>

## dna::FakeDNACReader::getRBFSolverWeightThreshold

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 641 · function

```
float dna::FakeDNACReader::getRBFSolverWeightThreshold(std::uint16_t solverIndex) const
```

AST · строки 641–643

```
642 Возвращает {}
```

<a id="sym-54759"></a>

## dna::FakeDNACReader::getRBFSolverDistanceMethod

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 645 · function

```
RBFDistanceMethod dna::FakeDNACReader::getRBFSolverDistanceMethod(std::uint16_t solverIndex) const
```

AST · строки 645–647

```
646 Возвращает {}
```

<a id="sym-54760"></a>

## dna::FakeDNACReader::getRBFSolverNormalizeMethod

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 649 · function

```
RBFNormalizeMethod dna::FakeDNACReader::getRBFSolverNormalizeMethod(std::uint16_t solverIndex) const
```

AST · строки 649–651

```
650 Возвращает {}
```

<a id="sym-54761"></a>

## dna::FakeDNACReader::getRBFSolverFunctionType

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 653 · function

```
RBFFunctionType dna::FakeDNACReader::getRBFSolverFunctionType(std::uint16_t solverIndex) const
```

AST · строки 653–655

```
654 Возвращает {}
```

<a id="sym-54762"></a>

## dna::FakeDNACReader::getRBFSolverTwistAxis

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 657 · function

```
TwistAxis dna::FakeDNACReader::getRBFSolverTwistAxis(std::uint16_t solverIndex) const
```

AST · строки 657–659

```
658 Возвращает {}
```

<a id="sym-54763"></a>

## dna::FakeDNACReader::getJointTranslationRepresentation

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 661 · function

```
TranslationRepresentation dna::FakeDNACReader::getJointTranslationRepresentation(std::uint16_t jointIndex) const
```

AST · строки 661–663

```
662 Возвращает {}
```

<a id="sym-54764"></a>

## dna::FakeDNACReader::getJointRotationRepresentation

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 665 · function

```
RotationRepresentation dna::FakeDNACReader::getJointRotationRepresentation(std::uint16_t jointIndex) const
```

AST · строки 665–667

```
666 Возвращает {}
```

<a id="sym-54765"></a>

## dna::FakeDNACReader::getJointScaleRepresentation

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 669 · function

```
ScaleRepresentation dna::FakeDNACReader::getJointScaleRepresentation(std::uint16_t jointIndex) const
```

AST · строки 669–671

```
670 Возвращает {}
```

<a id="sym-54766"></a>

## dna::FakeDNACReader::getTwistCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 673 · function

```
std::uint16_t dna::FakeDNACReader::getTwistCount() const
```

AST · строки 673–675

```
674 Возвращает {}
```

<a id="sym-54767"></a>

## dna::FakeDNACReader::getTwistSetupTwistAxis

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 677 · function

```
TwistAxis dna::FakeDNACReader::getTwistSetupTwistAxis(std::uint16_t twistIndex) const
```

AST · строки 677–679

```
678 Возвращает {}
```

<a id="sym-54768"></a>

## dna::FakeDNACReader::getTwistInputControlIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 681 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getTwistInputControlIndices(std::uint16_t twistIndex) const
```

AST · строки 681–683

```
682 Возвращает {}
```

<a id="sym-54769"></a>

## dna::FakeDNACReader::getTwistOutputJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 685 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getTwistOutputJointIndices(std::uint16_t twistIndex) const
```

AST · строки 685–687

```
686 Возвращает {}
```

<a id="sym-54770"></a>

## dna::FakeDNACReader::getTwistBlendWeights

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 689 · function

```
ConstArrayView<float> dna::FakeDNACReader::getTwistBlendWeights(std::uint16_t twistIndex) const
```

AST · строки 689–691

```
690 Возвращает {}
```

<a id="sym-54771"></a>

## dna::FakeDNACReader::getSwingCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 693 · function

```
std::uint16_t dna::FakeDNACReader::getSwingCount() const
```

AST · строки 693–695

```
694 Возвращает {}
```

<a id="sym-54772"></a>

## dna::FakeDNACReader::getSwingSetupTwistAxis

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 697 · function

```
TwistAxis dna::FakeDNACReader::getSwingSetupTwistAxis(std::uint16_t swingIndex) const
```

AST · строки 697–699

```
698 Возвращает {}
```

<a id="sym-54773"></a>

## dna::FakeDNACReader::getSwingInputControlIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 701 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getSwingInputControlIndices(std::uint16_t swingIndex) const
```

AST · строки 701–703

```
702 Возвращает {}
```

<a id="sym-54774"></a>

## dna::FakeDNACReader::getSwingOutputJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 705 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getSwingOutputJointIndices(std::uint16_t swingIndex) const
```

AST · строки 705–707

```
706 Возвращает {}
```

<a id="sym-54775"></a>

## dna::FakeDNACReader::getSwingBlendWeights

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 709 · function

```
ConstArrayView<float> dna::FakeDNACReader::getSwingBlendWeights(std::uint16_t swingIndex) const
```

AST · строки 709–711

```
710 Возвращает {}
```

<a id="sym-54776"></a>

## dna::FakeDNACReader::getMLTypeCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 713 · function

```
std::uint16_t dna::FakeDNACReader::getMLTypeCount() const
```

AST · строки 713–715

```
714 Возвращает {}
```

<a id="sym-54777"></a>

## dna::FakeDNACReader::getMLOperationSetCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 717 · function

```
std::uint16_t dna::FakeDNACReader::getMLOperationSetCount(std::uint16_t mlTypeIndex) const
```

AST · строки 717–719

```
718 Возвращает {}
```

<a id="sym-54778"></a>

## dna::FakeDNACReader::getMLOperationCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 721 · function

```
std::uint16_t dna::FakeDNACReader::getMLOperationCount(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

AST · строки 721–723

```
722 Возвращает {}
```

<a id="sym-54779"></a>

## dna::FakeDNACReader::getMLOperationType

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 725 · function

```
MachineLearnedBehaviorOperationType dna::FakeDNACReader::getMLOperationType(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

AST · строки 725–729

```
728 Возвращает {}
```

<a id="sym-54780"></a>

## dna::FakeDNACReader::getMLOperationParameters

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 731 · function

```
ConstArrayView<std::uint32_t> dna::FakeDNACReader::getMLOperationParameters(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

AST · строки 731–735

```
734 Возвращает {}
```

<a id="sym-54781"></a>

## dna::FakeDNACReader::getMLOperationDependencyOperationSetIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 737 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getMLOperationDependencyOperationSetIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

AST · строки 737–741

```
740 Возвращает {}
```

<a id="sym-54782"></a>

## dna::FakeDNACReader::getMLOperationDependencyOperationIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 743 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getMLOperationDependencyOperationIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

AST · строки 743–747

```
746 Возвращает {}
```

<a id="sym-54783"></a>

## dna::FakeDNACReader::getMLOperationIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 749 · function

```
std::uint16_t dna::FakeDNACReader::getMLOperationIndexListCount(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

AST · строки 749–751

```
750 Возвращает {}
```

<a id="sym-54784"></a>

## dna::FakeDNACReader::getMLOperationIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 753 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getMLOperationIndicesForLOD(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t lod) const
```

AST · строки 753–757

```
756 Возвращает {}
```

<a id="sym-54785"></a>

## dna::FakeDNACReader::getMLJointsInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 759 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getMLJointsInputIndices() const
```

AST · строки 759–761

```
760 Возвращает {}
```

<a id="sym-54786"></a>

## dna::FakeDNACReader::getMLJointsOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 763 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getMLJointsOutputIndices() const
```

AST · строки 763–765

```
764 Возвращает {}
```

<a id="sym-54787"></a>

## dna::FakeDNACReader::getMLJointsParameterKeys

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 767 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getMLJointsParameterKeys() const
```

AST · строки 767–769

```
768 Возвращает {}
```

<a id="sym-54788"></a>

## dna::FakeDNACReader::getMLJointsParameterValues

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 771 · function

```
ConstArrayView<std::uint16_t> dna::FakeDNACReader::getMLJointsParameterValues() const
```

AST · строки 771–773

```
772 Возвращает {}
```

<a id="sym-54789"></a>

## dna::FakeDNACReader::unload

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/FakeDNACReader.h, строка 775 · function

```
void dna::FakeDNACReader::unload(DataLayer layer)
```

AST · строки 775–776

```
775 Пустое тело функции.
```

<a id="sym-54790"></a>

## JointDNAReader::~JointDNAReader

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/JointDNAReader.cpp, строка 5 · prototype

```
JointDNAReader::~JointDNAReader()
```

Явное объявление · строки 5–5

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-54791"></a>

## JointDNAReader::JointDNAReader

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/JointDNAReader.h, строка 15 · function

```
JointDNAReader::JointDNAReader(dnac::MemoryResource * memRes=nullptr)
```

AST · строки 15–70

```
15 Инициализирует — : jointNames{memRes}, jointIndicesPerLOD{memRes}, jointHierarchy{memRes}, neutralJointTranslations{memRes}, neutralJointRotations{memRes}, jointGroupCount{}, jointGroupJointIndices{memRes}, jointGroupLODs{memRes}, jointGroupInputIndices{memRes}, jointGroupOutputIndices{memRes}, jointGroupValues{memRes}, skinWeightsValues{memRes}, skinWeightsJointIndices{memRes}
30 Записывает в lodCount значение 2u
32 Вызывает jointNames.assign({{"JA", memRes}, {"JB", memRes}, {"JC", memRes}, {"JD", memRes}})
34 Вызывает jointIndicesPerLOD.resize(lodCount)
35 Вызывает jointIndicesPerLOD[0].assign({0u, 1u, 2u})
36 Вызывает jointIndicesPerLOD[1].assign({0u, 1u})
38 Объявляет — std::uint16_t hierarchy[] = {0, 0, 1, 2};
39 Вызывает jointHierarchy.assign(hierarchy, hierarchy + 4)
41 Объявляет — float jxs[] = {1.0f, 4.0f, 7.0f, 10.0f};
42 Объявляет — float jys[] = {2.0f, 5.0f, 8.0f, 11.0f};
43 Объявляет — float jzs[] = {3.0f, 6.0f, 9.0f, 12.0f};
44 Вызывает neutralJointTranslations.xs.assign(jxs, jxs + 4ul)
45 Вызывает neutralJointTranslations.ys.assign(jys, jys + 4ul)
46 Вызывает neutralJointTranslations.zs.assign(jzs, jzs + 4ul)
47 Вызывает neutralJointRotations.xs.assign(jxs, jxs + 4ul)
48 Вызывает neutralJointRotations.ys.assign(jys, jys + 4ul)
49 Вызывает neutralJointRotations.zs.assign(jzs, jzs + 4ul)
51 Записывает в jointGroupCount значение 1u
53 Вызывает jointGroupJointIndices.assign({0, 1, 2})
54 Вызывает jointGroupLODs.assign({4, 2})
55 Вызывает jointGroupInputIndices.assign({13, 56, 120})
56 Вызывает jointGroupOutputIndices.assign({8, 9, 17, 18})
57 Вызывает jointGroupValues.assign({0.5f, 0.2f, 0.3f, 0.25f, 0.4f, 0.15f, 0.1f, 0.1f, 0.9f, 0.1f, 0.75f, 1.0f})
59 Вызывает skinWeightsJointIndices.resize(4u)
60 Вызывает skinWeightsJointIndices[0].assign({0, 1, 2})
61 Вызывает skinWeightsJointIndices[1].assign({0, 1})
62 Вызывает skinWeightsJointIndices[2].assign({1, 2})
63 Вызывает skinWeightsJointIndices[3].assign({1})
65 Вызывает skinWeightsValues.resize(4u)
66 Вызывает skinWeightsValues[0].assign({0.1f, 0.7f, 0.2f})
67 Вызывает skinWeightsValues[1].assign({0.2f, 0.8f})
68 Вызывает skinWeightsValues[2].assign({0.4f, 0.6f})
69 Вызывает skinWeightsValues[3].assign({1.0f})
```

<a id="sym-54792"></a>

## JointDNAReader::~JointDNAReader

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/JointDNAReader.h, строка 72 · prototype

```
JointDNAReader::~JointDNAReader()
```

[Разбор связанной реализации](symbols-0055.md#sym-54790)

<a id="sym-54793"></a>

## JointDNAReader::getLODCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/JointDNAReader.h, строка 74 · function

```
std::uint16_t JointDNAReader::getLODCount() const
```

AST · строки 74–76

```
75 Возвращает lodCount
```

<a id="sym-54794"></a>

## JointDNAReader::getJointIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/JointDNAReader.h, строка 78 · function

```
std::uint16_t JointDNAReader::getJointIndexListCount() const
```

AST · строки 78–80

```
79 Возвращает static_cast<std::uint16_t>(jointIndicesPerLOD.size())
```

<a id="sym-54795"></a>

## JointDNAReader::getJointIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/JointDNAReader.h, строка 82 · function

```
dnac::ConstArrayView<std::uint16_t> JointDNAReader::getJointIndicesForLOD(std::uint16_t lod) const
```

AST · строки 82–84

```
83 Возвращает dnac::ConstArrayView<std::uint16_t>(jointIndicesPerLOD[lod])
```

<a id="sym-54796"></a>

## JointDNAReader::getJointParentIndex

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/JointDNAReader.h, строка 86 · function

```
std::uint16_t JointDNAReader::getJointParentIndex(std::uint16_t index) const
```

Возвращает результат индексирования jointHierarchy значением index. Проверка допустимости индекса внутри оператора [] зависит от типа jointHierarchy.

AST · строки 86–88

```
87 Возвращает jointHierarchy[index]
```

<a id="sym-54797"></a>

## JointDNAReader::getJointCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/JointDNAReader.h, строка 90 · function

```
std::uint16_t JointDNAReader::getJointCount() const
```

AST · строки 90–92

```
91 Возвращает static_cast<std::uint16_t>(jointNames.size())
```

<a id="sym-54798"></a>

## JointDNAReader::getJointName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/JointDNAReader.h, строка 94 · function

```
dnac::StringView JointDNAReader::getJointName(std::uint16_t i) const
```

AST · строки 94–96

```
95 Возвращает dnac::StringView{jointNames[i]}
```

<a id="sym-54799"></a>

## JointDNAReader::getMeshCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/JointDNAReader.h, строка 98 · function

```
std::uint16_t JointDNAReader::getMeshCount() const
```

AST · строки 98–100

```
99 Возвращает 1
```

<a id="sym-54800"></a>

## JointDNAReader::getMeshName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/JointDNAReader.h, строка 102 · function

```
dnac::StringView JointDNAReader::getMeshName(std::uint16_t) const
```

AST · строки 102–104

```
103 Возвращает dnac::StringView{"M", 1ul}
```

<a id="sym-54801"></a>

## JointDNAReader::getNeutralJointTranslation

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/JointDNAReader.h, строка 106 · function

```
dnac::Vector3 JointDNAReader::getNeutralJointTranslation(std::uint16_t index) const
```

AST · строки 106–110

```
107 Возвращает dnac::Vector3{neutralJointTranslations.xs[index], neutralJointTranslations.ys[index], neutralJointTranslations.zs[index]}
```

<a id="sym-54802"></a>

## JointDNAReader::getNeutralJointTranslationXs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/JointDNAReader.h, строка 112 · function

```
dnac::ConstArrayView<float> JointDNAReader::getNeutralJointTranslationXs() const
```

AST · строки 112–114

```
113 Возвращает dnac::ConstArrayView<float>{neutralJointTranslations.xs}
```

<a id="sym-54803"></a>

## JointDNAReader::getNeutralJointTranslationYs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/JointDNAReader.h, строка 116 · function

```
dnac::ConstArrayView<float> JointDNAReader::getNeutralJointTranslationYs() const
```

AST · строки 116–118

```
117 Возвращает dnac::ConstArrayView<float>{neutralJointTranslations.ys}
```

<a id="sym-54804"></a>

## JointDNAReader::getNeutralJointTranslationZs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/JointDNAReader.h, строка 120 · function

```
dnac::ConstArrayView<float> JointDNAReader::getNeutralJointTranslationZs() const
```

AST · строки 120–122

```
121 Возвращает dnac::ConstArrayView<float>{neutralJointTranslations.zs}
```

<a id="sym-54805"></a>

## JointDNAReader::getNeutralJointRotation

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/JointDNAReader.h, строка 124 · function

```
dnac::Vector3 JointDNAReader::getNeutralJointRotation(std::uint16_t index) const
```

AST · строки 124–126

```
125 Возвращает dnac::Vector3{neutralJointRotations.xs[index], neutralJointRotations.ys[index], neutralJointRotations.zs[index]}
```

<a id="sym-54806"></a>

## JointDNAReader::getNeutralJointRotationXs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/JointDNAReader.h, строка 128 · function

```
dnac::ConstArrayView<float> JointDNAReader::getNeutralJointRotationXs() const
```

AST · строки 128–130

```
129 Возвращает dnac::ConstArrayView<float>{neutralJointRotations.xs}
```

<a id="sym-54807"></a>

## JointDNAReader::getNeutralJointRotationYs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/JointDNAReader.h, строка 132 · function

```
dnac::ConstArrayView<float> JointDNAReader::getNeutralJointRotationYs() const
```

AST · строки 132–134

```
133 Возвращает dnac::ConstArrayView<float>{neutralJointRotations.ys}
```

<a id="sym-54808"></a>

## JointDNAReader::getNeutralJointRotationZs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/JointDNAReader.h, строка 136 · function

```
dnac::ConstArrayView<float> JointDNAReader::getNeutralJointRotationZs() const
```

AST · строки 136–138

```
137 Возвращает dnac::ConstArrayView<float>{neutralJointRotations.zs}
```

<a id="sym-54809"></a>

## JointDNAReader::getJointGroupCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/JointDNAReader.h, строка 140 · function

```
std::uint16_t JointDNAReader::getJointGroupCount() const
```

AST · строки 140–142

```
141 Возвращает jointGroupCount
```

<a id="sym-54810"></a>

## JointDNAReader::getJointGroupJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/JointDNAReader.h, строка 144 · function

```
dnac::ConstArrayView<std::uint16_t> JointDNAReader::getJointGroupJointIndices(std::uint16_t) const
```

AST · строки 144–146

```
145 Возвращает dnac::ConstArrayView<std::uint16_t>{jointGroupJointIndices}
```

<a id="sym-54811"></a>

## JointDNAReader::getJointGroupLODs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/JointDNAReader.h, строка 148 · function

```
dnac::ConstArrayView<std::uint16_t> JointDNAReader::getJointGroupLODs(std::uint16_t) const
```

AST · строки 148–150

```
149 Возвращает dnac::ConstArrayView<std::uint16_t>{jointGroupLODs}
```

<a id="sym-54812"></a>

## JointDNAReader::getJointGroupInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/JointDNAReader.h, строка 152 · function

```
dnac::ConstArrayView<std::uint16_t> JointDNAReader::getJointGroupInputIndices(std::uint16_t) const
```

AST · строки 152–154

```
153 Возвращает dnac::ConstArrayView<std::uint16_t>{jointGroupInputIndices}
```

<a id="sym-54813"></a>

## JointDNAReader::getJointGroupOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/JointDNAReader.h, строка 156 · function

```
dnac::ConstArrayView<std::uint16_t> JointDNAReader::getJointGroupOutputIndices(std::uint16_t) const
```

AST · строки 156–158

```
157 Возвращает dnac::ConstArrayView<std::uint16_t>{jointGroupOutputIndices}
```

<a id="sym-54814"></a>

## JointDNAReader::getJointGroupValues

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/JointDNAReader.h, строка 160 · function

```
dnac::ConstArrayView<float> JointDNAReader::getJointGroupValues(std::uint16_t) const
```

AST · строки 160–162

```
161 Возвращает dnac::ConstArrayView<float>{jointGroupValues}
```

<a id="sym-54815"></a>

## JointDNAReader::getSkinWeightsCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/JointDNAReader.h, строка 164 · function

```
std::uint32_t JointDNAReader::getSkinWeightsCount(std::uint16_t) const
```

AST · строки 164–166

```
165 Возвращает static_cast<std::uint32_t>(skinWeightsJointIndices.size())
```

<a id="sym-54816"></a>

## JointDNAReader::getSkinWeightsValues

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/JointDNAReader.h, строка 168 · function

```
dnac::ConstArrayView<float> JointDNAReader::getSkinWeightsValues(std::uint16_t,std::uint32_t vertexIndex) const
```

AST · строки 168–170

```
169 Возвращает dnac::ConstArrayView<float>{skinWeightsValues[vertexIndex]}
```

<a id="sym-54817"></a>

## JointDNAReader::getSkinWeightsJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/JointDNAReader.h, строка 172 · function

```
dnac::ConstArrayView<std::uint16_t> JointDNAReader::getSkinWeightsJointIndices(std::uint16_t,std::uint32_t vertexIndex) const
```

AST · строки 172–175

```
174 Возвращает dnac::ConstArrayView<std::uint16_t>{skinWeightsJointIndices[vertexIndex]}
```

<a id="sym-54818"></a>

## MeshDNAReader::~MeshDNAReader

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/MeshDNAReader.cpp, строка 5 · prototype

```
MeshDNAReader::~MeshDNAReader()
```

Явное объявление · строки 5–5

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-54819"></a>

## MeshDNAReader::MeshDNAReader

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/MeshDNAReader.h, строка 18 · function

```
MeshDNAReader::MeshDNAReader(dnac::MemoryResource * memRes=nullptr)
```

AST · строки 18–74

```
18 Инициализирует — : blendShapeNames{memRes}, blendShapeChannelIndicesPerLOD{memRes}, meshNames{memRes}, meshBlendShapeChannelMappings{memRes}, meshBlendShapeChannelMappingIndicesPerLOD{memRes}, meshIndicesPerLOD{memRes}, vertexPositions{memRes}
27 Записывает в lodCount значение 2u
29 Вызывает meshNames.assign({{"mesh0", memRes}, {"mesh1", memRes}, {"mesh2", memRes}})
30 Вызывает blendShapeNames.assign({{"blendshape0", memRes}, {"blendshape1", memRes}, {"blendshape2", memRes}, {"blendshape3", memRes}, {"blendshape4", memRes}, {"blendshape5", memRes}})
36 Вызывает blendShapeChannelIndicesPerLOD.resize(lodCount)
37 Вызывает blendShapeChannelIndicesPerLOD[0].assign({0u, 1u, 2u, 3u, 4u, 5u})
38 Вызывает blendShapeChannelIndicesPerLOD[1].assign({2u, 3u, 4u, 5u})
40 Записывает в meshBlendShapeChannelMappings значение { dna::MeshBlendShapeChannelMapping{0, 0}, // mesh0 - blendshape0 dna::MeshBlendShapeChannelMapping{0, 1}, // mesh0 - blendshape1 dna::MeshBlendShapeChannelMapping{1, 2}, // mesh1 - blendshape2 dna::MeshBlendShapeChannelMapping{1, 3}, // mesh1 - blendshape3 dna::MeshBlendShapeChannelMapping{2, 4}, // mesh2 - blendshape4 dna::MeshBlendShapeChannelMapping{2, 5} // mesh2 - blendshape5 }
48 Записывает в meshBlendShapeChannelMappingIndicesPerLOD значение { {0, 1, 2, 3, 4, 5}, // lod-0 {2, 3, 4, 5} // lod-1 }
52 Записывает в meshIndicesPerLOD значение { {0, 1, 2}, // lod-0 {1, 2} // lod-1 }
56 Записывает в vertexPositions значение {{ // mesh1 {0.0f, 0.0f, 0.0f}, // Xs {1.0f, 1.0f, 1.0f}, // Ys {2.0f, 2.0f, 2.0f} // Zs }, { // mesh2 {3.0f, 3.0f}, // Xs {4.0f, 4.0f}, // Ys {5.0f, 5.0f} // Zs }, { // mesh3 {6.0f, 6.0f}, // Xs {7.0f, 7.0f}, // Ys {8.0f, 8.0f} // Zs }}
```

<a id="sym-54820"></a>

## MeshDNAReader::~MeshDNAReader

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/MeshDNAReader.h, строка 76 · prototype

```
MeshDNAReader::~MeshDNAReader()
```

[Разбор связанной реализации](symbols-0055.md#sym-54818)

<a id="sym-54821"></a>

## MeshDNAReader::getLODCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/MeshDNAReader.h, строка 78 · function

```
std::uint16_t MeshDNAReader::getLODCount() const
```

AST · строки 78–80

```
79 Возвращает lodCount
```

<a id="sym-54822"></a>

## MeshDNAReader::getMeshCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/MeshDNAReader.h, строка 82 · function

```
std::uint16_t MeshDNAReader::getMeshCount() const
```

AST · строки 82–84

```
83 Возвращает static_cast<std::uint16_t>(meshNames.size())
```

<a id="sym-54823"></a>

## MeshDNAReader::getMeshName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/MeshDNAReader.h, строка 86 · function

```
dnac::StringView MeshDNAReader::getMeshName(std::uint16_t index) const
```

AST · строки 86–88

```
87 Возвращает dnac::StringView{meshNames[index]}
```

<a id="sym-54824"></a>

## MeshDNAReader::getBlendShapeChannelCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/MeshDNAReader.h, строка 90 · function

```
std::uint16_t MeshDNAReader::getBlendShapeChannelCount() const
```

AST · строки 90–92

```
91 Возвращает static_cast<std::uint16_t>(blendShapeNames.size())
```

<a id="sym-54825"></a>

## MeshDNAReader::getBlendShapeChannelName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/MeshDNAReader.h, строка 94 · function

```
dnac::StringView MeshDNAReader::getBlendShapeChannelName(std::uint16_t index) const
```

AST · строки 94–96

```
95 Возвращает dnac::StringView{blendShapeNames[index]}
```

<a id="sym-54826"></a>

## MeshDNAReader::getBlendShapeChannelIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/MeshDNAReader.h, строка 98 · function

```
dnac::ConstArrayView<std::uint16_t> MeshDNAReader::getBlendShapeChannelIndicesForLOD(std::uint16_t lod) const
```

AST · строки 98–100

```
99 Возвращает dnac::ConstArrayView<std::uint16_t>{blendShapeChannelIndicesPerLOD[lod]}
```

<a id="sym-54827"></a>

## MeshDNAReader::getMeshBlendShapeChannelMappingCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/MeshDNAReader.h, строка 102 · function

```
std::uint16_t MeshDNAReader::getMeshBlendShapeChannelMappingCount() const
```

AST · строки 102–104

```
103 Возвращает static_cast<std::uint16_t>(meshBlendShapeChannelMappings.size())
```

<a id="sym-54828"></a>

## MeshDNAReader::getMeshBlendShapeChannelMapping

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/MeshDNAReader.h, строка 106 · function

```
dna::MeshBlendShapeChannelMapping MeshDNAReader::getMeshBlendShapeChannelMapping(std::uint16_t index) const
```

Возвращает результат индексирования meshBlendShapeChannelMappings значением index. Проверка допустимости индекса внутри оператора [] зависит от типа meshBlendShapeChannelMappings.

AST · строки 106–108

```
107 Возвращает meshBlendShapeChannelMappings[index]
```

<a id="sym-54829"></a>

## MeshDNAReader::getMeshBlendShapeChannelMappingIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/MeshDNAReader.h, строка 110 · function

```
dnac::ConstArrayView<std::uint16_t> MeshDNAReader::getMeshBlendShapeChannelMappingIndicesForLOD(std::uint16_t lod) const
```

AST · строки 110–112

```
111 Возвращает dnac::ConstArrayView<std::uint16_t>{meshBlendShapeChannelMappingIndicesPerLOD[lod]}
```

<a id="sym-54830"></a>

## MeshDNAReader::getMeshIndexListCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/MeshDNAReader.h, строка 114 · function

```
std::uint16_t MeshDNAReader::getMeshIndexListCount() const
```

AST · строки 114–116

```
115 Возвращает static_cast<std::uint16_t>(meshIndicesPerLOD.size())
```

<a id="sym-54831"></a>

## MeshDNAReader::getMeshIndicesForLOD

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/MeshDNAReader.h, строка 118 · function

```
dnac::ConstArrayView<std::uint16_t> MeshDNAReader::getMeshIndicesForLOD(std::uint16_t lod) const
```

AST · строки 118–120

```
119 Возвращает dnac::ConstArrayView<std::uint16_t>{meshIndicesPerLOD[lod]}
```

<a id="sym-54832"></a>

## MeshDNAReader::getVertexPositionCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/MeshDNAReader.h, строка 122 · function

```
std::uint32_t MeshDNAReader::getVertexPositionCount(std::uint16_t meshIndex) const
```

AST · строки 122–124

```
123 Возвращает static_cast<std::uint32_t>(vertexPositions[meshIndex][0].size())
```

<a id="sym-54833"></a>

## MeshDNAReader::getVertexPosition

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/MeshDNAReader.h, строка 126 · function

```
dna::Position MeshDNAReader::getVertexPosition(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

AST · строки 126–130

```
127 Возвращает dna::Position{vertexPositions[meshIndex][0][vertexIndex], vertexPositions[meshIndex][1][vertexIndex], vertexPositions[meshIndex][2][vertexIndex]}
```

<a id="sym-54834"></a>

## MeshDNAReader::getVertexPositionXs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/MeshDNAReader.h, строка 132 · function

```
dnac::ConstArrayView<float> MeshDNAReader::getVertexPositionXs(std::uint16_t meshIndex) const
```

AST · строки 132–134

```
133 Возвращает dnac::ConstArrayView<float>{vertexPositions[meshIndex][0]}
```

<a id="sym-54835"></a>

## MeshDNAReader::getVertexPositionYs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/MeshDNAReader.h, строка 136 · function

```
dnac::ConstArrayView<float> MeshDNAReader::getVertexPositionYs(std::uint16_t meshIndex) const
```

AST · строки 136–138

```
137 Возвращает dnac::ConstArrayView<float>{vertexPositions[meshIndex][1]}
```

<a id="sym-54836"></a>

## MeshDNAReader::getVertexPositionZs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/MeshDNAReader.h, строка 140 · function

```
dnac::ConstArrayView<float> MeshDNAReader::getVertexPositionZs(std::uint16_t meshIndex) const
```

AST · строки 140–142

```
141 Возвращает dnac::ConstArrayView<float>{vertexPositions[meshIndex][2]}
```

<a id="sym-54837"></a>

## TEST

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestCalculateMeshLowerLODsCommandImpl.cpp, строка 7 · function

```
TEST(TestCalculateMeshLowerLODsCommandImpl,IsUVMapOverlapping)
```

AST · строки 7–11

```
8 Объявляет — std::vector<float> us{0.5f, 0.2f, 0.7f, 0.5f, 0.7f, 0.2f};
9 Объявляет — std::vector<float> vs{0.3f, 0.1f, 0.4f, 0.3f, 0.4f, 0.1f};
10 Вызывает ASSERT_TRUE(dnac::isUVMapOverlapping(us, vs, 3ul))
```

<a id="sym-54838"></a>

## TEST

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestCalculateMeshLowerLODsCommandImpl.cpp, строка 13 · function

```
TEST(TestCalculateMeshLowerLODsCommandImpl,IsUVMapOverlappingUnevenSize)
```

AST · строки 13–15

```
14 Вызывает ASSERT_FALSE(dnac::isUVMapOverlapping({nullptr, 1ul}, {nullptr, 1ul}))
```

<a id="sym-54839"></a>

## TEST

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestCalculateMeshLowerLODsCommandImpl.cpp, строка 17 · function

```
TEST(TestCalculateMeshLowerLODsCommandImpl,IsUVMapOverlappingInsufficientOverlaps)
```

AST · строки 17–21

```
18 Объявляет — std::vector<float> us{0.5f, 0.2f, 0.5f, 0.8f};
19 Объявляет — std::vector<float> vs{0.5f, 0.2f, 0.5f, 0.8f};
20 Вызывает ASSERT_FALSE(dnac::isUVMapOverlapping(us, vs, 2ul))
```

<a id="sym-54840"></a>

## TEST

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestCalculateMeshLowerLODsCommandImpl.cpp, строка 23 · function

```
TEST(TestCalculateMeshLowerLODsCommandImpl,OffsetOverlappingUVMapRegionUsOnly)
```

AST · строки 23–32

```
24 Объявляет — std::vector<float> us{0.5f, 0.2f, 0.7f, 0.5f, 0.7f, 0.2f};
25 Объявляет — std::vector<float> vs{0.3f, 0.1f, 0.4f, 0.3f, 0.4f, 0.1f};
26 Вызывает dnac::offsetOverlappingUVMapRegion(us, vs, 1.0f, 0.0f)
28 Объявляет — std::vector<float> usExpected{1.5f, 1.2f, 1.7f, 0.5f, 0.7f, 0.2f};
29 Объявляет — std::vector<float> vsExpected{0.3f, 0.1f, 0.4f, 0.3f, 0.4f, 0.1f};
30 Вызывает ASSERT_ELEMENTS_EQ(us, usExpected, us.size())
31 Вызывает ASSERT_ELEMENTS_EQ(vs, vsExpected, vs.size())
```

<a id="sym-54841"></a>

## TEST

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestCalculateMeshLowerLODsCommandImpl.cpp, строка 34 · function

```
TEST(TestCalculateMeshLowerLODsCommandImpl,OffsetOverlappingUVMapRegionVsOnly)
```

AST · строки 34–43

```
35 Объявляет — std::vector<float> us{0.5f, 0.2f, 0.7f, 0.5f, 0.7f, 0.2f};
36 Объявляет — std::vector<float> vs{0.3f, 0.1f, 0.4f, 0.3f, 0.4f, 0.1f};
37 Вызывает dnac::offsetOverlappingUVMapRegion(us, vs, 0.0f, 1.0f)
39 Объявляет — std::vector<float> usExpected{0.5f, 0.2f, 0.7f, 0.5f, 0.7f, 0.2f};
40 Объявляет — std::vector<float> vsExpected{1.3f, 1.1f, 1.4f, 0.3f, 0.4f, 0.1f};
41 Вызывает ASSERT_ELEMENTS_EQ(us, usExpected, us.size())
42 Вызывает ASSERT_ELEMENTS_EQ(vs, vsExpected, vs.size())
```

<a id="sym-54842"></a>

## __anon4de5b5590111::DNAReader::DNAReader

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestClearBlendShapesCommand.cpp, строка 16 · function

```
__anon4de5b5590111::DNAReader::DNAReader(dnac::MemoryResource * memRes=nullptr)
```

AST · строки 16–71

```
16 Инициализирует — : meshNames{memRes}, blendShapeTargetVertexIndices{memRes}, blendShapeTargetDeltas{memRes}, blendShapeChannelLODs{memRes}, blendShapeChannelInputIndices{memRes}, blendShapeChannelOutputIndices{memRes}
24 Записывает в lodCount значение 2u
25 Записывает в meshNames значение {"mesh_1", "mesh_2", "mesh_3"}
27 Объявляет — const auto meshCount = static_cast<std::uint16_t>(meshNames.size());
28 Вызывает blendShapeTargetVertexIndices.resize(meshCount)
29 Вызывает blendShapeTargetVertexIndices[0].resize(2u)
30 Вызывает blendShapeTargetVertexIndices[1].resize(1u)
31 Вызывает blendShapeTargetVertexIndices[2].resize(1u)
33 Объявляет — std::uint32_t vtxIndices1[] = {0u, 1u, 2u, 3u, 4u, 5u, 6u};
34 Объявляет — std::uint32_t vtxIndices2[] = {0u, 2u, 6u};
36 Вызывает blendShapeTargetVertexIndices[0][0].assign(vtxIndices1, vtxIndices1 + 7ul)
37 Вызывает blendShapeTargetVertexIndices[0][1].assign(vtxIndices1, vtxIndices1 + 7ul)
38 Вызывает blendShapeTargetVertexIndices[1][0].assign(vtxIndices1, vtxIndices1 + 7ul)
39 Вызывает blendShapeTargetVertexIndices[2][0].assign(vtxIndices2, vtxIndices2 + 3ul)
41 Вызывает blendShapeTargetDeltas.resize(meshCount)
42 Вызывает blendShapeTargetDeltas[0].resize(2u, dnac::RawVector3Vector{memRes})
43 Вызывает blendShapeTargetDeltas[1].resize(1u, dnac::RawVector3Vector{memRes})
44 Вызывает blendShapeTargetDeltas[2].resize(1u, dnac::RawVector3Vector{memRes})
46 Объявляет — float bxs1[] = {0.0005f, 0.0015f, 0.002f, 0.005f, 0.01f, 0.001f, 0.1f};
47 Объявляет — float bys1[] = {0.0005f, 0.0015f, 0.002f, 0.005f, 0.01f, 0.001f, 0.1f};
48 Объявляет — float bzs1[] = {0.0005f, 0.0015f, 0.002f, 0.005f, 0.01f, 0.001f, 0.1f};
49 Объявляет — float bxs2[] = {0.002f, 0.01f, 0.1f};
50 Объявляет — float bys2[] = {0.002f, 0.01f, 0.1f};
51 Объявляет — float bzs2[] = {0.002f, 0.01f, 0.1f};
53 Вызывает blendShapeTargetDeltas[0][0].xs.assign(bxs1, bxs1 + 7ul)
54 Вызывает blendShapeTargetDeltas[0][0].ys.assign(bys1, bys1 + 7ul)
55 Вызывает blendShapeTargetDeltas[0][0].zs.assign(bzs1, bzs1 + 7ul)
56 Вызывает blendShapeTargetDeltas[0][1].xs.assign(bxs1, bxs1 + 7ul)
57 Вызывает blendShapeTargetDeltas[0][1].ys.assign(bys1, bys1 + 7ul)
58 Вызывает blendShapeTargetDeltas[0][1].zs.assign(bzs1, bzs1 + 7ul)
60 Вызывает blendShapeTargetDeltas[1][0].xs.assign(bxs1, bxs1 + 7ul)
61 Вызывает blendShapeTargetDeltas[1][0].ys.assign(bys1, bys1 + 7ul)
62 Вызывает blendShapeTargetDeltas[1][0].zs.assign(bzs1, bzs1 + 7ul)
64 Вызывает blendShapeTargetDeltas[2][0].xs.assign(bxs2, bxs2 + 3ul)
65 Вызывает blendShapeTargetDeltas[2][0].ys.assign(bys2, bys2 + 3ul)
66 Вызывает blendShapeTargetDeltas[2][0].zs.assign(bzs2, bzs2 + 3ul)
68 Записывает в blendShapeChannelLODs значение {3, 1}
69 Записывает в blendShapeChannelInputIndices значение {3, 7, 9}
70 Записывает в blendShapeChannelOutputIndices значение {1, 3, 5, 6}
```

<a id="sym-54843"></a>

## __anon4de5b5590111::DNAReader::getLODCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestClearBlendShapesCommand.cpp, строка 73 · function

```
std::uint16_t __anon4de5b5590111::DNAReader::getLODCount() const
```

AST · строки 73–75

```
74 Возвращает lodCount
```

<a id="sym-54844"></a>

## __anon4de5b5590111::DNAReader::getMeshCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestClearBlendShapesCommand.cpp, строка 77 · function

```
std::uint16_t __anon4de5b5590111::DNAReader::getMeshCount() const
```

AST · строки 77–79

```
78 Возвращает static_cast<std::uint16_t>(meshNames.size())
```

<a id="sym-54845"></a>

## __anon4de5b5590111::DNAReader::getMeshName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestClearBlendShapesCommand.cpp, строка 81 · function

```
dnac::StringView __anon4de5b5590111::DNAReader::getMeshName(std::uint16_t meshIndex) const
```

AST · строки 81–86

```
82 Если (meshIndex < getMeshCount())
83   Возвращает dnac::StringView{meshNames[meshIndex].data(), meshNames[meshIndex].size()}
85 Возвращает {}
```

<a id="sym-54846"></a>

## __anon4de5b5590111::DNAReader::getBlendShapeTargetCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestClearBlendShapesCommand.cpp, строка 88 · function

```
std::uint16_t __anon4de5b5590111::DNAReader::getBlendShapeTargetCount(std::uint16_t meshIndex) const
```

AST · строки 88–93

```
89 Если (meshIndex < getMeshCount())
90   Возвращает static_cast<std::uint16_t>(blendShapeTargetVertexIndices[meshIndex].size())
92 Возвращает {}
```

<a id="sym-54847"></a>

## __anon4de5b5590111::DNAReader::getBlendShapeTargetDeltaCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestClearBlendShapesCommand.cpp, строка 95 · function

```
std::uint32_t __anon4de5b5590111::DNAReader::getBlendShapeTargetDeltaCount(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 95–100

```
96 Если (blendShapeTargetIndex < getBlendShapeTargetCount(meshIndex))
97   Возвращает static_cast<std::uint16_t>(blendShapeTargetVertexIndices[meshIndex][blendShapeTargetIndex].size())
99 Возвращает {}
```

<a id="sym-54848"></a>

## __anon4de5b5590111::DNAReader::getBlendShapeTargetDelta

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestClearBlendShapesCommand.cpp, строка 102 · function

```
dnac::Vector3 __anon4de5b5590111::DNAReader::getBlendShapeTargetDelta(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,std::uint32_t deltaIndex) const
```

AST · строки 102–111

```
105 Если (deltaIndex < getBlendShapeTargetDeltaCount(meshIndex, blendShapeTargetIndex))
106   Возвращает dnac::Vector3{blendShapeTargetDeltas[meshIndex][blendShapeTargetIndex].xs[deltaIndex], blendShapeTargetDeltas[meshIndex][blendShapeTargetIndex].ys[deltaIndex], blendShapeTargetDeltas[meshIndex][blendShapeTargetIndex].zs[deltaIndex]}
110 Возвращает {}
```

<a id="sym-54849"></a>

## __anon4de5b5590111::DNAReader::getBlendShapeTargetDeltaXs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestClearBlendShapesCommand.cpp, строка 113 · function

```
dnac::ConstArrayView<float> __anon4de5b5590111::DNAReader::getBlendShapeTargetDeltaXs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 113–119

```
115 Если (blendShapeTargetIndex < getBlendShapeTargetCount(meshIndex))
116   Возвращает dnac::ConstArrayView<float>{blendShapeTargetDeltas[meshIndex][blendShapeTargetIndex].xs}
118 Возвращает {}
```

<a id="sym-54850"></a>

## __anon4de5b5590111::DNAReader::getBlendShapeTargetDeltaYs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestClearBlendShapesCommand.cpp, строка 121 · function

```
dnac::ConstArrayView<float> __anon4de5b5590111::DNAReader::getBlendShapeTargetDeltaYs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 121–127

```
123 Если (blendShapeTargetIndex < getBlendShapeTargetCount(meshIndex))
124   Возвращает dnac::ConstArrayView<float>{blendShapeTargetDeltas[meshIndex][blendShapeTargetIndex].ys}
126 Возвращает {}
```

<a id="sym-54851"></a>

## __anon4de5b5590111::DNAReader::getBlendShapeTargetDeltaZs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestClearBlendShapesCommand.cpp, строка 129 · function

```
dnac::ConstArrayView<float> __anon4de5b5590111::DNAReader::getBlendShapeTargetDeltaZs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 129–135

```
131 Если (blendShapeTargetIndex < getBlendShapeTargetCount(meshIndex))
132   Возвращает dnac::ConstArrayView<float>{blendShapeTargetDeltas[meshIndex][blendShapeTargetIndex].zs}
134 Возвращает {}
```

<a id="sym-54852"></a>

## __anon4de5b5590111::DNAReader::getBlendShapeTargetVertexIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestClearBlendShapesCommand.cpp, строка 137 · function

```
dnac::ConstArrayView<std::uint32_t> __anon4de5b5590111::DNAReader::getBlendShapeTargetVertexIndices(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 137–143

```
139 Если (blendShapeTargetIndex < getBlendShapeTargetCount(meshIndex))
140   Возвращает dnac::ConstArrayView<std::uint32_t>{blendShapeTargetVertexIndices[meshIndex][blendShapeTargetIndex]}
142 Возвращает {}
```

<a id="sym-54853"></a>

## __anon4de5b5590111::DNAReader::getBlendShapeChannelLODs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestClearBlendShapesCommand.cpp, строка 145 · function

```
dnac::ConstArrayView<std::uint16_t> __anon4de5b5590111::DNAReader::getBlendShapeChannelLODs() const
```

AST · строки 145–147

```
146 Возвращает dnac::ConstArrayView<std::uint16_t>{blendShapeChannelLODs}
```

<a id="sym-54854"></a>

## __anon4de5b5590111::DNAReader::getBlendShapeChannelInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestClearBlendShapesCommand.cpp, строка 149 · function

```
dnac::ConstArrayView<std::uint16_t> __anon4de5b5590111::DNAReader::getBlendShapeChannelInputIndices() const
```

AST · строки 149–151

```
150 Возвращает dnac::ConstArrayView<std::uint16_t>{blendShapeChannelInputIndices}
```

<a id="sym-54855"></a>

## __anon4de5b5590111::DNAReader::getBlendShapeChannelOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestClearBlendShapesCommand.cpp, строка 153 · function

```
dnac::ConstArrayView<std::uint16_t> __anon4de5b5590111::DNAReader::getBlendShapeChannelOutputIndices() const
```

AST · строки 153–155

```
154 Возвращает dnac::ConstArrayView<std::uint16_t>{blendShapeChannelOutputIndices}
```

<a id="sym-54856"></a>

## __anon4de5b5590111::ClearBlendShapesCommandTest::SetUp

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestClearBlendShapesCommand.cpp, строка 169 · function

```
void __anon4de5b5590111::ClearBlendShapesCommandTest::SetUp()
```

AST · строки 169–172

```
170 Объявляет — DNAReader fixtures;
171 Записывает в output значение dnac::makeScoped<dnac::DNACalibDNAReader>(&fixtures)
```

<a id="sym-54857"></a>

## __anon4de5b5590111::ClearBlendShapesCommandTest::TearDown

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestClearBlendShapesCommand.cpp, строка 174 · function

```
void __anon4de5b5590111::ClearBlendShapesCommandTest::TearDown()
```

AST · строки 174–175

```
174 Пустое тело функции.
```

<a id="sym-54858"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestClearBlendShapesCommand.cpp, строка 184 · function

```
TEST_F(ClearBlendShapesCommandTest,ClearAllBlendShapes)
```

AST · строки 184–211

```
185 Объявляет — dnac::ClearBlendShapesCommand clearBSCmd{&memRes};
186 Вызывает ASSERT_EQ(output->getMeshCount(), 3u)
187 Вызывает ASSERT_EQ(output->getBlendShapeTargetCount(0), 2u)
188 Вызывает ASSERT_EQ(output->getBlendShapeTargetCount(1), 1u)
189 Вызывает ASSERT_EQ(output->getBlendShapeTargetCount(2), 1u)
190 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaCount(0, 0), 7u)
191 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaCount(0, 1), 7u)
192 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaCount(1, 0), 7u)
193 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaCount(2, 0), 3u)
194 Вызывает ASSERT_EQ(output->getBlendShapeChannelLODs().size(), 2u)
195 Вызывает ASSERT_EQ(output->getBlendShapeChannelInputIndices().size(), 3u)
196 Вызывает ASSERT_EQ(output->getBlendShapeChannelOutputIndices().size(), 4u)
197 Вызывает clearBSCmd.run(output.get())
198 Вызывает ASSERT_EQ(output->getMeshCount(), 3u)
199 Вызывает ASSERT_EQ(output->getBlendShapeTargetCount(0), 0u)
200 Вызывает ASSERT_EQ(output->getBlendShapeTargetCount(1), 0u)
201 Вызывает ASSERT_EQ(output->getBlendShapeTargetCount(2), 0u)
202 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaCount(0, 0), 0u)
203 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaCount(0, 1), 0u)
204 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaCount(1, 0), 0u)
205 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaCount(2, 0), 0u)
206 Вызывает ASSERT_EQ(output->getBlendShapeChannelLODs().size(), 2u)
207 Объявляет — std::vector<std::uint16_t> expectedLODs = {0u, 0u};
208 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeChannelLODs(), expectedLODs, expectedLODs.size())
209 Вызывает ASSERT_EQ(output->getBlendShapeChannelInputIndices().size(), 0u)
210 Вызывает ASSERT_EQ(output->getBlendShapeChannelOutputIndices().size(), 0u)
```

<a id="sym-54859"></a>

## __anon76ef267d0111::ConvertibleDNAReader::ConvertibleDNAReader

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 17 · function

```
__anon76ef267d0111::ConvertibleDNAReader::ConvertibleDNAReader(dna::TranslationUnit translationUnit_,dna::RotationUnit rotationUnit_,dnac::MemoryResource * memRes=nullptr)
```

AST · строки 17–100

```
19 Инициализирует — : translationUnit{translationUnit_}, rotationUnit{rotationUnit_}, neutralJointRotations{memRes}, neutralJointTranslations{memRes}, vertexPositions{memRes}, blendShapeNames{memRes}, bsChannelIndices{memRes}, bsTargetDeltas{memRes}, bsTargetVertexIndices{memRes}, jointGroupCount{}, jointGroupJointIndices{memRes}, jointGroupLODs{memRes}, jointGroupInputIndices{memRes}, jointGroupOutputIndices{memRes}, jointGroupValues{memRes}
36 Записывает в jointHierarchy значение {0, 0}
37 Объявляет — float jrxs[] = {1.0f, 2.5f};
38 Объявляет — float jrys[] = {3.0f, 4.5f};
39 Объявляет — float jrzs[] = {4.0f, 8.0f};
40 Вызывает neutralJointRotations.xs.assign(jrxs, jrxs + 2ul)
41 Вызывает neutralJointRotations.ys.assign(jrys, jrys + 2ul)
42 Вызывает neutralJointRotations.zs.assign(jrzs, jrzs + 2ul)
44 Объявляет — float jtxs[] = {1.0f, 2.5f};
45 Объявляет — float jtys[] = {3.0f, 4.5f};
46 Объявляет — float jtzs[] = {4.0f, 8.0f};
47 Вызывает neutralJointTranslations.xs.assign(jtxs, jtxs + 2ul)
48 Вызывает neutralJointTranslations.ys.assign(jtys, jtys + 2ul)
49 Вызывает neutralJointTranslations.zs.assign(jtzs, jtzs + 2ul)
51 Объявляет — float vxs[] = {4.0f, 12.0f, 23.5f, -4.0f, 2.0f};
52 Объявляет — float vys[] = {1.0f, 2.0f, 3.0f, 4.0f, 5.0f};
53 Объявляет — float vzs[] = {11.0f, -5.5f, 22.0f, 3.0f, 6.1f};
54 Вызывает vertexPositions.xs.assign(vxs, vxs + 5ul)
55 Вызывает vertexPositions.ys.assign(vys, vys + 5ul)
56 Вызывает vertexPositions.zs.assign(vzs, vzs + 5ul)
58 Вызывает bsChannelIndices.assign({{0u, 1u, 2u}})
60 Объявляет — const auto meshCount = ConvertibleDNAReader::getMeshCount();
61 Вызывает bsTargetDeltas.resize(meshCount)
62 Вызывает bsTargetDeltas[0].resize(3u, dnac::RawVector3Vector{memRes})
63 Объявляет — float xs1[] = {1.0f, 1.0f, 1.0f, 1.0f, 1.0f};
64 Объявляет — float ys1[] = {2.0f, 2.0f, 2.0f, 2.0f, 2.0f};
65 Объявляет — float zs1[] = {3.0f, 3.0f, 3.0f, 3.0f, 3.0f};
67 Объявляет — float xs2[] = {4.0f, 4.0f, 4.0f, 4.0f, 4.0f};
68 Объявляет — float ys2[] = {5.0f, 5.0f, 5.0f, 5.0f, 5.0f};
69 Объявляет — float zs2[] = {6.0f, 6.0f, 6.0f, 6.0f, 6.0f};
71 Объявляет — float xs3[] = {7.0f, 7.0f, 7.0f, 7.0f, 7.0f};
72 Объявляет — float ys3[] = {8.0f, 8.0f, 8.0f, 8.0f, 8.0f};
73 Объявляет — float zs3[] = {9.0f, 9.0f, 9.0f, 9.0f, 9.0f};
75 Вызывает bsTargetDeltas[0][0].xs.assign(xs1, xs1 + 5u)
76 Вызывает bsTargetDeltas[0][0].ys.assign(ys1, ys1 + 5u)
77 Вызывает bsTargetDeltas[0][0].zs.assign(zs1, zs1 + 5u)
79 Вызывает bsTargetDeltas[0][1].xs.assign(xs2, xs2 + 5u)
80 Вызывает bsTargetDeltas[0][1].ys.assign(ys2, ys2 + 5u)
81 Вызывает bsTargetDeltas[0][1].zs.assign(zs2, zs2 + 5u)
83 Вызывает bsTargetDeltas[0][2].xs.assign(xs3, xs3 + 5u)
84 Вызывает bsTargetDeltas[0][2].ys.assign(ys3, ys3 + 5u)
85 Вызывает bsTargetDeltas[0][2].zs.assign(zs3, zs3 + 5u)
87 Вызывает bsTargetVertexIndices.resize(meshCount)
88 Вызывает bsTargetVertexIndices[0].resize(3u)
89 Вызывает bsTargetVertexIndices[0][0].assign({0u, 1u, 2u, 3u, 4u})
90 Вызывает bsTargetVertexIndices[0][1].assign({0u, 1u, 2u, 3u, 4u})
91 Вызывает bsTargetVertexIndices[0][2].assign({0u, 1u, 2u, 3u, 4u})
93 Записывает в jointGroupCount значение 1u
95 Вызывает jointGroupJointIndices.assign({0, 1, 2})
96 Вызывает jointGroupLODs.assign({5, 2})
97 Вызывает jointGroupInputIndices.assign({13, 56, 120})
98 Вызывает jointGroupOutputIndices.assign({9, 11, 12, 14, 15})
99 Вызывает jointGroupValues.assign({0.5f, 0.2f, 0.3f, 0.25f, 0.4f, 0.15f, 0.1f, 0.1f, 0.9f, 0.1f, 0.75f, 1.0f, 0.3f, 0.7f, 0.45f})
```

<a id="sym-54860"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getTranslationUnit

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 102 · function

```
dna::TranslationUnit __anon76ef267d0111::ConvertibleDNAReader::getTranslationUnit() const
```

AST · строки 102–104

```
103 Возвращает translationUnit
```

<a id="sym-54861"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getRotationUnit

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 106 · function

```
dna::RotationUnit __anon76ef267d0111::ConvertibleDNAReader::getRotationUnit() const
```

AST · строки 106–108

```
107 Возвращает rotationUnit
```

<a id="sym-54862"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getJointParentIndex

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 110 · function

```
std::uint16_t __anon76ef267d0111::ConvertibleDNAReader::getJointParentIndex(std::uint16_t index) const
```

Возвращает результат индексирования jointHierarchy значением index. Проверка допустимости индекса внутри оператора [] зависит от типа jointHierarchy.

AST · строки 110–112

```
111 Возвращает jointHierarchy[index]
```

<a id="sym-54863"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getJointCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 114 · function

```
std::uint16_t __anon76ef267d0111::ConvertibleDNAReader::getJointCount() const
```

AST · строки 114–116

```
115 Возвращает static_cast<std::uint16_t>(jointHierarchy.size())
```

<a id="sym-54864"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getJointName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 118 · function

```
dnac::StringView __anon76ef267d0111::ConvertibleDNAReader::getJointName(std::uint16_t) const
```

AST · строки 118–120

```
119 Возвращает dnac::StringView{"A", 1ul}
```

<a id="sym-54865"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getMeshCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 122 · function

```
std::uint16_t __anon76ef267d0111::ConvertibleDNAReader::getMeshCount() const
```

AST · строки 122–124

```
123 Возвращает 1
```

<a id="sym-54866"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getMeshName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 126 · function

```
dnac::StringView __anon76ef267d0111::ConvertibleDNAReader::getMeshName(std::uint16_t) const
```

AST · строки 126–128

```
127 Возвращает dnac::StringView{"M", 1ul}
```

<a id="sym-54867"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getNeutralJointRotation

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 130 · function

```
dnac::Vector3 __anon76ef267d0111::ConvertibleDNAReader::getNeutralJointRotation(std::uint16_t index) const
```

AST · строки 130–132

```
131 Возвращает dnac::Vector3{neutralJointRotations.xs[index], neutralJointRotations.ys[index], neutralJointRotations.zs[index]}
```

<a id="sym-54868"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getNeutralJointRotationXs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 134 · function

```
dnac::ConstArrayView<float> __anon76ef267d0111::ConvertibleDNAReader::getNeutralJointRotationXs() const
```

AST · строки 134–136

```
135 Возвращает dnac::ConstArrayView<float>{neutralJointRotations.xs}
```

<a id="sym-54869"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getNeutralJointRotationYs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 138 · function

```
dnac::ConstArrayView<float> __anon76ef267d0111::ConvertibleDNAReader::getNeutralJointRotationYs() const
```

AST · строки 138–140

```
139 Возвращает dnac::ConstArrayView<float>{neutralJointRotations.ys}
```

<a id="sym-54870"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getNeutralJointRotationZs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 142 · function

```
dnac::ConstArrayView<float> __anon76ef267d0111::ConvertibleDNAReader::getNeutralJointRotationZs() const
```

AST · строки 142–144

```
143 Возвращает dnac::ConstArrayView<float>{neutralJointRotations.zs}
```

<a id="sym-54871"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getNeutralJointTranslation

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 146 · function

```
dnac::Vector3 __anon76ef267d0111::ConvertibleDNAReader::getNeutralJointTranslation(std::uint16_t index) const
```

AST · строки 146–150

```
147 Возвращает dnac::Vector3{neutralJointTranslations.xs[index], neutralJointTranslations.ys[index], neutralJointTranslations.zs[index]}
```

<a id="sym-54872"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getNeutralJointTranslationXs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 152 · function

```
dnac::ConstArrayView<float> __anon76ef267d0111::ConvertibleDNAReader::getNeutralJointTranslationXs() const
```

AST · строки 152–154

```
153 Возвращает dnac::ConstArrayView<float>{neutralJointTranslations.xs}
```

<a id="sym-54873"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getNeutralJointTranslationYs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 156 · function

```
dnac::ConstArrayView<float> __anon76ef267d0111::ConvertibleDNAReader::getNeutralJointTranslationYs() const
```

AST · строки 156–158

```
157 Возвращает dnac::ConstArrayView<float>{neutralJointTranslations.ys}
```

<a id="sym-54874"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getNeutralJointTranslationZs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 160 · function

```
dnac::ConstArrayView<float> __anon76ef267d0111::ConvertibleDNAReader::getNeutralJointTranslationZs() const
```

AST · строки 160–162

```
161 Возвращает dnac::ConstArrayView<float>{neutralJointTranslations.zs}
```

<a id="sym-54875"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getJointGroupCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 164 · function

```
std::uint16_t __anon76ef267d0111::ConvertibleDNAReader::getJointGroupCount() const
```

AST · строки 164–166

```
165 Возвращает jointGroupCount
```

<a id="sym-54876"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getJointGroupJointIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 168 · function

```
dnac::ConstArrayView<std::uint16_t> __anon76ef267d0111::ConvertibleDNAReader::getJointGroupJointIndices(std::uint16_t) const
```

AST · строки 168–170

```
169 Возвращает dnac::ConstArrayView<std::uint16_t>{jointGroupJointIndices}
```

<a id="sym-54877"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getJointGroupLODs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 172 · function

```
dnac::ConstArrayView<std::uint16_t> __anon76ef267d0111::ConvertibleDNAReader::getJointGroupLODs(std::uint16_t) const
```

AST · строки 172–174

```
173 Возвращает dnac::ConstArrayView<std::uint16_t>{jointGroupLODs}
```

<a id="sym-54878"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getJointGroupInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 176 · function

```
dnac::ConstArrayView<std::uint16_t> __anon76ef267d0111::ConvertibleDNAReader::getJointGroupInputIndices(std::uint16_t) const
```

AST · строки 176–178

```
177 Возвращает dnac::ConstArrayView<std::uint16_t>{jointGroupInputIndices}
```

<a id="sym-54879"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getJointGroupOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 180 · function

```
dnac::ConstArrayView<std::uint16_t> __anon76ef267d0111::ConvertibleDNAReader::getJointGroupOutputIndices(std::uint16_t) const
```

AST · строки 180–182

```
181 Возвращает dnac::ConstArrayView<std::uint16_t>{jointGroupOutputIndices}
```

<a id="sym-54880"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getJointGroupValues

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 184 · function

```
dnac::ConstArrayView<float> __anon76ef267d0111::ConvertibleDNAReader::getJointGroupValues(std::uint16_t) const
```

AST · строки 184–186

```
185 Возвращает dnac::ConstArrayView<float>{jointGroupValues}
```

<a id="sym-54881"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getVertexPositionCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 188 · function

```
std::uint32_t __anon76ef267d0111::ConvertibleDNAReader::getVertexPositionCount(std::uint16_t) const
```

AST · строки 188–190

```
189 Возвращает static_cast<std::uint32_t>(vertexPositions.size())
```

<a id="sym-54882"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getVertexPosition

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 192 · function

```
dnac::Vector3 __anon76ef267d0111::ConvertibleDNAReader::getVertexPosition(std::uint16_t,std::uint32_t vertexIndex) const
```

AST · строки 192–194

```
193 Возвращает dnac::Vector3{vertexPositions.xs[vertexIndex], vertexPositions.ys[vertexIndex], vertexPositions.zs[vertexIndex]}
```

<a id="sym-54883"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getVertexPositionXs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 196 · function

```
dnac::ConstArrayView<float> __anon76ef267d0111::ConvertibleDNAReader::getVertexPositionXs(std::uint16_t) const
```

AST · строки 196–198

```
197 Возвращает dnac::ConstArrayView<float>{vertexPositions.xs}
```

<a id="sym-54884"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getVertexPositionYs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 200 · function

```
dnac::ConstArrayView<float> __anon76ef267d0111::ConvertibleDNAReader::getVertexPositionYs(std::uint16_t) const
```

AST · строки 200–202

```
201 Возвращает dnac::ConstArrayView<float>{vertexPositions.ys}
```

<a id="sym-54885"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getVertexPositionZs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 204 · function

```
dnac::ConstArrayView<float> __anon76ef267d0111::ConvertibleDNAReader::getVertexPositionZs(std::uint16_t) const
```

AST · строки 204–206

```
205 Возвращает dnac::ConstArrayView<float>{vertexPositions.zs}
```

<a id="sym-54886"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getBlendShapeChannelCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 208 · function

```
std::uint16_t __anon76ef267d0111::ConvertibleDNAReader::getBlendShapeChannelCount() const
```

AST · строки 208–210

```
209 Возвращает static_cast<std::uint16_t>(blendShapeNames.size())
```

<a id="sym-54887"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getBlendShapeChannelName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 212 · function

```
dnac::StringView __anon76ef267d0111::ConvertibleDNAReader::getBlendShapeChannelName(std::uint16_t index) const
```

AST · строки 212–214

```
213 Возвращает dnac::StringView{blendShapeNames[index]}
```

<a id="sym-54888"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getBlendShapeTargetCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 216 · function

```
std::uint16_t __anon76ef267d0111::ConvertibleDNAReader::getBlendShapeTargetCount(std::uint16_t meshIndex) const
```

AST · строки 216–221

```
217 Если (meshIndex < getMeshCount())
218   Возвращает static_cast<std::uint16_t>(bsChannelIndices[meshIndex].size())
220 Возвращает {}
```

<a id="sym-54889"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getBlendShapeChannelIndex

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 223 · function

```
std::uint16_t __anon76ef267d0111::ConvertibleDNAReader::getBlendShapeChannelIndex(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 223–230

```
224 Если (meshIndex < getMeshCount())
225   Если (blendShapeTargetIndex < getBlendShapeTargetCount(meshIndex))
226     Возвращает bsChannelIndices[meshIndex][blendShapeTargetIndex]
229 Возвращает {}
```

<a id="sym-54890"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getBlendShapeTargetDeltaCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 232 · function

```
std::uint32_t __anon76ef267d0111::ConvertibleDNAReader::getBlendShapeTargetDeltaCount(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 232–239

```
233 Если (meshIndex < getMeshCount())
234   Если (blendShapeTargetIndex < getBlendShapeTargetCount(meshIndex))
235     Возвращает static_cast<std::uint32_t>(bsTargetDeltas[meshIndex][blendShapeTargetIndex].size())
238 Возвращает {}
```

<a id="sym-54891"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getBlendShapeTargetDelta

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 241 · function

```
dnac::Vector3 __anon76ef267d0111::ConvertibleDNAReader::getBlendShapeTargetDelta(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,std::uint32_t deltaIndex) const
```

AST · строки 241–254

```
244 Если (meshIndex < getMeshCount())
245   Если (blendShapeTargetIndex < getBlendShapeTargetCount(meshIndex))
246     Если (deltaIndex < getBlendShapeTargetDeltaCount(meshIndex, blendShapeTargetIndex))
247       Возвращает dnac::Vector3{bsTargetDeltas[meshIndex][blendShapeTargetIndex].xs[deltaIndex], bsTargetDeltas[meshIndex][blendShapeTargetIndex].ys[deltaIndex], bsTargetDeltas[meshIndex][blendShapeTargetIndex].zs[deltaIndex]}
253 Возвращает {}
```

<a id="sym-54892"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getBlendShapeTargetDeltaXs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 256 · function

```
dnac::ConstArrayView<float> __anon76ef267d0111::ConvertibleDNAReader::getBlendShapeTargetDeltaXs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 256–264

```
258 Если (meshIndex < getMeshCount())
259   Если (blendShapeTargetIndex < getBlendShapeTargetCount(meshIndex))
260     Возвращает dnac::ConstArrayView<float>{bsTargetDeltas[meshIndex][blendShapeTargetIndex].xs}
263 Возвращает {}
```

<a id="sym-54893"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getBlendShapeTargetDeltaYs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 266 · function

```
dnac::ConstArrayView<float> __anon76ef267d0111::ConvertibleDNAReader::getBlendShapeTargetDeltaYs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 266–274

```
268 Если (meshIndex < getMeshCount())
269   Если (blendShapeTargetIndex < getBlendShapeTargetCount(meshIndex))
270     Возвращает dnac::ConstArrayView<float>{bsTargetDeltas[meshIndex][blendShapeTargetIndex].ys}
273 Возвращает {}
```

<a id="sym-54894"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getBlendShapeTargetDeltaZs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 276 · function

```
dnac::ConstArrayView<float> __anon76ef267d0111::ConvertibleDNAReader::getBlendShapeTargetDeltaZs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 276–284

```
278 Если (meshIndex < getMeshCount())
279   Если (blendShapeTargetIndex < getBlendShapeTargetCount(meshIndex))
280     Возвращает dnac::ConstArrayView<float>{bsTargetDeltas[meshIndex][blendShapeTargetIndex].zs}
283 Возвращает {}
```

<a id="sym-54895"></a>

## __anon76ef267d0111::ConvertibleDNAReader::getBlendShapeTargetVertexIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 286 · function

```
dnac::ConstArrayView<std::uint32_t> __anon76ef267d0111::ConvertibleDNAReader::getBlendShapeTargetVertexIndices(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 286–294

```
288 Если (meshIndex < getMeshCount())
289   Если (blendShapeTargetIndex < getBlendShapeTargetCount(meshIndex))
290     Возвращает dnac::ConstArrayView<std::uint32_t>{bsTargetVertexIndices[meshIndex][blendShapeTargetIndex]}
293 Возвращает {}
```

<a id="sym-54896"></a>

## TEST

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 320 · function

```
TEST(ConvertUnitsCommandTest,DegreesToRadiansCMToM)
```

AST · строки 320–402

```
321 Объявляет — ConvertibleDNAReader fixtures{dnac::TranslationUnit::cm, dnac::RotationUnit::degrees};
322 Объявляет — auto output = dnac::makeScoped<dnac::DNACalibDNAReader>(&fixtures);
324 Вызывает ASSERT_EQ(output->getTranslationUnit(), dnac::TranslationUnit::cm)
325 Вызывает ASSERT_EQ(output->getRotationUnit(), dnac::RotationUnit::degrees)
327 Объявляет — dnac::ConvertUnitsCommand cmd(dnac::TranslationUnit::m, dnac::RotationUnit::radians);
328 Вызывает cmd.run(output.get())
330 Вызывает ASSERT_EQ(output->getTranslationUnit(), dnac::TranslationUnit::m)
331 Вызывает ASSERT_EQ(output->getRotationUnit(), dnac::RotationUnit::radians)
333 Объявляет — float jtxs[] = {0.01f, 0.025f};
334 Объявляет — float jtys[] = {0.03f, 0.045f};
335 Объявляет — float jtzs[] = {0.04f, 0.08f};
336 Вызывает ASSERT_ELEMENTS_NEAR(output->getNeutralJointTranslationXs(), jtxs, 2ul, 0.0001f)
337 Вызывает ASSERT_ELEMENTS_NEAR(output->getNeutralJointTranslationYs(), jtys, 2ul, 0.0001f)
338 Вызывает ASSERT_ELEMENTS_NEAR(output->getNeutralJointTranslationZs(), jtzs, 2ul, 0.0001f)
340 Объявляет — float jrxs[] = {0.0174533f, 0.04363325f};
341 Объявляет — float jrys[] = {0.0523599f, 0.07853985f};
342 Объявляет — float jrzs[] = {0.0698132f, 0.1396264f};
343 Вызывает ASSERT_ELEMENTS_NEAR(output->getNeutralJointRotationXs(), jrxs, 2ul, 0.0001f)
344 Вызывает ASSERT_ELEMENTS_NEAR(output->getNeutralJointRotationYs(), jrys, 2ul, 0.0001f)
345 Вызывает ASSERT_ELEMENTS_NEAR(output->getNeutralJointRotationZs(), jrzs, 2ul, 0.0001f)
347 Объявляет — float jgvs[] = {0.005f, 0.002f, 0.003f, 0.0025f, 0.004f, 0.0015f, 0.00174533f, 0.00174533f, 0.01570797f, 0.00174533f, 0.013089975f, 0.0174533f, 0.3f, 0.7f, 0.45f};
362 Вызывает ASSERT_ELEMENTS_NEAR(output->getJointGroupValues(0), jgvs, 15ul, 0.0001f)
364 Объявляет — const std::size_t vertexCount = 5ul;
366 Объявляет — float vxs[] = {0.04f, 0.12f, 0.235f, -0.04f, 0.02f};
367 Объявляет — float vys[] = {0.01f, 0.02f, 0.03f, 0.04f, 0.05f};
368 Объявляет — float vzs[] = {0.11f, -0.055f, 0.22f, 0.03f, 0.061f};
369 Вызывает ASSERT_ELEMENTS_NEAR(output->getVertexPositionXs(0), vxs, vertexCount, 0.0001f)
370 Вызывает ASSERT_ELEMENTS_NEAR(output->getVertexPositionYs(0), vys, vertexCount, 0.0001f)
371 Вызывает ASSERT_ELEMENTS_NEAR(output->getVertexPositionZs(0), vzs, vertexCount, 0.0001f)
373 Объявляет — float bsxs1[] = {0.01f, 0.01f, 0.01f, 0.01f, 0.01f};
374 Объявляет — float bsys1[] = {0.02f, 0.02f, 0.02f, 0.02f, 0.02f};
375 Объявляет — float bszs1[] = {0.03f, 0.03f, 0.03f, 0.03f, 0.03f};
377 Объявляет — float bsxs2[] = {0.04f, 0.04f, 0.04f, 0.04f, 0.04f};
378 Объявляет — float bsys2[] = {0.05f, 0.05f, 0.05f, 0.05f, 0.05f};
379 Объявляет — float bszs2[] = {0.06f, 0.06f, 0.06f, 0.06f, 0.06f};
381 Объявляет — float bsxs3[] = {0.07f, 0.07f, 0.07f, 0.07f, 0.07f};
382 Объявляет — float bsys3[] = {0.08f, 0.08f, 0.08f, 0.08f, 0.08f};
383 Объявляет — float bszs3[] = {0.09f, 0.09f, 0.09f, 0.09f, 0.09f};
384 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaXs(0, 0).size(), vertexCount)
385 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaYs(0, 0).size(), vertexCount)
386 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaZs(0, 0).size(), vertexCount)
387 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaXs(0, 0), bsxs1, vertexCount, 0.0001f)
388 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaYs(0, 0), bsys1, vertexCount, 0.0001f)
389 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaZs(0, 0), bszs1, vertexCount, 0.0001f)
390 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaXs(0, 1).size(), vertexCount)
391 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaYs(0, 1).size(), vertexCount)
392 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaZs(0, 1).size(), vertexCount)
393 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaXs(0, 1), bsxs2, vertexCount, 0.0001f)
394 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaYs(0, 1), bsys2, vertexCount, 0.0001f)
395 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaZs(0, 1), bszs2, vertexCount, 0.0001f)
396 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaXs(0, 2).size(), vertexCount)
397 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaYs(0, 2).size(), vertexCount)
398 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaZs(0, 2).size(), vertexCount)
399 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaXs(0, 2), bsxs3, vertexCount, 0.0001f)
400 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaYs(0, 2), bsys3, vertexCount, 0.0001f)
401 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaZs(0, 2), bszs3, vertexCount, 0.0001f)
```

<a id="sym-54897"></a>

## TEST

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestConvertUnitsCommand.cpp, строка 404 · function

```
TEST(ConvertUnitsCommandTest,RadiansToDegreesMToCM)
```

AST · строки 404–486

```
405 Объявляет — ConvertibleDNAReader fixtures{dnac::TranslationUnit::m, dnac::RotationUnit::radians};
406 Объявляет — auto output = dnac::makeScoped<dnac::DNACalibDNAReader>(&fixtures);
408 Вызывает ASSERT_EQ(output->getTranslationUnit(), dnac::TranslationUnit::m)
409 Вызывает ASSERT_EQ(output->getRotationUnit(), dnac::RotationUnit::radians)
411 Объявляет — dnac::ConvertUnitsCommand cmd(dnac::TranslationUnit::cm, dnac::RotationUnit::degrees);
412 Вызывает cmd.run(output.get())
414 Вызывает ASSERT_EQ(output->getTranslationUnit(), dnac::TranslationUnit::cm)
415 Вызывает ASSERT_EQ(output->getRotationUnit(), dnac::RotationUnit::degrees)
417 Объявляет — float jtxs[] = {100.0f, 250.0f};
418 Объявляет — float jtys[] = {300.0f, 450.0f};
419 Объявляет — float jtzs[] = {400.0f, 800.0f};
420 Вызывает ASSERT_ELEMENTS_NEAR(output->getNeutralJointTranslationXs(), jtxs, 2ul, 0.0001f)
421 Вызывает ASSERT_ELEMENTS_NEAR(output->getNeutralJointTranslationYs(), jtys, 2ul, 0.0001f)
422 Вызывает ASSERT_ELEMENTS_NEAR(output->getNeutralJointTranslationZs(), jtzs, 2ul, 0.0001f)
424 Объявляет — float jrxs[] = {57.2958f, 143.2395f};
425 Объявляет — float jrys[] = {171.8874f, 257.8311f};
426 Объявляет — float jrzs[] = {229.1832f, 458.3664f};
427 Вызывает ASSERT_ELEMENTS_NEAR(output->getNeutralJointRotationXs(), jrxs, 2ul, 0.0001f)
428 Вызывает ASSERT_ELEMENTS_NEAR(output->getNeutralJointRotationYs(), jrys, 2ul, 0.0001f)
429 Вызывает ASSERT_ELEMENTS_NEAR(output->getNeutralJointRotationZs(), jrzs, 2ul, 0.0001f)
431 Объявляет — float jgvs[] = {50.0f, 20.0f, 30.0f, 25.0f, 40.0f, 15.0f, 5.72958f, 5.72958f, 51.56622f, 5.72958f, 42.97185f, 57.2958f, 0.3f, 0.7f, 0.45f};
446 Вызывает ASSERT_ELEMENTS_NEAR(output->getJointGroupValues(0), jgvs, 15ul, 0.0001f)
448 Объявляет — const std::size_t vertexCount = 5ul;
450 Объявляет — float vxs[] = {400.0f, 1200.0f, 2350.0f, -400.0f, 200.0f};
451 Объявляет — float vys[] = {100.0f, 200.0f, 300.0f, 400.0f, 500.0f};
452 Объявляет — float vzs[] = {1100.0f, -550.0f, 2200.0f, 300.0f, 610.0f};
453 Вызывает ASSERT_ELEMENTS_NEAR(output->getVertexPositionXs(0), vxs, vertexCount, 0.0001f)
454 Вызывает ASSERT_ELEMENTS_NEAR(output->getVertexPositionYs(0), vys, vertexCount, 0.0001f)
455 Вызывает ASSERT_ELEMENTS_NEAR(output->getVertexPositionZs(0), vzs, vertexCount, 0.0001f)
457 Объявляет — float bsxs1[] = {100.0f, 100.0f, 100.0f, 100.0f, 100.0f};
458 Объявляет — float bsys1[] = {200.0f, 200.0f, 200.0f, 200.0f, 200.0f};
459 Объявляет — float bszs1[] = {300.0f, 300.0f, 300.0f, 300.0f, 300.0f};
461 Объявляет — float bsxs2[] = {400.0f, 400.0f, 400.0f, 400.0f, 400.0f};
462 Объявляет — float bsys2[] = {500.0f, 500.0f, 500.0f, 500.0f, 500.0f};
463 Объявляет — float bszs2[] = {600.0f, 600.0f, 600.0f, 600.0f, 600.0f};
465 Объявляет — float bsxs3[] = {700.0f, 700.0f, 700.0f, 700.0f, 700.0f};
466 Объявляет — float bsys3[] = {800.0f, 800.0f, 800.0f, 800.0f, 800.0f};
467 Объявляет — float bszs3[] = {900.0f, 900.0f, 900.0f, 900.0f, 900.0f};
468 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaXs(0, 0).size(), vertexCount)
469 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaYs(0, 0).size(), vertexCount)
470 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaZs(0, 0).size(), vertexCount)
471 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaXs(0, 0), bsxs1, vertexCount, 0.0001f)
472 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaYs(0, 0), bsys1, vertexCount, 0.0001f)
473 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaZs(0, 0), bszs1, vertexCount, 0.0001f)
474 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaXs(0, 1).size(), vertexCount)
475 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaYs(0, 1).size(), vertexCount)
476 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaZs(0, 1).size(), vertexCount)
477 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaXs(0, 1), bsxs2, vertexCount, 0.0001f)
478 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaYs(0, 1), bsys2, vertexCount, 0.0001f)
479 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaZs(0, 1), bszs2, vertexCount, 0.0001f)
480 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaXs(0, 2).size(), vertexCount)
481 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaYs(0, 2).size(), vertexCount)
482 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaZs(0, 2).size(), vertexCount)
483 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaXs(0, 2), bsxs3, vertexCount, 0.0001f)
484 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaYs(0, 2), bsys3, vertexCount, 0.0001f)
485 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaZs(0, 2), bszs3, vertexCount, 0.0001f)
```

<a id="sym-54898"></a>

## __anone2d8a5e30111::PrunableDNAReader::PrunableDNAReader

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestPruneBlendShapeTargetsCommand.cpp, строка 16 · function

```
__anone2d8a5e30111::PrunableDNAReader::PrunableDNAReader(dnac::MemoryResource * memRes=nullptr)
```

AST · строки 16–28

```
16 Инициализирует — : blendShapeTargetDeltas{memRes}
19 Объявляет — float bxs[] = {0.0005f, 0.0015f, 0.002f, 0.005f, 0.01f, 0.001f, 0.1f};
20 Объявляет — float bys[] = {0.0005f, 0.0015f, 0.002f, 0.005f, 0.01f, 0.001f, 0.1f};
21 Объявляет — float bzs[] = {0.0005f, 0.0015f, 0.002f, 0.005f, 0.01f, 0.001f, 0.1f};
22 Вызывает blendShapeTargetDeltas.xs.assign(bxs, bxs + 7ul)
23 Вызывает blendShapeTargetDeltas.ys.assign(bys, bys + 7ul)
24 Вызывает blendShapeTargetDeltas.zs.assign(bzs, bzs + 7ul)
26 Объявляет — std::uint32_t indices[] = {0u, 1u, 2u, 3u, 4u, 5u, 6u};
27 Вызывает blendShapeTargetVertexIndices.assign(indices, indices + 7ul)
```

<a id="sym-54899"></a>

## __anone2d8a5e30111::PrunableDNAReader::getMeshCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestPruneBlendShapeTargetsCommand.cpp, строка 30 · function

```
std::uint16_t __anone2d8a5e30111::PrunableDNAReader::getMeshCount() const
```

AST · строки 30–32

```
31 Возвращает 1u
```

<a id="sym-54900"></a>

## __anone2d8a5e30111::PrunableDNAReader::getMeshName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestPruneBlendShapeTargetsCommand.cpp, строка 34 · function

```
dnac::StringView __anone2d8a5e30111::PrunableDNAReader::getMeshName(std::uint16_t) const
```

AST · строки 34–36

```
35 Возвращает dnac::StringView{"M", 1ul}
```

<a id="sym-54901"></a>

## __anone2d8a5e30111::PrunableDNAReader::getBlendShapeTargetCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestPruneBlendShapeTargetsCommand.cpp, строка 38 · function

```
std::uint16_t __anone2d8a5e30111::PrunableDNAReader::getBlendShapeTargetCount(std::uint16_t) const
```

AST · строки 38–40

```
39 Возвращает 1u
```

<a id="sym-54902"></a>

## __anone2d8a5e30111::PrunableDNAReader::getBlendShapeTargetDeltaCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestPruneBlendShapeTargetsCommand.cpp, строка 42 · function

```
std::uint32_t __anone2d8a5e30111::PrunableDNAReader::getBlendShapeTargetDeltaCount(std::uint16_t,std::uint16_t) const
```

AST · строки 42–44

```
43 Возвращает static_cast<std::uint32_t>(blendShapeTargetDeltas.size())
```

<a id="sym-54903"></a>

## __anone2d8a5e30111::PrunableDNAReader::getBlendShapeTargetDelta

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestPruneBlendShapeTargetsCommand.cpp, строка 46 · function

```
dnac::Vector3 __anone2d8a5e30111::PrunableDNAReader::getBlendShapeTargetDelta(std::uint16_t,std::uint16_t,std::uint32_t deltaIndex) const
```

AST · строки 46–52

```
49 Возвращает dnac::Vector3{blendShapeTargetDeltas.xs[deltaIndex], blendShapeTargetDeltas.ys[deltaIndex], blendShapeTargetDeltas.zs[deltaIndex]}
```

<a id="sym-54904"></a>

## __anone2d8a5e30111::PrunableDNAReader::getBlendShapeTargetDeltaXs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestPruneBlendShapeTargetsCommand.cpp, строка 54 · function

```
dnac::ConstArrayView<float> __anone2d8a5e30111::PrunableDNAReader::getBlendShapeTargetDeltaXs(std::uint16_t,std::uint16_t) const
```

AST · строки 54–56

```
55 Возвращает dnac::ConstArrayView<float>{blendShapeTargetDeltas.xs}
```

<a id="sym-54905"></a>

## __anone2d8a5e30111::PrunableDNAReader::getBlendShapeTargetDeltaYs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestPruneBlendShapeTargetsCommand.cpp, строка 58 · function

```
dnac::ConstArrayView<float> __anone2d8a5e30111::PrunableDNAReader::getBlendShapeTargetDeltaYs(std::uint16_t,std::uint16_t) const
```

AST · строки 58–60

```
59 Возвращает dnac::ConstArrayView<float>{blendShapeTargetDeltas.ys}
```

<a id="sym-54906"></a>

## __anone2d8a5e30111::PrunableDNAReader::getBlendShapeTargetDeltaZs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestPruneBlendShapeTargetsCommand.cpp, строка 62 · function

```
dnac::ConstArrayView<float> __anone2d8a5e30111::PrunableDNAReader::getBlendShapeTargetDeltaZs(std::uint16_t,std::uint16_t) const
```

AST · строки 62–64

```
63 Возвращает dnac::ConstArrayView<float>{blendShapeTargetDeltas.zs}
```

<a id="sym-54907"></a>

## __anone2d8a5e30111::PrunableDNAReader::getBlendShapeTargetVertexIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestPruneBlendShapeTargetsCommand.cpp, строка 66 · function

```
dnac::ConstArrayView<std::uint32_t> __anone2d8a5e30111::PrunableDNAReader::getBlendShapeTargetVertexIndices(std::uint16_t,std::uint16_t) const
```

AST · строки 66–69

```
68 Возвращает dnac::ConstArrayView<std::uint32_t>{blendShapeTargetVertexIndices}
```

<a id="sym-54908"></a>

## __anone2d8a5e30111::PruneBlendShapeTargetsCommandTest::SetUp

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestPruneBlendShapeTargetsCommand.cpp, строка 78 · function

```
void __anone2d8a5e30111::PruneBlendShapeTargetsCommandTest::SetUp()
```

AST · строки 78–92

```
79 Объявляет — PrunableDNAReader fixtures;
80 Записывает в output значение dnac::makeScoped<dnac::DNACalibDNAReader>(&fixtures)
81 Записывает в threshold значение 0.002f
83 Объявляет — float bxs[] = {0.0015f, 0.002f, 0.005f, 0.01f, 0.1f};
84 Объявляет — float bys[] = {0.0015f, 0.002f, 0.005f, 0.01f, 0.1f};
85 Объявляет — float bzs[] = {0.0015f, 0.002f, 0.005f, 0.01f, 0.1f};
86 Вызывает expectedBlendShapeTargetDeltaXs.assign(bxs, bxs + 5ul)
87 Вызывает expectedBlendShapeTargetDeltaYs.assign(bys, bys + 5ul)
88 Вызывает expectedBlendShapeTargetDeltaZs.assign(bzs, bzs + 5ul)
90 Объявляет — std::uint32_t indices[] = {1u, 2u, 3u, 4u, 6u};
91 Вызывает expectedBlendShapeTargetVertexIndices.assign(indices, indices + 5ul)
```

<a id="sym-54909"></a>

## __anone2d8a5e30111::PruneBlendShapeTargetsCommandTest::TearDown

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestPruneBlendShapeTargetsCommand.cpp, строка 94 · function

```
void __anone2d8a5e30111::PruneBlendShapeTargetsCommandTest::TearDown()
```

AST · строки 94–95

```
94 Пустое тело функции.
```

<a id="sym-54910"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestPruneBlendShapeTargetsCommand.cpp, строка 110 · function

```
TEST_F(PruneBlendShapeTargetsCommandTest,CutElementsBelowThreshold)
```

AST · строки 110–130

```
111 Объявляет — dnac::PruneBlendShapeTargetsCommand pruneCmd(threshold);
112 Вызывает pruneCmd.run(output.get())
114 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaXs(0, 0), expectedBlendShapeTargetDeltaXs, expectedBlendShapeTargetDeltaXs.size(), 0.0001)
118 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaYs(0, 0), expectedBlendShapeTargetDeltaYs, expectedBlendShapeTargetDeltaYs.size(), 0.0001)
122 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaZs(0, 0), expectedBlendShapeTargetDeltaZs, expectedBlendShapeTargetDeltaZs.size(), 0.0001)
127 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeTargetVertexIndices(0, 0), expectedBlendShapeTargetVertexIndices, expectedBlendShapeTargetVertexIndices.size())
```

<a id="sym-54911"></a>

## __anonc2ccf7d80111::RemoveAnimatedMapCommandTest::SetUp

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRemoveAnimatedMapCommand.cpp, строка 17 · function

```
void __anonc2ccf7d80111::RemoveAnimatedMapCommandTest::SetUp()
```

AST · строки 17–20

```
18 Объявляет — AnimatedMapDNAReader fixtures;
19 Записывает в output значение dnac::makeScoped<dnac::DNACalibDNAReader>(&fixtures)
```

<a id="sym-54912"></a>

## __anonc2ccf7d80111::RemoveAnimatedMapCommandTest::TearDown

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRemoveAnimatedMapCommand.cpp, строка 22 · function

```
void __anonc2ccf7d80111::RemoveAnimatedMapCommandTest::TearDown()
```

AST · строки 22–23

```
22 Пустое тело функции.
```

<a id="sym-54913"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRemoveAnimatedMapCommand.cpp, строка 31 · function

```
TEST_F(RemoveAnimatedMapCommandTest,RemoveSingleAnimatedMap)
```

AST · строки 31–106

```
32 Объявляет — dnac::RemoveAnimatedMapCommand cmd(2u);
34 Вызывает ASSERT_EQ(output->getLODCount(), 2u)
37 Вызывает ASSERT_EQ(output->getAnimatedMapCount(), 5u)
38 Вызывает ASSERT_STREQ(output->getAnimatedMapName(0).c_str(), "animatedMap1")
39 Вызывает ASSERT_STREQ(output->getAnimatedMapName(1).c_str(), "animatedMap2")
40 Вызывает ASSERT_STREQ(output->getAnimatedMapName(2).c_str(), "animatedMap3")
41 Вызывает ASSERT_STREQ(output->getAnimatedMapName(3).c_str(), "animatedMap4")
42 Вызывает ASSERT_STREQ(output->getAnimatedMapName(4).c_str(), "animatedMap5")
43 Вызывает ASSERT_EQ(output->getAnimatedMapIndicesForLOD(0).size(), 5u)
44 Вызывает ASSERT_EQ(output->getAnimatedMapIndicesForLOD(1).size(), 3u)
47 Вызывает ASSERT_EQ(output->getAnimatedMapLODs()[0], 12u)
48 Вызывает ASSERT_EQ(output->getAnimatedMapLODs()[1], 8u)
49 Объявляет — const std::array<std::uint16_t, 12u> initialInputIndices = {1u, 263u, 21u, 320u, 2u, 20u, 319u, 3u, 21u, 320u, 4u, 5u};
50 Вызывает ASSERT_EQ(output->getAnimatedMapInputIndices().size(), initialInputIndices.size())
51 Вызывает ASSERT_ELEMENTS_EQ(output->getAnimatedMapInputIndices(), initialInputIndices, initialInputIndices.size())
52 Объявляет — const std::array<std::uint16_t, 12u> initialOutputIndices = {0u, 0u, 0u, 0u, 1u, 1u, 1u, 2u, 2u, 2u, 3u, 4u};
53 Вызывает ASSERT_EQ(output->getAnimatedMapOutputIndices().size(), initialOutputIndices.size())
54 Вызывает ASSERT_ELEMENTS_EQ(output->getAnimatedMapOutputIndices(), initialOutputIndices, initialOutputIndices.size())
55 Объявляет — const std::array<float, 12u> initialCutValues = {0.0f, 0.0f, 0.0f, -0.066667f, 0.0f, 0.0f, -0.1f, 0.0f, 0.0f, -0.1f, -0.333333f, -0.333333f};
57 Вызывает ASSERT_EQ(output->getAnimatedMapCutValues().size(), initialCutValues.size())
58 Вызывает ASSERT_ELEMENTS_NEAR(output->getAnimatedMapCutValues(), initialCutValues, initialCutValues.size(), 1e-5f)
59 Объявляет — const std::array<float, 12u> initialSlopeValues = {1.0f, -1.0f, 1.0f, 0.266667f, 1.0f, 0.5f, 0.4f, 1.0f, 0.5f, 0.4f, 1.333333f, 1.333333f};
61 Вызывает ASSERT_EQ(output->getAnimatedMapSlopeValues().size(), initialSlopeValues.size())
62 Вызывает ASSERT_ELEMENTS_NEAR(output->getAnimatedMapSlopeValues(), initialSlopeValues, initialSlopeValues.size(), 1e-5f)
63 Объявляет — const std::array<float, 12u> initialFromValues = {0.0f, 0.0f, 0.0f, 0.25f, 0.0f, 0.0f, 0.25f, 0.0f, 0.0f, 0.25f, 0.25f, 0.25f};
65 Вызывает ASSERT_EQ(output->getAnimatedMapFromValues().size(), initialFromValues.size())
66 Вызывает ASSERT_ELEMENTS_NEAR(output->getAnimatedMapFromValues(), initialFromValues, initialFromValues.size(), 1e-5f)
67 Объявляет — const std::array<float, 12u> initialToValues = {1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f};
68 Вызывает ASSERT_EQ(output->getAnimatedMapToValues().size(), initialToValues.size())
69 Вызывает ASSERT_ELEMENTS_NEAR(output->getAnimatedMapToValues(), initialToValues, initialToValues.size(), 1e-5f)
72 Вызывает cmd.run(output.get())
74 Вызывает ASSERT_EQ(output->getLODCount(), 2u)
77 Вызывает ASSERT_EQ(output->getAnimatedMapCount(), 4u)
78 Вызывает ASSERT_STREQ(output->getAnimatedMapName(0).c_str(), "animatedMap1")
79 Вызывает ASSERT_STREQ(output->getAnimatedMapName(1).c_str(), "animatedMap2")
80 Вызывает ASSERT_STREQ(output->getAnimatedMapName(2).c_str(), "animatedMap4")
81 Вызывает ASSERT_STREQ(output->getAnimatedMapName(3).c_str(), "animatedMap5")
82 Вызывает ASSERT_EQ(output->getAnimatedMapIndicesForLOD(0).size(), 4u)
83 Вызывает ASSERT_EQ(output->getAnimatedMapIndicesForLOD(1).size(), 2u)
86 Вызывает ASSERT_EQ(output->getAnimatedMapLODs()[0], 9u)
87 Вызывает ASSERT_EQ(output->getAnimatedMapLODs()[1], 5u)
88 Объявляет — const std::array<std::uint16_t, 9u> expectedInputIndices = {1u, 263u, 21u, 320u, 2u, 20u, 319u, 4u, 5u};
89 Вызывает ASSERT_EQ(output->getAnimatedMapInputIndices().size(), expectedInputIndices.size())
90 Вызывает ASSERT_ELEMENTS_EQ(output->getAnimatedMapInputIndices(), expectedInputIndices, expectedInputIndices.size())
91 Объявляет — const std::array<std::uint16_t, 9u> expectedOutputIndices = {0u, 0u, 0u, 0u, 1u, 1u, 1u, 2u, 3u};
92 Вызывает ASSERT_EQ(output->getAnimatedMapOutputIndices().size(), expectedOutputIndices.size())
93 Вызывает ASSERT_ELEMENTS_EQ(output->getAnimatedMapOutputIndices(), expectedOutputIndices, expectedOutputIndices.size())
94 Объявляет — const std::array<float, 9u> expectedCutValues = {0.0f, 0.0f, 0.0f, -0.066667f, 0.0f, 0.0f, -0.1f, -0.333333f, -0.333333f};
95 Вызывает ASSERT_EQ(output->getAnimatedMapCutValues().size(), expectedCutValues.size())
96 Вызывает ASSERT_ELEMENTS_NEAR(output->getAnimatedMapCutValues(), expectedCutValues, expectedCutValues.size(), 1e-5f)
97 Объявляет — const std::array<float, 9u> expectedSlopeValues = {1.0f, -1.0f, 1.0f, 0.266667f, 1.0f, 0.5f, 0.4f, 1.333333f, 1.333333f};
98 Вызывает ASSERT_EQ(output->getAnimatedMapSlopeValues().size(), expectedSlopeValues.size())
99 Вызывает ASSERT_ELEMENTS_NEAR(output->getAnimatedMapSlopeValues(), expectedSlopeValues, expectedSlopeValues.size(), 1e-5f)
100 Объявляет — const std::array<float, 9u> expectedFromValues = {0.0f, 0.0f, 0.0f, 0.25f, 0.0f, 0.0f, 0.25f, 0.25f, 0.25f};
101 Вызывает ASSERT_EQ(output->getAnimatedMapFromValues().size(), expectedFromValues.size())
102 Вызывает ASSERT_ELEMENTS_NEAR(output->getAnimatedMapFromValues(), expectedFromValues, expectedFromValues.size(), 1e-5f)
103 Объявляет — const std::array<float, 9u> expectedToValues = {1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f};
104 Вызывает ASSERT_EQ(output->getAnimatedMapToValues().size(), expectedToValues.size())
105 Вызывает ASSERT_ELEMENTS_NEAR(output->getAnimatedMapToValues(), expectedToValues, expectedToValues.size(), 1e-5f)
```

<a id="sym-54914"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRemoveAnimatedMapCommand.cpp, строка 108 · function

```
TEST_F(RemoveAnimatedMapCommandTest,RemoveMultipleAnimatedMaps)
```

AST · строки 108–185

```
109 Объявляет — std::vector<std::uint16_t> animatedMapIndices{1u, 3u};
110 Объявляет — dnac::RemoveAnimatedMapCommand cmd;
111 Вызывает cmd.setAnimatedMapIndices(dnac::ConstArrayView<std::uint16_t>{animatedMapIndices})
113 Вызывает ASSERT_EQ(output->getLODCount(), 2u)
116 Вызывает ASSERT_EQ(output->getAnimatedMapCount(), 5u)
117 Вызывает ASSERT_STREQ(output->getAnimatedMapName(0).c_str(), "animatedMap1")
118 Вызывает ASSERT_STREQ(output->getAnimatedMapName(1).c_str(), "animatedMap2")
119 Вызывает ASSERT_STREQ(output->getAnimatedMapName(2).c_str(), "animatedMap3")
120 Вызывает ASSERT_STREQ(output->getAnimatedMapName(3).c_str(), "animatedMap4")
121 Вызывает ASSERT_STREQ(output->getAnimatedMapName(4).c_str(), "animatedMap5")
122 Вызывает ASSERT_EQ(output->getAnimatedMapIndicesForLOD(0).size(), 5u)
123 Вызывает ASSERT_EQ(output->getAnimatedMapIndicesForLOD(1).size(), 3u)
126 Вызывает ASSERT_EQ(output->getAnimatedMapLODs()[0], 12u)
127 Вызывает ASSERT_EQ(output->getAnimatedMapLODs()[1], 8u)
128 Объявляет — const std::array<std::uint16_t, 12u> initialInputIndices = {1u, 263u, 21u, 320u, 2u, 20u, 319u, 3u, 21u, 320u, 4u, 5u};
129 Вызывает ASSERT_EQ(output->getAnimatedMapInputIndices().size(), initialInputIndices.size())
130 Вызывает ASSERT_ELEMENTS_EQ(output->getAnimatedMapInputIndices(), initialInputIndices, initialInputIndices.size())
131 Объявляет — const std::array<std::uint16_t, 12u> initialOutputIndices = {0u, 0u, 0u, 0u, 1u, 1u, 1u, 2u, 2u, 2u, 3u, 4u};
132 Вызывает ASSERT_EQ(output->getAnimatedMapOutputIndices().size(), initialOutputIndices.size())
133 Вызывает ASSERT_ELEMENTS_EQ(output->getAnimatedMapOutputIndices(), initialOutputIndices, initialOutputIndices.size())
134 Объявляет — const std::array<float, 12u> initialCutValues = {0.0f, 0.0f, 0.0f, -0.066667f, 0.0f, 0.0f, -0.1f, 0.0f, 0.0f, -0.1f, -0.333333f, -0.333333f};
136 Вызывает ASSERT_EQ(output->getAnimatedMapCutValues().size(), initialCutValues.size())
137 Вызывает ASSERT_ELEMENTS_NEAR(output->getAnimatedMapCutValues(), initialCutValues, initialCutValues.size(), 1e-5f)
138 Объявляет — const std::array<float, 12u> initialSlopeValues = {1.0f, -1.0f, 1.0f, 0.266667f, 1.0f, 0.5f, 0.4f, 1.0f, 0.5f, 0.4f, 1.333333f, 1.333333f};
140 Вызывает ASSERT_EQ(output->getAnimatedMapSlopeValues().size(), initialSlopeValues.size())
141 Вызывает ASSERT_ELEMENTS_NEAR(output->getAnimatedMapSlopeValues(), initialSlopeValues, initialSlopeValues.size(), 1e-5f)
142 Объявляет — const std::array<float, 12u> initialFromValues = {0.0f, 0.0f, 0.0f, 0.25f, 0.0f, 0.0f, 0.25f, 0.0f, 0.0f, 0.25f, 0.25f, 0.25f};
144 Вызывает ASSERT_EQ(output->getAnimatedMapFromValues().size(), initialFromValues.size())
145 Вызывает ASSERT_ELEMENTS_NEAR(output->getAnimatedMapFromValues(), initialFromValues, initialFromValues.size(), 1e-5f)
146 Объявляет — const std::array<float, 12u> initialToValues = {1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f};
147 Вызывает ASSERT_EQ(output->getAnimatedMapToValues().size(), initialToValues.size())
148 Вызывает ASSERT_ELEMENTS_NEAR(output->getAnimatedMapToValues(), initialToValues, initialToValues.size(), 1e-5f)
151 Вызывает cmd.run(output.get())
153 Вызывает ASSERT_EQ(output->getLODCount(), 2u)
156 Вызывает ASSERT_EQ(output->getAnimatedMapCount(), 3u)
157 Вызывает ASSERT_STREQ(output->getAnimatedMapName(0).c_str(), "animatedMap1")
158 Вызывает ASSERT_STREQ(output->getAnimatedMapName(1).c_str(), "animatedMap3")
159 Вызывает ASSERT_STREQ(output->getAnimatedMapName(2).c_str(), "animatedMap5")
160 Вызывает ASSERT_EQ(output->getAnimatedMapIndicesForLOD(0).size(), 3u)
161 Вызывает ASSERT_EQ(output->getAnimatedMapIndicesForLOD(1).size(), 2u)
164 Вызывает ASSERT_EQ(output->getAnimatedMapLODs()[0], 8u)
165 Вызывает ASSERT_EQ(output->getAnimatedMapLODs()[1], 7u)
167 Объявляет — const std::array<std::uint16_t, 8u> expectedInputIndices = {1u, 263u, 21u, 320u, 3u, 21u, 320u, 5u};
168 Вызывает ASSERT_EQ(output->getAnimatedMapInputIndices().size(), expectedInputIndices.size())
169 Вызывает ASSERT_ELEMENTS_EQ(output->getAnimatedMapInputIndices(), expectedInputIndices, expectedInputIndices.size())
170 Объявляет — const std::array<std::uint16_t, 8u> expectedOutputIndices = {0u, 0u, 0u, 0u, 1u, 1u, 1u, 2u};
171 Вызывает ASSERT_EQ(output->getAnimatedMapOutputIndices().size(), expectedOutputIndices.size())
172 Вызывает ASSERT_ELEMENTS_EQ(output->getAnimatedMapOutputIndices(), expectedOutputIndices, expectedOutputIndices.size())
173 Объявляет — const std::array<float, 8u> expectedCutValues = {0.0f, 0.0f, 0.0f, -0.066667f, 0.0f, 0.0f, -0.1f, -0.333333f};
174 Вызывает ASSERT_EQ(output->getAnimatedMapCutValues().size(), expectedCutValues.size())
175 Вызывает ASSERT_ELEMENTS_NEAR(output->getAnimatedMapCutValues(), expectedCutValues, expectedCutValues.size(), 1e-5f)
176 Объявляет — const std::array<float, 8u> expectedSlopeValues = {1.0f, -1.0f, 1.0f, 0.266667f, 1.0f, 0.5f, 0.4f, 1.333333f};
177 Вызывает ASSERT_EQ(output->getAnimatedMapSlopeValues().size(), expectedSlopeValues.size())
178 Вызывает ASSERT_ELEMENTS_NEAR(output->getAnimatedMapSlopeValues(), expectedSlopeValues, expectedSlopeValues.size(), 1e-5f)
179 Объявляет — const std::array<float, 8u> expectedFromValues = {0.0f, 0.0f, 0.0f, 0.25f, 0.0f, 0.0f, 0.25f, 0.25f};
180 Вызывает ASSERT_EQ(output->getAnimatedMapFromValues().size(), expectedFromValues.size())
181 Вызывает ASSERT_ELEMENTS_NEAR(output->getAnimatedMapFromValues(), expectedFromValues, expectedFromValues.size(), 1e-5f)
182 Объявляет — const std::array<float, 8u> expectedToValues = {1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f};
183 Вызывает ASSERT_EQ(output->getAnimatedMapToValues().size(), expectedToValues.size())
184 Вызывает ASSERT_ELEMENTS_NEAR(output->getAnimatedMapToValues(), expectedToValues, expectedToValues.size(), 1e-5f)
```

<a id="sym-54915"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRemoveAnimatedMapCommand.cpp, строка 187 · function

```
TEST_F(RemoveAnimatedMapCommandTest,RemoveAllAnimatedMapsOneByOne)
```

AST · строки 187–211

```
188 Объявляет — const auto animatedMapCount = output->getAnimatedMapCount();
189 Объявляет — dnac::RemoveAnimatedMapCommand cmd;
190 Цикл — for (std::uint16_t animatedMapIndex = 0u; animatedMapIndex < animatedMapCount; ++animatedMapIndex)
191   Вызывает cmd.setAnimatedMapIndex(0)
192   Вызывает cmd.run(output.get())
195 Вызывает ASSERT_EQ(output->getLODCount(), 2u)
198 Вызывает ASSERT_EQ(output->getAnimatedMapCount(), 0u)
199 Вызывает ASSERT_EQ(output->getAnimatedMapIndicesForLOD(0).size(), 0u)
200 Вызывает ASSERT_EQ(output->getAnimatedMapIndicesForLOD(1).size(), 0u)
203 Вызывает ASSERT_EQ(output->getAnimatedMapLODs()[0], 0u)
204 Вызывает ASSERT_EQ(output->getAnimatedMapLODs()[1], 0u)
205 Вызывает ASSERT_EQ(output->getAnimatedMapInputIndices().size(), 0u)
206 Вызывает ASSERT_EQ(output->getAnimatedMapOutputIndices().size(), 0u)
207 Вызывает ASSERT_EQ(output->getAnimatedMapCutValues().size(), 0u)
208 Вызывает ASSERT_EQ(output->getAnimatedMapSlopeValues().size(), 0u)
209 Вызывает ASSERT_EQ(output->getAnimatedMapFromValues().size(), 0u)
210 Вызывает ASSERT_EQ(output->getAnimatedMapToValues().size(), 0u)
```

<a id="sym-54916"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRemoveAnimatedMapCommand.cpp, строка 213 · function

```
TEST_F(RemoveAnimatedMapCommandTest,RemoveAllAnimatedMaps)
```

AST · строки 213–237

```
214 Объявляет — const auto animatedMapCount = output->getAnimatedMapCount();
215 Объявляет — std::vector<std::uint16_t> animatedMapsToRemove;
216 Вызывает animatedMapsToRemove.resize(animatedMapCount)
217 Вызывает std::iota(animatedMapsToRemove.begin(), animatedMapsToRemove.end(), static_cast<std::uint16_t>(0u))
218 Объявляет — dnac::RemoveAnimatedMapCommand cmd{dnac::ConstArrayView<std::uint16_t>{animatedMapsToRemove}};
219 Вызывает cmd.run(output.get())
221 Вызывает ASSERT_EQ(output->getLODCount(), 2u)
224 Вызывает ASSERT_EQ(output->getAnimatedMapCount(), 0u)
225 Вызывает ASSERT_EQ(output->getAnimatedMapIndicesForLOD(0).size(), 0u)
226 Вызывает ASSERT_EQ(output->getAnimatedMapIndicesForLOD(1).size(), 0u)
229 Вызывает ASSERT_EQ(output->getAnimatedMapLODs()[0], 0u)
230 Вызывает ASSERT_EQ(output->getAnimatedMapLODs()[1], 0u)
231 Вызывает ASSERT_EQ(output->getAnimatedMapInputIndices().size(), 0u)
232 Вызывает ASSERT_EQ(output->getAnimatedMapOutputIndices().size(), 0u)
233 Вызывает ASSERT_EQ(output->getAnimatedMapCutValues().size(), 0u)
234 Вызывает ASSERT_EQ(output->getAnimatedMapSlopeValues().size(), 0u)
235 Вызывает ASSERT_EQ(output->getAnimatedMapFromValues().size(), 0u)
236 Вызывает ASSERT_EQ(output->getAnimatedMapToValues().size(), 0u)
```

<a id="sym-54917"></a>

## __anon802aafcd0111::RemoveBlendShapeCommandTest::SetUp

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRemoveBlendShapeCommand.cpp, строка 17 · function

```
void __anon802aafcd0111::RemoveBlendShapeCommandTest::SetUp()
```

AST · строки 17–20

```
18 Объявляет — BlendShapeDNAReader fixtures;
19 Записывает в output значение dnac::makeScoped<dnac::DNACalibDNAReader>(&fixtures)
```

<a id="sym-54918"></a>

## __anon802aafcd0111::RemoveBlendShapeCommandTest::TearDown

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRemoveBlendShapeCommand.cpp, строка 22 · function

```
void __anon802aafcd0111::RemoveBlendShapeCommandTest::TearDown()
```

AST · строки 22–23

```
22 Пустое тело функции.
```

<a id="sym-54919"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRemoveBlendShapeCommand.cpp, строка 31 · function

```
TEST_F(RemoveBlendShapeCommandTest,RemoveSingleBlendShape)
```

AST · строки 31–87

```
32 Объявляет — dnac::RemoveBlendShapeCommand cmd(1u);
34 Вызывает ASSERT_EQ(output->getLODCount(), 2u)
35 Вызывает ASSERT_EQ(output->getMeshCount(), 2u)
38 Вызывает ASSERT_EQ(output->getBlendShapeChannelCount(), 4u)
39 Вызывает ASSERT_STREQ(output->getBlendShapeChannelName(0).c_str(), "blendshape1")
40 Вызывает ASSERT_STREQ(output->getBlendShapeChannelName(1).c_str(), "blendshape2")
41 Вызывает ASSERT_STREQ(output->getBlendShapeChannelName(2).c_str(), "blendshape3")
42 Вызывает ASSERT_STREQ(output->getBlendShapeChannelName(3).c_str(), "blendshape4")
43 Вызывает ASSERT_EQ(output->getBlendShapeChannelIndicesForLOD(0).size(), 4u)
44 Вызывает ASSERT_EQ(output->getBlendShapeChannelIndicesForLOD(1).size(), 2u)
47 Вызывает ASSERT_EQ(output->getBlendShapeChannelLODs()[0], 4u)
48 Вызывает ASSERT_EQ(output->getBlendShapeChannelLODs()[1], 2u)
49 Объявляет — const std::array<std::uint16_t, 4u> initialInputIndices = {0u, 0u, 1u, 1u};
50 Вызывает ASSERT_EQ(output->getBlendShapeChannelInputIndices().size(), initialInputIndices.size())
51 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeChannelInputIndices(), initialInputIndices, initialInputIndices.size())
52 Объявляет — const std::array<std::uint16_t, 4u> initialOutputIndices = {1u, 0u, 2u, 3u};
53 Вызывает ASSERT_EQ(output->getBlendShapeChannelOutputIndices().size(), initialOutputIndices.size())
54 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeChannelOutputIndices(), initialOutputIndices, initialOutputIndices.size())
57 Вызывает ASSERT_EQ(output->getBlendShapeTargetCount(0), 3u)
58 Вызывает ASSERT_EQ(output->getBlendShapeTargetCount(1), 1u)
61 Вызывает cmd.run(output.get())
63 Вызывает ASSERT_EQ(output->getLODCount(), 2u)
64 Вызывает ASSERT_EQ(output->getMeshCount(), 2u)
67 Вызывает ASSERT_EQ(output->getBlendShapeChannelCount(), 3u)
68 Вызывает ASSERT_STREQ(output->getBlendShapeChannelName(0).c_str(), "blendshape1")
69 Вызывает ASSERT_STREQ(output->getBlendShapeChannelName(1).c_str(), "blendshape3")
70 Вызывает ASSERT_STREQ(output->getBlendShapeChannelName(2).c_str(), "blendshape4")
71 Вызывает ASSERT_EQ(output->getBlendShapeChannelIndicesForLOD(0).size(), 3u)
72 Вызывает ASSERT_EQ(output->getBlendShapeChannelIndicesForLOD(1).size(), 2u)
75 Вызывает ASSERT_EQ(output->getBlendShapeChannelLODs()[0], 3u)
76 Вызывает ASSERT_EQ(output->getBlendShapeChannelLODs()[1], 2u)
77 Объявляет — const std::array<std::uint16_t, 3u> expectedInputIndices = {0u, 1u, 1u};
78 Вызывает ASSERT_EQ(output->getBlendShapeChannelInputIndices().size(), expectedInputIndices.size())
79 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeChannelInputIndices(), expectedInputIndices, expectedInputIndices.size())
80 Объявляет — const std::array<std::uint16_t, 3u> expectedOutputIndices = {0u, 1u, 2u};
81 Вызывает ASSERT_EQ(output->getBlendShapeChannelOutputIndices().size(), expectedOutputIndices.size())
82 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeChannelOutputIndices(), expectedOutputIndices, expectedOutputIndices.size())
85 Вызывает ASSERT_EQ(output->getBlendShapeTargetCount(0), 2u)
86 Вызывает ASSERT_EQ(output->getBlendShapeTargetCount(1), 1u)
```

<a id="sym-54920"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRemoveBlendShapeCommand.cpp, строка 89 · function

```
TEST_F(RemoveBlendShapeCommandTest,RemoveMultipleBlendShapes)
```

AST · строки 89–145

```
90 Объявляет — std::vector<std::uint16_t> blendShapeIndices{1u, 2u};
91 Объявляет — dnac::RemoveBlendShapeCommand cmd(dnac::ConstArrayView<std::uint16_t>{blendShapeIndices});
93 Вызывает ASSERT_EQ(output->getLODCount(), 2u)
94 Вызывает ASSERT_EQ(output->getMeshCount(), 2u)
97 Вызывает ASSERT_EQ(output->getBlendShapeChannelCount(), 4u)
98 Вызывает ASSERT_STREQ(output->getBlendShapeChannelName(0).c_str(), "blendshape1")
99 Вызывает ASSERT_STREQ(output->getBlendShapeChannelName(1).c_str(), "blendshape2")
100 Вызывает ASSERT_STREQ(output->getBlendShapeChannelName(2).c_str(), "blendshape3")
101 Вызывает ASSERT_STREQ(output->getBlendShapeChannelName(3).c_str(), "blendshape4")
102 Вызывает ASSERT_EQ(output->getBlendShapeChannelIndicesForLOD(0).size(), 4u)
103 Вызывает ASSERT_EQ(output->getBlendShapeChannelIndicesForLOD(1).size(), 2u)
106 Вызывает ASSERT_EQ(output->getBlendShapeChannelLODs()[0], 4u)
107 Вызывает ASSERT_EQ(output->getBlendShapeChannelLODs()[1], 2u)
108 Объявляет — const std::array<std::uint16_t, 4u> initialInputIndices = {0u, 0u, 1u, 1u};
109 Вызывает ASSERT_EQ(output->getBlendShapeChannelInputIndices().size(), initialInputIndices.size())
110 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeChannelInputIndices(), initialInputIndices, initialInputIndices.size())
111 Объявляет — const std::array<std::uint16_t, 4u> initialOutputIndices = {1u, 0u, 2u, 3u};
112 Вызывает ASSERT_EQ(output->getBlendShapeChannelOutputIndices().size(), initialOutputIndices.size())
113 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeChannelOutputIndices(), initialOutputIndices, initialOutputIndices.size())
116 Вызывает ASSERT_EQ(output->getBlendShapeTargetCount(0), 3u)
117 Вызывает ASSERT_EQ(output->getBlendShapeTargetCount(1), 1u)
120 Вызывает cmd.run(output.get())
122 Вызывает ASSERT_EQ(output->getLODCount(), 2u)
123 Вызывает ASSERT_EQ(output->getMeshCount(), 2u)
126 Вызывает ASSERT_EQ(output->getBlendShapeChannelCount(), 2u)
127 Вызывает ASSERT_STREQ(output->getBlendShapeChannelName(0).c_str(), "blendshape1")
128 Вызывает ASSERT_STREQ(output->getBlendShapeChannelName(1).c_str(), "blendshape4")
129 Вызывает ASSERT_EQ(output->getBlendShapeChannelIndicesForLOD(0).size(), 2u)
130 Вызывает ASSERT_EQ(output->getBlendShapeChannelIndicesForLOD(1).size(), 1u)
133 Вызывает ASSERT_EQ(output->getBlendShapeChannelLODs()[0], 2u)
134 Вызывает ASSERT_EQ(output->getBlendShapeChannelLODs()[1], 1u)
135 Объявляет — const std::array<std::uint16_t, 2u> expectedInputIndices = {0u, 1u};
136 Вызывает ASSERT_EQ(output->getBlendShapeChannelInputIndices().size(), expectedInputIndices.size())
137 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeChannelInputIndices(), expectedInputIndices, expectedInputIndices.size())
138 Объявляет — const std::array<std::uint16_t, 2u> expectedOutputIndices = {0u, 1u};
139 Вызывает ASSERT_EQ(output->getBlendShapeChannelOutputIndices().size(), expectedOutputIndices.size())
140 Вызывает ASSERT_ELEMENTS_EQ(output->getBlendShapeChannelOutputIndices(), expectedOutputIndices, expectedOutputIndices.size())
143 Вызывает ASSERT_EQ(output->getBlendShapeTargetCount(0), 1u)
144 Вызывает ASSERT_EQ(output->getBlendShapeTargetCount(1), 1u)
```

<a id="sym-54921"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRemoveBlendShapeCommand.cpp, строка 147 · function

```
TEST_F(RemoveBlendShapeCommandTest,RemoveAllBlendShapesOneByOne)
```

AST · строки 147–172

```
148 Объявляет — const auto blendShapeCount = output->getBlendShapeChannelCount();
149 Объявляет — dnac::RemoveBlendShapeCommand cmd;
150 Цикл — for (std::uint16_t blendShapeIndex = 0u; blendShapeIndex < blendShapeCount; ++blendShapeIndex)
151   Вызывает cmd.setBlendShapeIndex(0)
152   Вызывает cmd.run(output.get())
155 Вызывает ASSERT_EQ(output->getLODCount(), 2u)
156 Вызывает ASSERT_EQ(output->getMeshCount(), 2u)
159 Вызывает ASSERT_EQ(output->getBlendShapeChannelCount(), 0u)
160 Вызывает ASSERT_EQ(output->getBlendShapeChannelIndicesForLOD(0).size(), 0u)
161 Вызывает ASSERT_EQ(output->getBlendShapeChannelIndicesForLOD(1).size(), 0u)
164 Вызывает ASSERT_EQ(output->getBlendShapeChannelLODs()[0], 0u)
165 Вызывает ASSERT_EQ(output->getBlendShapeChannelLODs()[1], 0u)
166 Вызывает ASSERT_EQ(output->getBlendShapeChannelInputIndices().size(), 0u)
167 Вызывает ASSERT_EQ(output->getBlendShapeChannelOutputIndices().size(), 0u)
170 Вызывает ASSERT_EQ(output->getBlendShapeTargetCount(0), 0u)
171 Вызывает ASSERT_EQ(output->getBlendShapeTargetCount(1), 0u)
```

<a id="sym-54922"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRemoveBlendShapeCommand.cpp, строка 174 · function

```
TEST_F(RemoveBlendShapeCommandTest,RemoveAllBlendShapes)
```

AST · строки 174–200

```
175 Объявляет — const auto blendShapeCount = output->getBlendShapeChannelCount();
176 Объявляет — std::vector<std::uint16_t> blendShapesToRemove;
177 Вызывает blendShapesToRemove.resize(blendShapeCount)
178 Вызывает std::iota(blendShapesToRemove.begin(), blendShapesToRemove.end(), static_cast<std::uint16_t>(0u))
179 Объявляет — dnac::RemoveBlendShapeCommand cmd;
180 Вызывает cmd.setBlendShapeIndices(dnac::ConstArrayView<std::uint16_t>{blendShapesToRemove})
181 Вызывает cmd.run(output.get())
183 Вызывает ASSERT_EQ(output->getLODCount(), 2u)
184 Вызывает ASSERT_EQ(output->getMeshCount(), 2u)
187 Вызывает ASSERT_EQ(output->getBlendShapeChannelCount(), 0u)
188 Вызывает ASSERT_EQ(output->getBlendShapeChannelIndicesForLOD(0).size(), 0u)
189 Вызывает ASSERT_EQ(output->getBlendShapeChannelIndicesForLOD(1).size(), 0u)
192 Вызывает ASSERT_EQ(output->getBlendShapeChannelLODs()[0], 0u)
193 Вызывает ASSERT_EQ(output->getBlendShapeChannelLODs()[1], 0u)
194 Вызывает ASSERT_EQ(output->getBlendShapeChannelInputIndices().size(), 0u)
195 Вызывает ASSERT_EQ(output->getBlendShapeChannelOutputIndices().size(), 0u)
198 Вызывает ASSERT_EQ(output->getBlendShapeTargetCount(0), 0u)
199 Вызывает ASSERT_EQ(output->getBlendShapeTargetCount(1), 0u)
```

<a id="sym-54923"></a>

## __anonf078a95b0111::RemoveJointAnimationCommandTest::SetUp

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRemoveJointAnimationCommand.cpp, строка 15 · function

```
void __anonf078a95b0111::RemoveJointAnimationCommandTest::SetUp()
```

AST · строки 15–19

```
16 Объявляет — JointDNAReader fixtures;
17 Записывает в output значение dnac::makeScoped<dnac::DNACalibDNAReader>(&fixtures)
18 Записывает в jointIndex значение 1u
```

<a id="sym-54924"></a>

## __anonf078a95b0111::RemoveJointAnimationCommandTest::TearDown

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRemoveJointAnimationCommand.cpp, строка 21 · function

```
void __anonf078a95b0111::RemoveJointAnimationCommandTest::TearDown()
```

AST · строки 21–22

```
21 Пустое тело функции.
```

<a id="sym-54925"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRemoveJointAnimationCommand.cpp, строка 31 · function

```
TEST_F(RemoveJointAnimationCommandTest,RemoveSingleJointAnimation)
```

AST · строки 31–121

```
32 Объявляет — dnac::RemoveJointAnimationCommand cmd(jointIndex);
33 Вызывает cmd.run(output.get())
35 Вызывает ASSERT_EQ(output->getJointCount(), 4u)
37 Объявляет — static const char* expectedJointNames[] = {"JA", "JB", "JC", "JD"};
38 Вызывает ASSERT_EQ(output->getJointName(0), (dnac::StringView{expectedJointNames[0], 2ul}))
39 Вызывает ASSERT_EQ(output->getJointName(1), (dnac::StringView{expectedJointNames[1], 2ul}))
40 Вызывает ASSERT_EQ(output->getJointName(2), (dnac::StringView{expectedJointNames[2], 2ul}))
41 Вызывает ASSERT_EQ(output->getJointName(3), (dnac::StringView{expectedJointNames[3], 2ul}))
43 Объявляет — static const std::uint16_t expectedJointIndicesPerLOD0[] = {0u, 1u, 2u};
44 Объявляет — static const std::uint16_t expectedJointIndicesPerLOD1[] = {0u, 1u};
45 Вызывает ASSERT_ELEMENTS_EQ(output->getJointIndicesForLOD(0), (dnac::ConstArrayView<std::uint16_t>{expectedJointIndicesPerLOD0, 3ul}), 3ul)
48 Вызывает ASSERT_ELEMENTS_EQ(output->getJointIndicesForLOD(1), (dnac::ConstArrayView<std::uint16_t>{expectedJointIndicesPerLOD1, 2ul}), 2ul)
52 Вызывает ASSERT_EQ(output->getJointParentIndex(0), 0)
53 Вызывает ASSERT_EQ(output->getJointParentIndex(1), 0)
54 Вызывает ASSERT_EQ(output->getJointParentIndex(2), 1)
55 Вызывает ASSERT_EQ(output->getJointParentIndex(3), 2)
56 Вызывает ASSERT_EQ(output->getJointParentIndex(4), static_cast<std::uint16_t>(-1))
58 Объявляет — static const float expectedNeutralXs[] = {1.0f, 4.0f, 7.0f, 10.0f};
59 Объявляет — static const float expectedNeutralYs[] = {2.0f, 5.0f, 8.0f, 11.0f};
60 Объявляет — static const float expectedNeutralZs[] = {3.0f, 6.0f, 9.0f, 12.0f};
61 Вызывает ASSERT_ELEMENTS_EQ(output->getNeutralJointTranslationXs(), (dnac::ConstArrayView<float>{expectedNeutralXs, 4ul}), 4ul)
62 Вызывает ASSERT_ELEMENTS_EQ(output->getNeutralJointTranslationYs(), (dnac::ConstArrayView<float>{expectedNeutralYs, 4ul}), 4ul)
63 Вызывает ASSERT_ELEMENTS_EQ(output->getNeutralJointTranslationZs(), (dnac::ConstArrayView<float>{expectedNeutralZs, 4ul}), 4ul)
65 Вызывает ASSERT_ELEMENTS_EQ(output->getNeutralJointRotationXs(), (dnac::ConstArrayView<float>{expectedNeutralXs, 4ul}), 4ul)
66 Вызывает ASSERT_ELEMENTS_EQ(output->getNeutralJointRotationYs(), (dnac::ConstArrayView<float>{expectedNeutralYs, 4ul}), 4ul)
67 Вызывает ASSERT_ELEMENTS_EQ(output->getNeutralJointRotationZs(), (dnac::ConstArrayView<float>{expectedNeutralZs, 4ul}), 4ul)
69 Вызывает ASSERT_EQ(output->getJointGroupCount(), 1u)
71 Объявляет — static const std::uint16_t expectedJointIndices[] = {0u, 1u, 2u};
72 Вызывает ASSERT_ELEMENTS_EQ(output->getJointGroupJointIndices(0), (dnac::ConstArrayView<std::uint16_t>{expectedJointIndices, 3ul}), 3ul)
76 Объявляет — static const std::uint16_t expectedLODs[] = {2u, 1u};
77 Вызывает ASSERT_ELEMENTS_EQ(output->getJointGroupLODs(0), (dnac::ConstArrayView<std::uint16_t>{expectedLODs, 2ul}), 2ul)
79 Объявляет — static const std::uint16_t expectedInputIndices[] = {13, 56, 120};
80 Вызывает ASSERT_ELEMENTS_EQ(output->getJointGroupInputIndices(0), (dnac::ConstArrayView<std::uint16_t>{expectedInputIndices, 3ul}), 3ul)
84 Объявляет — static const std::uint16_t expectedOutputIndices[] = {8, 18};
85 Вызывает ASSERT_ELEMENTS_EQ(output->getJointGroupOutputIndices(0), (dnac::ConstArrayView<std::uint16_t>{expectedOutputIndices, 2ul}), 2ul)
89 Объявляет — static const float expectedValues[] = {0.5f, 0.2f, 0.3f, 0.1f, 0.75f, 1.0f};
90 Вызывает ASSERT_ELEMENTS_EQ(output->getJointGroupValues(0), (dnac::ConstArrayView<float>{expectedValues, 6ul}), 6ul)
92 Вызывает ASSERT_EQ(output->getSkinWeightsCount(0), 4u)
94 Объявляет — static const std::uint16_t expectedSWJointIndices0[] = {0, 1, 2};
95 Объявляет — static const std::uint16_t expectedSWJointIndices1[] = {0, 1};
96 Объявляет — static const std::uint16_t expectedSWJointIndices2[] = {1, 2};
97 Объявляет — static const std::uint16_t expectedSWJointIndices3[] = {1};
99 Вызывает ASSERT_ELEMENTS_EQ(output->getSkinWeightsJointIndices(0, 0), (dnac::ConstArrayView<std::uint16_t>{expectedSWJointIndices0, 3ul}), 3ul)
102 Вызывает ASSERT_ELEMENTS_EQ(output->getSkinWeightsJointIndices(0, 1), (dnac::ConstArrayView<std::uint16_t>{expectedSWJointIndices1, 2ul}), 2ul)
105 Вызывает ASSERT_ELEMENTS_EQ(output->getSkinWeightsJointIndices(0, 2), (dnac::ConstArrayView<std::uint16_t>{expectedSWJointIndices2, 2ul}), 2ul)
108 Вызывает ASSERT_ELEMENTS_EQ(output->getSkinWeightsJointIndices(0, 3), (dnac::ConstArrayView<std::uint16_t>{expectedSWJointIndices3, 1ul}), 1ul)
112 Объявляет — static const float expectedSWValues0[] = {0.1f, 0.7f, 0.2f};
113 Объявляет — static const float expectedSWValues1[] = {0.2f, 0.8f};
114 Объявляет — static const float expectedSWValues2[] = {0.4f, 0.6f};
115 Объявляет — static const float expectedSWValues3[] = {1.0f};
117 Вызывает ASSERT_ELEMENTS_NEAR(output->getSkinWeightsValues(0, 0), (dnac::ConstArrayView<float>{expectedSWValues0, 3ul}), 3ul, 0.0001f)
118 Вызывает ASSERT_ELEMENTS_NEAR(output->getSkinWeightsValues(0, 1), (dnac::ConstArrayView<float>{expectedSWValues1, 2ul}), 2ul, 0.0001f)
119 Вызывает ASSERT_ELEMENTS_NEAR(output->getSkinWeightsValues(0, 2), (dnac::ConstArrayView<float>{expectedSWValues2, 2ul}), 2ul, 0.0001f)
120 Вызывает ASSERT_ELEMENTS_NEAR(output->getSkinWeightsValues(0, 3), (dnac::ConstArrayView<float>{expectedSWValues3, 1ul}), 1ul, 0.0001f)
```

<a id="sym-54926"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRemoveJointAnimationCommand.cpp, строка 123 · function

```
TEST_F(RemoveJointAnimationCommandTest,RemoveMultipleJointAnimations)
```

AST · строки 123–214

```
124 Объявляет — std::vector<std::uint16_t> jointIndices{1u, 2u};
125 Объявляет — dnac::RemoveJointAnimationCommand cmd(dnac::ConstArrayView<std::uint16_t>{jointIndices});
126 Вызывает cmd.run(output.get())
128 Вызывает ASSERT_EQ(output->getJointCount(), 4u)
130 Объявляет — static const char* expectedJointNames[] = {"JA", "JB", "JC", "JD"};
131 Вызывает ASSERT_EQ(output->getJointName(0), (dnac::StringView{expectedJointNames[0], 2ul}))
132 Вызывает ASSERT_EQ(output->getJointName(1), (dnac::StringView{expectedJointNames[1], 2ul}))
133 Вызывает ASSERT_EQ(output->getJointName(2), (dnac::StringView{expectedJointNames[2], 2ul}))
134 Вызывает ASSERT_EQ(output->getJointName(3), (dnac::StringView{expectedJointNames[3], 2ul}))
136 Объявляет — static const std::uint16_t expectedJointIndicesPerLOD0[] = {0u, 1u, 2u};
137 Объявляет — static const std::uint16_t expectedJointIndicesPerLOD1[] = {0u, 1u};
138 Вызывает ASSERT_ELEMENTS_EQ(output->getJointIndicesForLOD(0), (dnac::ConstArrayView<std::uint16_t>{expectedJointIndicesPerLOD0, 3ul}), 3ul)
141 Вызывает ASSERT_ELEMENTS_EQ(output->getJointIndicesForLOD(1), (dnac::ConstArrayView<std::uint16_t>{expectedJointIndicesPerLOD1, 2ul}), 2ul)
145 Вызывает ASSERT_EQ(output->getJointParentIndex(0), 0)
146 Вызывает ASSERT_EQ(output->getJointParentIndex(1), 0)
147 Вызывает ASSERT_EQ(output->getJointParentIndex(2), 1)
148 Вызывает ASSERT_EQ(output->getJointParentIndex(3), 2)
149 Вызывает ASSERT_EQ(output->getJointParentIndex(4), static_cast<std::uint16_t>(-1))
151 Объявляет — static const float expectedNeutralXs[] = {1.0f, 4.0f, 7.0f, 10.0f};
152 Объявляет — static const float expectedNeutralYs[] = {2.0f, 5.0f, 8.0f, 11.0f};
153 Объявляет — static const float expectedNeutralZs[] = {3.0f, 6.0f, 9.0f, 12.0f};
154 Вызывает ASSERT_ELEMENTS_EQ(output->getNeutralJointTranslationXs(), (dnac::ConstArrayView<float>{expectedNeutralXs, 4ul}), 4ul)
155 Вызывает ASSERT_ELEMENTS_EQ(output->getNeutralJointTranslationYs(), (dnac::ConstArrayView<float>{expectedNeutralYs, 4ul}), 4ul)
156 Вызывает ASSERT_ELEMENTS_EQ(output->getNeutralJointTranslationZs(), (dnac::ConstArrayView<float>{expectedNeutralZs, 4ul}), 4ul)
158 Вызывает ASSERT_ELEMENTS_EQ(output->getNeutralJointRotationXs(), (dnac::ConstArrayView<float>{expectedNeutralXs, 4ul}), 4ul)
159 Вызывает ASSERT_ELEMENTS_EQ(output->getNeutralJointRotationYs(), (dnac::ConstArrayView<float>{expectedNeutralYs, 4ul}), 4ul)
160 Вызывает ASSERT_ELEMENTS_EQ(output->getNeutralJointRotationZs(), (dnac::ConstArrayView<float>{expectedNeutralZs, 4ul}), 4ul)
162 Вызывает ASSERT_EQ(output->getJointGroupCount(), 1u)
164 Объявляет — static const std::uint16_t expectedJointIndices[] = {0u, 1u, 2u};
165 Вызывает ASSERT_ELEMENTS_EQ(output->getJointGroupJointIndices(0), (dnac::ConstArrayView<std::uint16_t>{expectedJointIndices, 3ul}), 3ul)
169 Объявляет — static const std::uint16_t expectedLODs[] = {1u, 1u};
170 Вызывает ASSERT_ELEMENTS_EQ(output->getJointGroupLODs(0), (dnac::ConstArrayView<std::uint16_t>{expectedLODs, 2ul}), 2ul)
172 Объявляет — static const std::uint16_t expectedInputIndices[] = {13, 56, 120};
173 Вызывает ASSERT_ELEMENTS_EQ(output->getJointGroupInputIndices(0), (dnac::ConstArrayView<std::uint16_t>{expectedInputIndices, 3ul}), 3ul)
177 Объявляет — static const std::uint16_t expectedOutputIndices[] = {8};
178 Вызывает ASSERT_ELEMENTS_EQ(output->getJointGroupOutputIndices(0), (dnac::ConstArrayView<std::uint16_t>{expectedOutputIndices, 1ul}), 1ul)
182 Объявляет — static const float expectedValues[] = {0.5f, 0.2f, 0.3f};
183 Вызывает ASSERT_ELEMENTS_EQ(output->getJointGroupValues(0), (dnac::ConstArrayView<float>{expectedValues, 3ul}), 3ul)
185 Вызывает ASSERT_EQ(output->getSkinWeightsCount(0), 4u)
187 Объявляет — static const std::uint16_t expectedSWJointIndices0[] = {0, 1, 2};
188 Объявляет — static const std::uint16_t expectedSWJointIndices1[] = {0, 1};
189 Объявляет — static const std::uint16_t expectedSWJointIndices2[] = {1, 2};
190 Объявляет — static const std::uint16_t expectedSWJointIndices3[] = {1};
192 Вызывает ASSERT_ELEMENTS_EQ(output->getSkinWeightsJointIndices(0, 0), (dnac::ConstArrayView<std::uint16_t>{expectedSWJointIndices0, 3ul}), 3ul)
195 Вызывает ASSERT_ELEMENTS_EQ(output->getSkinWeightsJointIndices(0, 1), (dnac::ConstArrayView<std::uint16_t>{expectedSWJointIndices1, 2ul}), 2ul)
198 Вызывает ASSERT_ELEMENTS_EQ(output->getSkinWeightsJointIndices(0, 2), (dnac::ConstArrayView<std::uint16_t>{expectedSWJointIndices2, 2ul}), 2ul)
201 Вызывает ASSERT_ELEMENTS_EQ(output->getSkinWeightsJointIndices(0, 3), (dnac::ConstArrayView<std::uint16_t>{expectedSWJointIndices3, 1ul}), 1ul)
205 Объявляет — static const float expectedSWValues0[] = {0.1f, 0.7f, 0.2f};
206 Объявляет — static const float expectedSWValues1[] = {0.2f, 0.8f};
207 Объявляет — static const float expectedSWValues2[] = {0.4f, 0.6f};
208 Объявляет — static const float expectedSWValues3[] = {1.0f};
210 Вызывает ASSERT_ELEMENTS_NEAR(output->getSkinWeightsValues(0, 0), (dnac::ConstArrayView<float>{expectedSWValues0, 3ul}), 3ul, 0.0001f)
211 Вызывает ASSERT_ELEMENTS_NEAR(output->getSkinWeightsValues(0, 1), (dnac::ConstArrayView<float>{expectedSWValues1, 2ul}), 2ul, 0.0001f)
212 Вызывает ASSERT_ELEMENTS_NEAR(output->getSkinWeightsValues(0, 2), (dnac::ConstArrayView<float>{expectedSWValues2, 2ul}), 2ul, 0.0001f)
213 Вызывает ASSERT_ELEMENTS_NEAR(output->getSkinWeightsValues(0, 3), (dnac::ConstArrayView<float>{expectedSWValues3, 1ul}), 1ul, 0.0001f)
```

<a id="sym-54927"></a>

## __anond1aa191b0111::RemoveJointCommandTest::SetUp

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRemoveJointCommand.cpp, строка 17 · function

```
void __anond1aa191b0111::RemoveJointCommandTest::SetUp()
```

AST · строки 17–20

```
18 Объявляет — JointDNAReader fixtures;
19 Записывает в output значение dnac::makeScoped<dnac::DNACalibDNAReader>(&fixtures)
```

<a id="sym-54928"></a>

## __anond1aa191b0111::RemoveJointCommandTest::TearDown

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRemoveJointCommand.cpp, строка 22 · function

```
void __anond1aa191b0111::RemoveJointCommandTest::TearDown()
```

AST · строки 22–23

```
22 Пустое тело функции.
```

<a id="sym-54929"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRemoveJointCommand.cpp, строка 31 · function

```
TEST_F(RemoveJointCommandTest,RemoveSingleJoint)
```

AST · строки 31–120

```
32 Объявляет — dnac::RemoveJointCommand cmd(1u);
33 Вызывает cmd.run(output.get())
35 Вызывает ASSERT_EQ(output->getJointCount(), 3u)
36 Вызывает ASSERT_EQ(output->getJointRowCount(), 3u * 9u)
38 Объявляет — static const char* expectedJointNames[] = {"JA", "JC", "JD"};
39 Цикл — for (std::uint16_t i = 0; i < 3; ++i)
40   Вызывает ASSERT_EQ(output->getJointName(i), (dnac::StringView{expectedJointNames[i], 2ul}))
43 Объявляет — static const std::uint16_t expectedJointIndicesPerLOD0[] = {0u, 1u};
44 Объявляет — static const std::uint16_t expectedJointIndicesPerLOD1[] = {0u};
45 Вызывает ASSERT_ELEMENTS_EQ(output->getJointIndicesForLOD(0), (dnac::ConstArrayView<std::uint16_t>{expectedJointIndicesPerLOD0, 2ul}), 2ul)
48 Вызывает ASSERT_ELEMENTS_EQ(output->getJointIndicesForLOD(1), (dnac::ConstArrayView<std::uint16_t>{expectedJointIndicesPerLOD1, 1ul}), 1ul)
52 Вызывает ASSERT_EQ(output->getJointParentIndex(0), 0)
53 Вызывает ASSERT_EQ(output->getJointParentIndex(1), 0)
54 Вызывает ASSERT_EQ(output->getJointParentIndex(2), 1)
55 Вызывает ASSERT_EQ(output->getJointParentIndex(3), static_cast<std::uint16_t>(-1))
57 Объявляет — static const float expectedNeutralXs[] = {1.0f, 7.0f, 10.0f};
58 Объявляет — static const float expectedNeutralYs[] = {2.0f, 8.0f, 11.0f};
59 Объявляет — static const float expectedNeutralZs[] = {3.0f, 9.0f, 12.0f};
60 Вызывает ASSERT_ELEMENTS_EQ(output->getNeutralJointTranslationXs(), (dnac::ConstArrayView<float>{expectedNeutralXs, 3ul}), 3ul)
61 Вызывает ASSERT_ELEMENTS_EQ(output->getNeutralJointTranslationYs(), (dnac::ConstArrayView<float>{expectedNeutralYs, 3ul}), 3ul)
62 Вызывает ASSERT_ELEMENTS_EQ(output->getNeutralJointTranslationZs(), (dnac::ConstArrayView<float>{expectedNeutralZs, 3ul}), 3ul)
64 Вызывает ASSERT_ELEMENTS_EQ(output->getNeutralJointRotationXs(), (dnac::ConstArrayView<float>{expectedNeutralXs, 3ul}), 3ul)
65 Вызывает ASSERT_ELEMENTS_EQ(output->getNeutralJointRotationYs(), (dnac::ConstArrayView<float>{expectedNeutralYs, 3ul}), 3ul)
66 Вызывает ASSERT_ELEMENTS_EQ(output->getNeutralJointRotationZs(), (dnac::ConstArrayView<float>{expectedNeutralZs, 3ul}), 3ul)
68 Вызывает ASSERT_EQ(output->getJointGroupCount(), 1u)
70 Объявляет — static const std::uint16_t expectedJointIndices[] = {0u, 1u};
71 Вызывает ASSERT_ELEMENTS_EQ(output->getJointGroupJointIndices(0), (dnac::ConstArrayView<std::uint16_t>{expectedJointIndices, 2ul}), 2ul)
75 Объявляет — static const std::uint16_t expectedLODs[] = {2u, 1u};
76 Вызывает ASSERT_ELEMENTS_EQ(output->getJointGroupLODs(0), (dnac::ConstArrayView<std::uint16_t>{expectedLODs, 2ul}), 2ul)
78 Объявляет — static const std::uint16_t expectedInputIndices[] = {13, 56, 120};
79 Вызывает ASSERT_ELEMENTS_EQ(output->getJointGroupInputIndices(0), (dnac::ConstArrayView<std::uint16_t>{expectedInputIndices, 3ul}), 3ul)
83 Объявляет — static const std::uint16_t expectedOutputIndices[] = {8, 9};
84 Вызывает ASSERT_ELEMENTS_EQ(output->getJointGroupOutputIndices(0), (dnac::ConstArrayView<std::uint16_t>{expectedOutputIndices, 2ul}), 2ul)
88 Объявляет — static const float expectedValues[] = {0.5f, 0.2f, 0.3f, 0.1f, 0.75f, 1.0f};
89 Вызывает ASSERT_ELEMENTS_EQ(output->getJointGroupValues(0), (dnac::ConstArrayView<float>{expectedValues, 6ul}), 6ul)
91 Вызывает ASSERT_EQ(output->getSkinWeightsCount(0), 4u)
93 Объявляет — static const std::uint16_t expectedSWJointIndices0[] = {0, 1};
94 Объявляет — static const std::uint16_t expectedSWJointIndices1[] = {0};
95 Объявляет — static const std::uint16_t expectedSWJointIndices2[] = {1};
96 Объявляет — static const std::uint16_t expectedSWJointIndices3[] = {0};
98 Вызывает ASSERT_ELEMENTS_EQ(output->getSkinWeightsJointIndices(0, 0), (dnac::ConstArrayView<std::uint16_t>{expectedSWJointIndices0, 2ul}), 2ul)
101 Вызывает ASSERT_ELEMENTS_EQ(output->getSkinWeightsJointIndices(0, 1), (dnac::ConstArrayView<std::uint16_t>{expectedSWJointIndices1, 1ul}), 1ul)
104 Вызывает ASSERT_ELEMENTS_EQ(output->getSkinWeightsJointIndices(0, 2), (dnac::ConstArrayView<std::uint16_t>{expectedSWJointIndices2, 1ul}), 1ul)
107 Вызывает ASSERT_ELEMENTS_EQ(output->getSkinWeightsJointIndices(0, 3), (dnac::ConstArrayView<std::uint16_t>{expectedSWJointIndices3, 1ul}), 1ul)
111 Объявляет — static const float expectedSWValues0[] = {0.3333f, 0.6666f};
112 Объявляет — static const float expectedSWValues1[] = {1.0f};
113 Объявляет — static const float expectedSWValues2[] = {1.0f};
114 Объявляет — static const float expectedSWValues3[] = {1.0f};
116 Вызывает ASSERT_ELEMENTS_NEAR(output->getSkinWeightsValues(0, 0), (dnac::ConstArrayView<float>{expectedSWValues0, 2ul}), 2ul, 0.0001f)
117 Вызывает ASSERT_ELEMENTS_NEAR(output->getSkinWeightsValues(0, 1), (dnac::ConstArrayView<float>{expectedSWValues1, 1ul}), 1ul, 0.0001f)
118 Вызывает ASSERT_ELEMENTS_NEAR(output->getSkinWeightsValues(0, 2), (dnac::ConstArrayView<float>{expectedSWValues2, 1ul}), 1ul, 0.0001f)
119 Вызывает ASSERT_ELEMENTS_NEAR(output->getSkinWeightsValues(0, 3), (dnac::ConstArrayView<float>{expectedSWValues3, 1ul}), 1ul, 0.0001f)
```

<a id="sym-54930"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRemoveJointCommand.cpp, строка 122 · function

```
TEST_F(RemoveJointCommandTest,RemoveMultipleJoints)
```

AST · строки 122–206

```
123 Объявляет — std::vector<std::uint16_t> jointIndices{1u, 2u};
124 Объявляет — dnac::RemoveJointCommand cmd(dnac::ConstArrayView<std::uint16_t>{jointIndices});
125 Вызывает cmd.run(output.get())
127 Вызывает ASSERT_EQ(output->getJointCount(), 2u)
128 Вызывает ASSERT_EQ(output->getJointRowCount(), 2u * 9u)
130 Объявляет — static const char* expectedJointNames[] = {"JA", "JD"};
131 Цикл — for (std::uint16_t i = 0; i < 2; ++i)
132   Вызывает ASSERT_EQ(output->getJointName(i), (dnac::StringView{expectedJointNames[i], 2ul}))
135 Объявляет — static const std::uint16_t expectedJointIndicesPerLOD0[] = {0u};
136 Объявляет — static const std::uint16_t expectedJointIndicesPerLOD1[] = {0u};
137 Вызывает ASSERT_ELEMENTS_EQ(output->getJointIndicesForLOD(0), (dnac::ConstArrayView<std::uint16_t>{expectedJointIndicesPerLOD0, 1ul}), 1ul)
140 Вызывает ASSERT_ELEMENTS_EQ(output->getJointIndicesForLOD(1), (dnac::ConstArrayView<std::uint16_t>{expectedJointIndicesPerLOD1, 1ul}), 1ul)
144 Вызывает ASSERT_EQ(output->getJointParentIndex(0), 0)
145 Вызывает ASSERT_EQ(output->getJointParentIndex(1), 0)
146 Вызывает ASSERT_EQ(output->getJointParentIndex(2), static_cast<std::uint16_t>(-1))
147 Вызывает ASSERT_EQ(output->getJointParentIndex(3), static_cast<std::uint16_t>(-1))
149 Объявляет — static const float expectedNeutralXs[] = {1.0f, 10.0f};
150 Объявляет — static const float expectedNeutralYs[] = {2.0f, 11.0f};
151 Объявляет — static const float expectedNeutralZs[] = {3.0f, 12.0f};
152 Вызывает ASSERT_ELEMENTS_EQ(output->getNeutralJointTranslationXs(), (dnac::ConstArrayView<float>{expectedNeutralXs, 2ul}), 2ul)
153 Вызывает ASSERT_ELEMENTS_EQ(output->getNeutralJointTranslationYs(), (dnac::ConstArrayView<float>{expectedNeutralYs, 2ul}), 2ul)
154 Вызывает ASSERT_ELEMENTS_EQ(output->getNeutralJointTranslationZs(), (dnac::ConstArrayView<float>{expectedNeutralZs, 2ul}), 2ul)
156 Вызывает ASSERT_ELEMENTS_EQ(output->getNeutralJointRotationXs(), (dnac::ConstArrayView<float>{expectedNeutralXs, 2ul}), 2ul)
157 Вызывает ASSERT_ELEMENTS_EQ(output->getNeutralJointRotationYs(), (dnac::ConstArrayView<float>{expectedNeutralYs, 2ul}), 2ul)
158 Вызывает ASSERT_ELEMENTS_EQ(output->getNeutralJointRotationZs(), (dnac::ConstArrayView<float>{expectedNeutralZs, 2ul}), 2ul)
160 Вызывает ASSERT_EQ(output->getJointGroupCount(), 1u)
162 Объявляет — static const std::uint16_t expectedJointIndices[] = {0u};
163 Вызывает ASSERT_ELEMENTS_EQ(output->getJointGroupJointIndices(0), (dnac::ConstArrayView<std::uint16_t>{expectedJointIndices, 1ul}), 1ul)
167 Объявляет — static const std::uint16_t expectedLODs[] = {1u, 1u};
168 Вызывает ASSERT_ELEMENTS_EQ(output->getJointGroupLODs(0), (dnac::ConstArrayView<std::uint16_t>{expectedLODs, 2ul}), 2ul)
170 Объявляет — static const std::uint16_t expectedInputIndices[] = {13, 56, 120};
171 Вызывает ASSERT_ELEMENTS_EQ(output->getJointGroupInputIndices(0), (dnac::ConstArrayView<std::uint16_t>{expectedInputIndices, 3ul}), 3ul)
175 Объявляет — static const std::uint16_t expectedOutputIndices[] = {8};
176 Вызывает ASSERT_ELEMENTS_EQ(output->getJointGroupOutputIndices(0), (dnac::ConstArrayView<std::uint16_t>{expectedOutputIndices, 1u}), 1u)
180 Объявляет — static const float expectedValues[] = {0.5f, 0.2f, 0.3f};
181 Вызывает ASSERT_ELEMENTS_EQ(output->getJointGroupValues(0), (dnac::ConstArrayView<float>{expectedValues, 3u}), 3u)
183 Вызывает ASSERT_EQ(output->getSkinWeightsCount(0), 4u)
185 Объявляет — static const std::uint16_t expectedSWJointIndices[] = {0};
187 Вызывает ASSERT_ELEMENTS_EQ(output->getSkinWeightsJointIndices(0, 0), (dnac::ConstArrayView<std::uint16_t>{expectedSWJointIndices, 1ul}), 1ul)
190 Вызывает ASSERT_ELEMENTS_EQ(output->getSkinWeightsJointIndices(0, 1), (dnac::ConstArrayView<std::uint16_t>{expectedSWJointIndices, 1ul}), 1ul)
193 Вызывает ASSERT_ELEMENTS_EQ(output->getSkinWeightsJointIndices(0, 2), (dnac::ConstArrayView<std::uint16_t>{expectedSWJointIndices, 1ul}), 1ul)
196 Вызывает ASSERT_ELEMENTS_EQ(output->getSkinWeightsJointIndices(0, 3), (dnac::ConstArrayView<std::uint16_t>{expectedSWJointIndices, 1ul}), 1ul)
200 Объявляет — static const float expectedSWValues[] = {1.0f};
202 Вызывает ASSERT_ELEMENTS_NEAR(output->getSkinWeightsValues(0, 0), (dnac::ConstArrayView<float>{expectedSWValues, 1ul}), 1ul, 0.0001f)
203 Вызывает ASSERT_ELEMENTS_NEAR(output->getSkinWeightsValues(0, 1), (dnac::ConstArrayView<float>{expectedSWValues, 1ul}), 1ul, 0.0001f)
204 Вызывает ASSERT_ELEMENTS_NEAR(output->getSkinWeightsValues(0, 2), (dnac::ConstArrayView<float>{expectedSWValues, 1ul}), 1ul, 0.0001f)
205 Вызывает ASSERT_ELEMENTS_NEAR(output->getSkinWeightsValues(0, 3), (dnac::ConstArrayView<float>{expectedSWValues, 1ul}), 1ul, 0.0001f)
```

<a id="sym-54931"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRemoveJointCommand.cpp, строка 208 · function

```
TEST_F(RemoveJointCommandTest,RemoveAllJointsOneByOne)
```

AST · строки 208–254

```
209 Объявляет — const auto jointCount = output->getJointCount();
210 Объявляет — dnac::RemoveJointCommand cmd;
211 Цикл — for (std::uint16_t jointIndex = 0u; jointIndex < jointCount; ++jointIndex)
212   Вызывает cmd.setJointIndex(0)
213   Вызывает cmd.run(output.get())
216 Вызывает ASSERT_EQ(output->getJointCount(), 0u)
217 Вызывает ASSERT_EQ(output->getJointRowCount(), 0u)
219 Вызывает ASSERT_EQ(output->getJointIndicesForLOD(0), (dnac::ConstArrayView<std::uint16_t>{}))
220 Вызывает ASSERT_EQ(output->getJointIndicesForLOD(1), (dnac::ConstArrayView<std::uint16_t>{}))
222 Вызывает ASSERT_EQ(output->getJointParentIndex(0), static_cast<std::uint16_t>(-1))
224 Вызывает ASSERT_EQ(output->getNeutralJointTranslationXs(), (dnac::ConstArrayView<float>{}))
225 Вызывает ASSERT_EQ(output->getNeutralJointTranslationYs(), (dnac::ConstArrayView<float>{}))
226 Вызывает ASSERT_EQ(output->getNeutralJointTranslationZs(), (dnac::ConstArrayView<float>{}))
228 Вызывает ASSERT_EQ(output->getNeutralJointRotationXs(), (dnac::ConstArrayView<float>{}))
229 Вызывает ASSERT_EQ(output->getNeutralJointRotationYs(), (dnac::ConstArrayView<float>{}))
230 Вызывает ASSERT_EQ(output->getNeutralJointRotationZs(), (dnac::ConstArrayView<float>{}))
232 Вызывает ASSERT_EQ(output->getJointGroupCount(), 1u)
234 Вызывает ASSERT_EQ(output->getJointGroupJointIndices(0), (dnac::ConstArrayView<std::uint16_t>{}))
236 Объявляет — static const std::uint16_t expectedLODs[] = {0u, 0u};
237 Вызывает ASSERT_ELEMENTS_EQ(output->getJointGroupLODs(0), (dnac::ConstArrayView<std::uint16_t>{expectedLODs, 2ul}), 2ul)
239 Вызывает ASSERT_EQ(output->getJointGroupInputIndices(0), (dnac::ConstArrayView<std::uint16_t>{}))
240 Вызывает ASSERT_EQ(output->getJointGroupOutputIndices(0), (dnac::ConstArrayView<std::uint16_t>{}))
241 Вызывает ASSERT_EQ(output->getJointGroupValues(0), (dnac::ConstArrayView<float>{}))
243 Вызывает ASSERT_EQ(output->getSkinWeightsCount(0), 4u)
245 Вызывает ASSERT_EQ(output->getSkinWeightsJointIndices(0, 0), (dnac::ConstArrayView<std::uint16_t>{}))
246 Вызывает ASSERT_EQ(output->getSkinWeightsJointIndices(0, 1), (dnac::ConstArrayView<std::uint16_t>{}))
247 Вызывает ASSERT_EQ(output->getSkinWeightsJointIndices(0, 2), (dnac::ConstArrayView<std::uint16_t>{}))
248 Вызывает ASSERT_EQ(output->getSkinWeightsJointIndices(0, 3), (dnac::ConstArrayView<std::uint16_t>{}))
250 Вызывает ASSERT_EQ(output->getSkinWeightsValues(0, 0), (dnac::ConstArrayView<float>{}))
251 Вызывает ASSERT_EQ(output->getSkinWeightsValues(0, 1), (dnac::ConstArrayView<float>{}))
252 Вызывает ASSERT_EQ(output->getSkinWeightsValues(0, 2), (dnac::ConstArrayView<float>{}))
253 Вызывает ASSERT_EQ(output->getSkinWeightsValues(0, 3), (dnac::ConstArrayView<float>{}))
```

<a id="sym-54932"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRemoveJointCommand.cpp, строка 256 · function

```
TEST_F(RemoveJointCommandTest,RemoveAllJoints)
```

AST · строки 256–303

```
257 Объявляет — const auto jointCount = output->getJointCount();
258 Объявляет — dnac::RemoveJointCommand cmd;
259 Объявляет — std::vector<std::uint16_t> jointsToRemove;
260 Вызывает jointsToRemove.resize(jointCount)
261 Вызывает std::iota(jointsToRemove.begin(), jointsToRemove.end(), static_cast<std::uint16_t>(0u))
262 Вызывает cmd.setJointIndices(dnac::ConstArrayView<std::uint16_t>{jointsToRemove})
263 Вызывает cmd.run(output.get())
265 Вызывает ASSERT_EQ(output->getJointCount(), 0u)
266 Вызывает ASSERT_EQ(output->getJointRowCount(), 0u)
268 Вызывает ASSERT_EQ(output->getJointIndicesForLOD(0), (dnac::ConstArrayView<std::uint16_t>{}))
269 Вызывает ASSERT_EQ(output->getJointIndicesForLOD(1), (dnac::ConstArrayView<std::uint16_t>{}))
271 Вызывает ASSERT_EQ(output->getJointParentIndex(0), static_cast<std::uint16_t>(-1))
273 Вызывает ASSERT_EQ(output->getNeutralJointTranslationXs(), (dnac::ConstArrayView<float>{}))
274 Вызывает ASSERT_EQ(output->getNeutralJointTranslationYs(), (dnac::ConstArrayView<float>{}))
275 Вызывает ASSERT_EQ(output->getNeutralJointTranslationZs(), (dnac::ConstArrayView<float>{}))
277 Вызывает ASSERT_EQ(output->getNeutralJointRotationXs(), (dnac::ConstArrayView<float>{}))
278 Вызывает ASSERT_EQ(output->getNeutralJointRotationYs(), (dnac::ConstArrayView<float>{}))
279 Вызывает ASSERT_EQ(output->getNeutralJointRotationZs(), (dnac::ConstArrayView<float>{}))
281 Вызывает ASSERT_EQ(output->getJointGroupCount(), 1u)
283 Вызывает ASSERT_EQ(output->getJointGroupJointIndices(0), (dnac::ConstArrayView<std::uint16_t>{}))
285 Объявляет — static const std::uint16_t expectedLODs[] = {0u, 0u};
286 Вызывает ASSERT_ELEMENTS_EQ(output->getJointGroupLODs(0), (dnac::ConstArrayView<std::uint16_t>{expectedLODs, 2ul}), 2ul)
288 Вызывает ASSERT_EQ(output->getJointGroupInputIndices(0), (dnac::ConstArrayView<std::uint16_t>{}))
289 Вызывает ASSERT_EQ(output->getJointGroupOutputIndices(0), (dnac::ConstArrayView<std::uint16_t>{}))
290 Вызывает ASSERT_EQ(output->getJointGroupValues(0), (dnac::ConstArrayView<float>{}))
292 Вызывает ASSERT_EQ(output->getSkinWeightsCount(0), 4u)
294 Вызывает ASSERT_EQ(output->getSkinWeightsJointIndices(0, 0), (dnac::ConstArrayView<std::uint16_t>{}))
295 Вызывает ASSERT_EQ(output->getSkinWeightsJointIndices(0, 1), (dnac::ConstArrayView<std::uint16_t>{}))
296 Вызывает ASSERT_EQ(output->getSkinWeightsJointIndices(0, 2), (dnac::ConstArrayView<std::uint16_t>{}))
297 Вызывает ASSERT_EQ(output->getSkinWeightsJointIndices(0, 3), (dnac::ConstArrayView<std::uint16_t>{}))
299 Вызывает ASSERT_EQ(output->getSkinWeightsValues(0, 0), (dnac::ConstArrayView<float>{}))
300 Вызывает ASSERT_EQ(output->getSkinWeightsValues(0, 1), (dnac::ConstArrayView<float>{}))
301 Вызывает ASSERT_EQ(output->getSkinWeightsValues(0, 2), (dnac::ConstArrayView<float>{}))
302 Вызывает ASSERT_EQ(output->getSkinWeightsValues(0, 3), (dnac::ConstArrayView<float>{}))
```

<a id="sym-54933"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRemoveJointCommand.cpp, строка 305 · function

```
TEST_F(RemoveJointCommandTest,RemoveJointNotInAnyLOD)
```

AST · строки 305–394

```
306 Объявляет — dnac::RemoveJointCommand cmd(3u);
307 Вызывает cmd.run(output.get())
309 Вызывает ASSERT_EQ(output->getJointCount(), 3u)
310 Вызывает ASSERT_EQ(output->getJointRowCount(), 3u * 9u)
312 Объявляет — static const char* expectedJointNames[] = {"JA", "JB", "JC"};
313 Цикл — for (std::uint16_t i = 0; i < 3; ++i)
314   Вызывает ASSERT_EQ(output->getJointName(i), (dnac::StringView{expectedJointNames[i], 2ul}))
317 Объявляет — static const std::uint16_t expectedJointIndicesPerLOD0[] = {0u, 1u, 2u};
318 Объявляет — static const std::uint16_t expectedJointIndicesPerLOD1[] = {0u, 1u};
319 Вызывает ASSERT_ELEMENTS_EQ(output->getJointIndicesForLOD(0), (dnac::ConstArrayView<std::uint16_t>{expectedJointIndicesPerLOD0, 3ul}), 3ul)
322 Вызывает ASSERT_ELEMENTS_EQ(output->getJointIndicesForLOD(1), (dnac::ConstArrayView<std::uint16_t>{expectedJointIndicesPerLOD1, 2ul}), 2ul)
326 Вызывает ASSERT_EQ(output->getJointParentIndex(0), 0)
327 Вызывает ASSERT_EQ(output->getJointParentIndex(1), 0)
328 Вызывает ASSERT_EQ(output->getJointParentIndex(2), 1)
329 Вызывает ASSERT_EQ(output->getJointParentIndex(3), static_cast<std::uint16_t>(-1))
331 Объявляет — static const float expectedNeutralXs[] = {1.0f, 4.0f, 7.0f};
332 Объявляет — static const float expectedNeutralYs[] = {2.0f, 5.0f, 8.0f};
333 Объявляет — static const float expectedNeutralZs[] = {3.0f, 6.0f, 9.0f};
334 Вызывает ASSERT_ELEMENTS_EQ(output->getNeutralJointTranslationXs(), (dnac::ConstArrayView<float>{expectedNeutralXs, 3ul}), 3ul)
335 Вызывает ASSERT_ELEMENTS_EQ(output->getNeutralJointTranslationYs(), (dnac::ConstArrayView<float>{expectedNeutralYs, 3ul}), 3ul)
336 Вызывает ASSERT_ELEMENTS_EQ(output->getNeutralJointTranslationZs(), (dnac::ConstArrayView<float>{expectedNeutralZs, 3ul}), 3ul)
338 Вызывает ASSERT_ELEMENTS_EQ(output->getNeutralJointRotationXs(), (dnac::ConstArrayView<float>{expectedNeutralXs, 3ul}), 3ul)
339 Вызывает ASSERT_ELEMENTS_EQ(output->getNeutralJointRotationYs(), (dnac::ConstArrayView<float>{expectedNeutralYs, 3ul}), 3ul)
340 Вызывает ASSERT_ELEMENTS_EQ(output->getNeutralJointRotationZs(), (dnac::ConstArrayView<float>{expectedNeutralZs, 3ul}), 3ul)
342 Вызывает ASSERT_EQ(output->getJointGroupCount(), 1u)
344 Объявляет — static const std::uint16_t expectedJointIndices[] = {0u, 1u, 2u};
345 Вызывает ASSERT_ELEMENTS_EQ(output->getJointGroupJointIndices(0), (dnac::ConstArrayView<std::uint16_t>{expectedJointIndices, 3ul}), 3ul)
349 Объявляет — static const std::uint16_t expectedLODs[] = {4u, 2u};
350 Вызывает ASSERT_ELEMENTS_EQ(output->getJointGroupLODs(0), (dnac::ConstArrayView<std::uint16_t>{expectedLODs, 2ul}), 2ul)
352 Объявляет — static const std::uint16_t expectedInputIndices[] = {13, 56, 120};
353 Вызывает ASSERT_ELEMENTS_EQ(output->getJointGroupInputIndices(0), (dnac::ConstArrayView<std::uint16_t>{expectedInputIndices, 3ul}), 3ul)
357 Объявляет — static const std::uint16_t expectedOutputIndices[] = {8, 9, 17, 18};
358 Вызывает ASSERT_ELEMENTS_EQ(output->getJointGroupOutputIndices(0), (dnac::ConstArrayView<std::uint16_t>{expectedOutputIndices, 4ul}), 4ul)
362 Объявляет — static const float expectedValues[] = {0.5f, 0.2f, 0.3f, 0.25f, 0.4f, 0.15f, 0.1f, 0.1f, 0.9f, 0.1f, 0.75f, 1.0f};
363 Вызывает ASSERT_ELEMENTS_EQ(output->getJointGroupValues(0), (dnac::ConstArrayView<float>{expectedValues, 12ul}), 12ul)
365 Вызывает ASSERT_EQ(output->getSkinWeightsCount(0), 4u)
367 Объявляет — static const std::uint16_t expectedSWJointIndices0[] = {0, 1, 2};
368 Объявляет — static const std::uint16_t expectedSWJointIndices1[] = {0, 1};
369 Объявляет — static const std::uint16_t expectedSWJointIndices2[] = {1, 2};
370 Объявляет — static const std::uint16_t expectedSWJointIndices3[] = {1};
372 Вызывает ASSERT_ELEMENTS_EQ(output->getSkinWeightsJointIndices(0, 0), (dnac::ConstArrayView<std::uint16_t>{expectedSWJointIndices0, 3ul}), 3ul)
375 Вызывает ASSERT_ELEMENTS_EQ(output->getSkinWeightsJointIndices(0, 1), (dnac::ConstArrayView<std::uint16_t>{expectedSWJointIndices1, 2ul}), 2ul)
378 Вызывает ASSERT_ELEMENTS_EQ(output->getSkinWeightsJointIndices(0, 2), (dnac::ConstArrayView<std::uint16_t>{expectedSWJointIndices2, 2ul}), 2ul)
381 Вызывает ASSERT_ELEMENTS_EQ(output->getSkinWeightsJointIndices(0, 3), (dnac::ConstArrayView<std::uint16_t>{expectedSWJointIndices3, 1ul}), 1ul)
385 Объявляет — static const float expectedSWValues0[] = {0.1f, 0.7f, 0.2f};
386 Объявляет — static const float expectedSWValues1[] = {0.2f, 0.8f};
387 Объявляет — static const float expectedSWValues2[] = {0.4f, 0.6f};
388 Объявляет — static const float expectedSWValues3[] = {1.0f};
390 Вызывает ASSERT_ELEMENTS_NEAR(output->getSkinWeightsValues(0, 0), (dnac::ConstArrayView<float>{expectedSWValues0, 3ul}), 3ul, 0.0001f)
391 Вызывает ASSERT_ELEMENTS_NEAR(output->getSkinWeightsValues(0, 1), (dnac::ConstArrayView<float>{expectedSWValues1, 2ul}), 2ul, 0.0001f)
392 Вызывает ASSERT_ELEMENTS_NEAR(output->getSkinWeightsValues(0, 2), (dnac::ConstArrayView<float>{expectedSWValues2, 2ul}), 2ul, 0.0001f)
393 Вызывает ASSERT_ELEMENTS_NEAR(output->getSkinWeightsValues(0, 3), (dnac::ConstArrayView<float>{expectedSWValues3, 1ul}), 1ul, 0.0001f)
```

<a id="sym-54934"></a>

## __anon7e5a4e040111::RemoveMeshCommandTest::SetUp

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRemoveMeshCommand.cpp, строка 17 · function

```
void __anon7e5a4e040111::RemoveMeshCommandTest::SetUp()
```

AST · строки 17–20

```
18 Объявляет — MeshDNAReader fixtures;
19 Записывает в output значение dnac::makeScoped<dnac::DNACalibDNAReader>(&fixtures)
```

<a id="sym-54935"></a>

## __anon7e5a4e040111::RemoveMeshCommandTest::TearDown

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRemoveMeshCommand.cpp, строка 22 · function

```
void __anon7e5a4e040111::RemoveMeshCommandTest::TearDown()
```

AST · строки 22–23

```
22 Пустое тело функции.
```

<a id="sym-54936"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRemoveMeshCommand.cpp, строка 31 · function

```
TEST_F(RemoveMeshCommandTest,RemoveSingleMesh)
```

AST · строки 31–138

```
32 Объявляет — dnac::RemoveMeshCommand cmd(static_cast<std::uint16_t>(0));
34 Вызывает ASSERT_EQ(output->getLODCount(), 2u)
37 Вызывает ASSERT_EQ(output->getMeshCount(), 3u)
38 Вызывает ASSERT_STREQ(output->getMeshName(0).c_str(), "mesh0")
39 Вызывает ASSERT_STREQ(output->getMeshName(1).c_str(), "mesh1")
40 Вызывает ASSERT_STREQ(output->getMeshName(2).c_str(), "mesh2")
42 Вызывает ASSERT_EQ(output->getMeshIndexListCount(), 2u)
44 Объявляет — const std::array<std::uint16_t, 3u> meshIndicesForLOD0 = {0u, 1u, 2u};
45 Вызывает ASSERT_ELEMENTS_EQ(output->getMeshIndicesForLOD(0), meshIndicesForLOD0, meshIndicesForLOD0.size())
46 Объявляет — const std::array<std::uint16_t, 2u> meshIndicesForLOD1 = {1u, 2u};
47 Вызывает ASSERT_ELEMENTS_EQ(output->getMeshIndicesForLOD(1), meshIndicesForLOD1, meshIndicesForLOD1.size())
49 Вызывает ASSERT_EQ(output->getMeshBlendShapeChannelMappingCount(), 6u)
50 Объявляет — const auto mbscm0 = output->getMeshBlendShapeChannelMapping(0u);
51 Вызывает ASSERT_EQ(mbscm0.meshIndex, 0u)
52 Вызывает ASSERT_EQ(mbscm0.blendShapeChannelIndex, 0u)
54 Объявляет — const auto mbscm1 = output->getMeshBlendShapeChannelMapping(1u);
55 Вызывает ASSERT_EQ(mbscm1.meshIndex, 0u)
56 Вызывает ASSERT_EQ(mbscm1.blendShapeChannelIndex, 1u)
58 Объявляет — const auto mbscm2 = output->getMeshBlendShapeChannelMapping(2u);
59 Вызывает ASSERT_EQ(mbscm2.meshIndex, 1u)
60 Вызывает ASSERT_EQ(mbscm2.blendShapeChannelIndex, 2u)
62 Объявляет — const auto mbscm3 = output->getMeshBlendShapeChannelMapping(3u);
63 Вызывает ASSERT_EQ(mbscm3.meshIndex, 1u)
64 Вызывает ASSERT_EQ(mbscm3.blendShapeChannelIndex, 3u)
66 Объявляет — const auto mbscm4 = output->getMeshBlendShapeChannelMapping(4u);
67 Вызывает ASSERT_EQ(mbscm4.meshIndex, 2u)
68 Вызывает ASSERT_EQ(mbscm4.blendShapeChannelIndex, 4u)
70 Объявляет — const auto mbscm5 = output->getMeshBlendShapeChannelMapping(5u);
71 Вызывает ASSERT_EQ(mbscm5.meshIndex, 2u)
72 Вызывает ASSERT_EQ(mbscm5.blendShapeChannelIndex, 5u)
74 Объявляет — const std::array<std::uint16_t, 6u> meshBlendShapeChannelMappingIndicesForLOD0 = {0u, 1u, 2u, 3u, 4u, 5u};
75 Вызывает ASSERT_ELEMENTS_EQ(output->getMeshBlendShapeChannelMappingIndicesForLOD(0u), meshBlendShapeChannelMappingIndicesForLOD0, meshBlendShapeChannelMappingIndicesForLOD0.size())
79 Объявляет — const std::array<std::uint16_t, 4u> meshBlendShapeChannelMappingIndicesForLOD1 = {2u, 3u, 4u, 5u};
80 Вызывает ASSERT_ELEMENTS_EQ(output->getMeshBlendShapeChannelMappingIndicesForLOD(1u), meshBlendShapeChannelMappingIndicesForLOD1, meshBlendShapeChannelMappingIndicesForLOD1.size())
85 Вызывает ASSERT_EQ(output->getVertexPositionCount(0u), 3u)
86 Вызывает ASSERT_EQ(output->getVertexPositionCount(1u), 2u)
87 Вызывает ASSERT_EQ(output->getVertexPositionCount(2u), 2u)
90 Вызывает cmd.run(output.get())
92 Вызывает ASSERT_EQ(output->getLODCount(), 2u)
95 Вызывает ASSERT_EQ(output->getMeshCount(), 2u)
96 Вызывает ASSERT_STREQ(output->getMeshName(0).c_str(), "mesh1")
97 Вызывает ASSERT_STREQ(output->getMeshName(1).c_str(), "mesh2")
99 Вызывает ASSERT_EQ(output->getMeshIndexListCount(), 2u)
101 Объявляет — const std::array<std::uint16_t, 2u> filteredMeshIndicesForLOD0 = {0u, 1u};
102 Вызывает ASSERT_ELEMENTS_EQ(output->getMeshIndicesForLOD(0), filteredMeshIndicesForLOD0, filteredMeshIndicesForLOD0.size())
103 Объявляет — const std::array<std::uint16_t, 2u> filteredMeshIndicesForLOD1 = {0u, 1u};
104 Вызывает ASSERT_ELEMENTS_EQ(output->getMeshIndicesForLOD(1), filteredMeshIndicesForLOD1, filteredMeshIndicesForLOD1.size())
106 Вызывает ASSERT_EQ(output->getMeshBlendShapeChannelMappingCount(), 4u)
108 Объявляет — const auto fmbscm0 = output->getMeshBlendShapeChannelMapping(0u);
109 Вызывает ASSERT_EQ(fmbscm0.meshIndex, 0u)
110 Вызывает ASSERT_EQ(fmbscm0.blendShapeChannelIndex, 2u)
112 Объявляет — const auto fmbscm1 = output->getMeshBlendShapeChannelMapping(1u);
113 Вызывает ASSERT_EQ(fmbscm1.meshIndex, 0u)
114 Вызывает ASSERT_EQ(fmbscm1.blendShapeChannelIndex, 3u)
116 Объявляет — const auto fmbscm2 = output->getMeshBlendShapeChannelMapping(2u);
117 Вызывает ASSERT_EQ(fmbscm2.meshIndex, 1u)
118 Вызывает ASSERT_EQ(fmbscm2.blendShapeChannelIndex, 4u)
120 Объявляет — const auto fmbscm3 = output->getMeshBlendShapeChannelMapping(3u);
121 Вызывает ASSERT_EQ(fmbscm3.meshIndex, 1u)
122 Вызывает ASSERT_EQ(fmbscm3.blendShapeChannelIndex, 5u)
124 Объявляет — const std::array<std::uint16_t, 4u> filteredMeshBlendShapeChannelMappingIndicesForLOD0 = {0u, 1u, 2u, 3u};
125 Вызывает ASSERT_ELEMENTS_EQ(output->getMeshBlendShapeChannelMappingIndicesForLOD(0u), filteredMeshBlendShapeChannelMappingIndicesForLOD0, filteredMeshBlendShapeChannelMappingIndicesForLOD0.size())
129 Объявляет — const std::array<std::uint16_t, 4u> filteredMeshBlendShapeChannelMappingIndicesForLOD1 = {0u, 1u, 2u, 3u};
130 Вызывает ASSERT_ELEMENTS_EQ(output->getMeshBlendShapeChannelMappingIndicesForLOD(1u), filteredMeshBlendShapeChannelMappingIndicesForLOD1, filteredMeshBlendShapeChannelMappingIndicesForLOD1.size())
135 Вызывает ASSERT_EQ(output->getVertexPositionCount(0u), 2u)
136 Вызывает ASSERT_EQ(output->getVertexPositionCount(1u), 2u)
137 Вызывает ASSERT_EQ(output->getVertexPositionCount(2u), 0u)
```

<a id="sym-54937"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRemoveMeshCommand.cpp, строка 140 · function

```
TEST_F(RemoveMeshCommandTest,RemoveMultipleMeshes)
```

AST · строки 140–239

```
141 Объявляет — std::vector<std::uint16_t> meshIndices{0u, 2u};
142 Объявляет — dnac::RemoveMeshCommand cmd;
143 Вызывает cmd.setMeshIndices(dnac::ConstArrayView<std::uint16_t>{meshIndices})
145 Вызывает ASSERT_EQ(output->getLODCount(), 2u)
148 Вызывает ASSERT_EQ(output->getMeshCount(), 3u)
149 Вызывает ASSERT_STREQ(output->getMeshName(0).c_str(), "mesh0")
150 Вызывает ASSERT_STREQ(output->getMeshName(1).c_str(), "mesh1")
151 Вызывает ASSERT_STREQ(output->getMeshName(2).c_str(), "mesh2")
153 Вызывает ASSERT_EQ(output->getMeshIndexListCount(), 2u)
155 Объявляет — const std::array<std::uint16_t, 3u> meshIndicesForLOD0 = {0u, 1u, 2u};
156 Вызывает ASSERT_ELEMENTS_EQ(output->getMeshIndicesForLOD(0), meshIndicesForLOD0, meshIndicesForLOD0.size())
157 Объявляет — const std::array<std::uint16_t, 2u> meshIndicesForLOD1 = {1u, 2u};
158 Вызывает ASSERT_ELEMENTS_EQ(output->getMeshIndicesForLOD(1), meshIndicesForLOD1, meshIndicesForLOD1.size())
160 Вызывает ASSERT_EQ(output->getMeshBlendShapeChannelMappingCount(), 6u)
161 Объявляет — const auto mbscm0 = output->getMeshBlendShapeChannelMapping(0u);
162 Вызывает ASSERT_EQ(mbscm0.meshIndex, 0u)
163 Вызывает ASSERT_EQ(mbscm0.blendShapeChannelIndex, 0u)
165 Объявляет — const auto mbscm1 = output->getMeshBlendShapeChannelMapping(1u);
166 Вызывает ASSERT_EQ(mbscm1.meshIndex, 0u)
167 Вызывает ASSERT_EQ(mbscm1.blendShapeChannelIndex, 1u)
169 Объявляет — const auto mbscm2 = output->getMeshBlendShapeChannelMapping(2u);
170 Вызывает ASSERT_EQ(mbscm2.meshIndex, 1u)
171 Вызывает ASSERT_EQ(mbscm2.blendShapeChannelIndex, 2u)
173 Объявляет — const auto mbscm3 = output->getMeshBlendShapeChannelMapping(3u);
174 Вызывает ASSERT_EQ(mbscm3.meshIndex, 1u)
175 Вызывает ASSERT_EQ(mbscm3.blendShapeChannelIndex, 3u)
177 Объявляет — const auto mbscm4 = output->getMeshBlendShapeChannelMapping(4u);
178 Вызывает ASSERT_EQ(mbscm4.meshIndex, 2u)
179 Вызывает ASSERT_EQ(mbscm4.blendShapeChannelIndex, 4u)
181 Объявляет — const auto mbscm5 = output->getMeshBlendShapeChannelMapping(5u);
182 Вызывает ASSERT_EQ(mbscm5.meshIndex, 2u)
183 Вызывает ASSERT_EQ(mbscm5.blendShapeChannelIndex, 5u)
185 Объявляет — const std::array<std::uint16_t, 6u> meshBlendShapeChannelMappingIndicesForLOD0 = {0u, 1u, 2u, 3u, 4u, 5u};
186 Вызывает ASSERT_ELEMENTS_EQ(output->getMeshBlendShapeChannelMappingIndicesForLOD(0u), meshBlendShapeChannelMappingIndicesForLOD0, meshBlendShapeChannelMappingIndicesForLOD0.size())
190 Объявляет — const std::array<std::uint16_t, 4u> meshBlendShapeChannelMappingIndicesForLOD1 = {2u, 3u, 4u, 5u};
191 Вызывает ASSERT_ELEMENTS_EQ(output->getMeshBlendShapeChannelMappingIndicesForLOD(1u), meshBlendShapeChannelMappingIndicesForLOD1, meshBlendShapeChannelMappingIndicesForLOD1.size())
196 Вызывает ASSERT_EQ(output->getVertexPositionCount(0u), 3u)
197 Вызывает ASSERT_EQ(output->getVertexPositionCount(1u), 2u)
198 Вызывает ASSERT_EQ(output->getVertexPositionCount(2u), 2u)
201 Вызывает cmd.run(output.get())
203 Вызывает ASSERT_EQ(output->getLODCount(), 2u)
206 Вызывает ASSERT_EQ(output->getMeshCount(), 1u)
207 Вызывает ASSERT_STREQ(output->getMeshName(0).c_str(), "mesh1")
209 Вызывает ASSERT_EQ(output->getMeshIndexListCount(), 2u)
211 Объявляет — const std::array<std::uint16_t, 1u> filteredMeshIndicesForLOD0 = {0u};
212 Вызывает ASSERT_ELEMENTS_EQ(output->getMeshIndicesForLOD(0), filteredMeshIndicesForLOD0, filteredMeshIndicesForLOD0.size())
213 Объявляет — const std::array<std::uint16_t, 1u> filteredMeshIndicesForLOD1 = {0u};
214 Вызывает ASSERT_ELEMENTS_EQ(output->getMeshIndicesForLOD(1), filteredMeshIndicesForLOD1, filteredMeshIndicesForLOD1.size())
216 Вызывает ASSERT_EQ(output->getMeshBlendShapeChannelMappingCount(), 2u)
218 Объявляет — const auto fmbscm0 = output->getMeshBlendShapeChannelMapping(0u);
219 Вызывает ASSERT_EQ(fmbscm0.meshIndex, 0u)
220 Вызывает ASSERT_EQ(fmbscm0.blendShapeChannelIndex, 2u)
222 Объявляет — const auto fmbscm1 = output->getMeshBlendShapeChannelMapping(1u);
223 Вызывает ASSERT_EQ(fmbscm1.meshIndex, 0u)
224 Вызывает ASSERT_EQ(fmbscm1.blendShapeChannelIndex, 3u)
226 Объявляет — const std::array<std::uint16_t, 2u> filteredMeshBlendShapeChannelMappingIndicesForLOD0 = {0u, 1u};
227 Вызывает ASSERT_ELEMENTS_EQ(output->getMeshBlendShapeChannelMappingIndicesForLOD(0u), filteredMeshBlendShapeChannelMappingIndicesForLOD0, filteredMeshBlendShapeChannelMappingIndicesForLOD0.size())
231 Объявляет — const std::array<std::uint16_t, 2u> filteredMeshBlendShapeChannelMappingIndicesForLOD1 = {0u, 1u};
232 Вызывает ASSERT_ELEMENTS_EQ(output->getMeshBlendShapeChannelMappingIndicesForLOD(1u), filteredMeshBlendShapeChannelMappingIndicesForLOD1, filteredMeshBlendShapeChannelMappingIndicesForLOD1.size())
237 Вызывает ASSERT_EQ(output->getVertexPositionCount(0u), 2u)
238 Вызывает ASSERT_EQ(output->getVertexPositionCount(1u), 0u)
```

<a id="sym-54938"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRemoveMeshCommand.cpp, строка 241 · function

```
TEST_F(RemoveMeshCommandTest,RemoveAllMeshesOneByOne)
```

AST · строки 241–264

```
242 Объявляет — const auto meshCount = output->getMeshCount();
243 Объявляет — dnac::RemoveMeshCommand cmd;
244 Цикл — for (std::uint16_t meshIndex = 0u; meshIndex < meshCount; ++meshIndex)
245   Вызывает cmd.setMeshIndex(0)
246   Вызывает cmd.run(output.get())
249 Вызывает ASSERT_EQ(output->getLODCount(), 2u)
252 Вызывает ASSERT_EQ(output->getMeshCount(), 0u)
254 Вызывает ASSERT_EQ(output->getMeshIndexListCount(), 2u)
255 Вызывает ASSERT_EQ(output->getMeshIndicesForLOD(0).size(), 0ul)
256 Вызывает ASSERT_EQ(output->getMeshIndicesForLOD(1).size(), 0ul)
258 Вызывает ASSERT_EQ(output->getMeshBlendShapeChannelMappingCount(), 0u)
259 Вызывает ASSERT_EQ(output->getMeshBlendShapeChannelMappingIndicesForLOD(0u).size(), 0ul)
260 Вызывает ASSERT_EQ(output->getMeshBlendShapeChannelMappingIndicesForLOD(1u).size(), 0ul)
263 Вызывает ASSERT_EQ(output->getVertexPositionCount(0u), 0u)
```

<a id="sym-54939"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRemoveMeshCommand.cpp, строка 266 · function

```
TEST_F(RemoveMeshCommandTest,RemoveAllMeshes)
```

AST · строки 266–287

```
267 Объявляет — const auto meshCount = output->getMeshCount();
268 Объявляет — std::vector<std::uint16_t> meshesToRemove;
269 Вызывает meshesToRemove.resize(meshCount)
270 Вызывает std::iota(meshesToRemove.begin(), meshesToRemove.end(), static_cast<std::uint16_t>(0u))
271 Объявляет — dnac::RemoveMeshCommand cmd{dnac::ConstArrayView<std::uint16_t>{meshesToRemove}};
272 Вызывает cmd.run(output.get())
275 Вызывает ASSERT_EQ(output->getMeshCount(), 0u)
277 Вызывает ASSERT_EQ(output->getMeshIndexListCount(), 2u)
278 Вызывает ASSERT_EQ(output->getMeshIndicesForLOD(0).size(), 0ul)
279 Вызывает ASSERT_EQ(output->getMeshIndicesForLOD(1).size(), 0ul)
281 Вызывает ASSERT_EQ(output->getMeshBlendShapeChannelMappingCount(), 0u)
282 Вызывает ASSERT_EQ(output->getMeshBlendShapeChannelMappingIndicesForLOD(0u).size(), 0ul)
283 Вызывает ASSERT_EQ(output->getMeshBlendShapeChannelMappingIndicesForLOD(1u).size(), 0ul)
286 Вызывает ASSERT_EQ(output->getVertexPositionCount(0u), 0u)
```

<a id="sym-54940"></a>

## __anon5d9fffd80111::RotatableDNAReader::RotatableDNAReader

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRotateCommand.cpp, строка 17 · function

```
__anon5d9fffd80111::RotatableDNAReader::RotatableDNAReader(dnac::MemoryResource * memRes=nullptr)
```

AST · строки 17–82

```
17 Инициализирует — : neutralJointRotations{memRes}, neutralJointTranslations{memRes}, vertexPositions{memRes}, blendShapeNames{memRes}, bsChannelIndices{memRes}, bsTargetDeltas{memRes}, bsTargetVertexIndices{memRes}
26 Записывает в jointHierarchy значение {0, 0}
27 Объявляет — float jrxs[] = {1.0f, 2.5f};
28 Объявляет — float jrys[] = {3.0f, 4.5f};
29 Объявляет — float jrzs[] = {4.0f, 8.0f};
30 Вызывает neutralJointRotations.xs.assign(jrxs, jrxs + 2ul)
31 Вызывает neutralJointRotations.ys.assign(jrys, jrys + 2ul)
32 Вызывает neutralJointRotations.zs.assign(jrzs, jrzs + 2ul)
34 Объявляет — float jtxs[] = {1.0f, 2.5f};
35 Объявляет — float jtys[] = {3.0f, 4.5f};
36 Объявляет — float jtzs[] = {4.0f, 8.0f};
37 Вызывает neutralJointTranslations.xs.assign(jtxs, jtxs + 2ul)
38 Вызывает neutralJointTranslations.ys.assign(jtys, jtys + 2ul)
39 Вызывает neutralJointTranslations.zs.assign(jtzs, jtzs + 2ul)
41 Объявляет — float vxs[] = {4.0f, 12.0f, 23.5f, -4.0f, 2.0f};
42 Объявляет — float vys[] = {1.0f, 2.0f, 3.0f, 4.0f, 5.0f};
43 Объявляет — float vzs[] = {11.0f, -5.5f, 22.0f, 3.0f, 6.1f};
44 Вызывает vertexPositions.xs.assign(vxs, vxs + 5ul)
45 Вызывает vertexPositions.ys.assign(vys, vys + 5ul)
46 Вызывает vertexPositions.zs.assign(vzs, vzs + 5ul)
48 Вызывает bsChannelIndices.assign({{0u, 1u, 2u}})
50 Объявляет — const auto meshCount = RotatableDNAReader::getMeshCount();
51 Вызывает bsTargetDeltas.resize(meshCount)
52 Вызывает bsTargetDeltas[0].resize(3u, dnac::RawVector3Vector{memRes})
53 Объявляет — float xs1[] = {1.0f, 1.0f, 1.0f, 1.0f, 1.0f};
54 Объявляет — float ys1[] = {2.0f, 2.0f, 2.0f, 2.0f, 2.0f};
55 Объявляет — float zs1[] = {3.0f, 3.0f, 3.0f, 3.0f, 3.0f};
57 Объявляет — float xs2[] = {4.0f, 4.0f, 4.0f, 4.0f, 4.0f};
58 Объявляет — float ys2[] = {5.0f, 5.0f, 5.0f, 5.0f, 5.0f};
59 Объявляет — float zs2[] = {6.0f, 6.0f, 6.0f, 6.0f, 6.0f};
61 Объявляет — float xs3[] = {7.0f, 7.0f, 7.0f, 7.0f, 7.0f};
62 Объявляет — float ys3[] = {8.0f, 8.0f, 8.0f, 8.0f, 8.0f};
63 Объявляет — float zs3[] = {9.0f, 9.0f, 9.0f, 9.0f, 9.0f};
65 Вызывает bsTargetDeltas[0][0].xs.assign(xs1, xs1 + 5u)
66 Вызывает bsTargetDeltas[0][0].ys.assign(ys1, ys1 + 5u)
67 Вызывает bsTargetDeltas[0][0].zs.assign(zs1, zs1 + 5u)
69 Вызывает bsTargetDeltas[0][1].xs.assign(xs2, xs2 + 5u)
70 Вызывает bsTargetDeltas[0][1].ys.assign(ys2, ys2 + 5u)
71 Вызывает bsTargetDeltas[0][1].zs.assign(zs2, zs2 + 5u)
73 Вызывает bsTargetDeltas[0][2].xs.assign(xs3, xs3 + 5u)
74 Вызывает bsTargetDeltas[0][2].ys.assign(ys3, ys3 + 5u)
75 Вызывает bsTargetDeltas[0][2].zs.assign(zs3, zs3 + 5u)
77 Вызывает bsTargetVertexIndices.resize(meshCount)
78 Вызывает bsTargetVertexIndices[0].resize(3u)
79 Вызывает bsTargetVertexIndices[0][0].assign({0u, 1u, 2u, 3u, 4u})
80 Вызывает bsTargetVertexIndices[0][1].assign({0u, 1u, 2u, 3u, 4u})
81 Вызывает bsTargetVertexIndices[0][2].assign({0u, 1u, 2u, 3u, 4u})
```

<a id="sym-54941"></a>

## __anon5d9fffd80111::RotatableDNAReader::getJointParentIndex

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRotateCommand.cpp, строка 84 · function

```
std::uint16_t __anon5d9fffd80111::RotatableDNAReader::getJointParentIndex(std::uint16_t index) const
```

Возвращает результат индексирования jointHierarchy значением index. Проверка допустимости индекса внутри оператора [] зависит от типа jointHierarchy.

AST · строки 84–86

```
85 Возвращает jointHierarchy[index]
```

<a id="sym-54942"></a>

## __anon5d9fffd80111::RotatableDNAReader::getJointCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRotateCommand.cpp, строка 88 · function

```
std::uint16_t __anon5d9fffd80111::RotatableDNAReader::getJointCount() const
```

AST · строки 88–90

```
89 Возвращает static_cast<std::uint16_t>(jointHierarchy.size())
```

<a id="sym-54943"></a>

## __anon5d9fffd80111::RotatableDNAReader::getJointName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRotateCommand.cpp, строка 92 · function

```
dnac::StringView __anon5d9fffd80111::RotatableDNAReader::getJointName(std::uint16_t) const
```

AST · строки 92–94

```
93 Возвращает dnac::StringView{"A", 1ul}
```

<a id="sym-54944"></a>

## __anon5d9fffd80111::RotatableDNAReader::getMeshCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRotateCommand.cpp, строка 96 · function

```
std::uint16_t __anon5d9fffd80111::RotatableDNAReader::getMeshCount() const
```

AST · строки 96–98

```
97 Возвращает 1
```

<a id="sym-54945"></a>

## __anon5d9fffd80111::RotatableDNAReader::getMeshName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRotateCommand.cpp, строка 100 · function

```
dnac::StringView __anon5d9fffd80111::RotatableDNAReader::getMeshName(std::uint16_t) const
```

AST · строки 100–102

```
101 Возвращает dnac::StringView{"M", 1ul}
```

<a id="sym-54946"></a>

## __anon5d9fffd80111::RotatableDNAReader::getNeutralJointRotation

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRotateCommand.cpp, строка 104 · function

```
dnac::Vector3 __anon5d9fffd80111::RotatableDNAReader::getNeutralJointRotation(std::uint16_t index) const
```

AST · строки 104–106

```
105 Возвращает dnac::Vector3{neutralJointRotations.xs[index], neutralJointRotations.ys[index], neutralJointRotations.zs[index]}
```

<a id="sym-54947"></a>

## __anon5d9fffd80111::RotatableDNAReader::getNeutralJointRotationXs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRotateCommand.cpp, строка 108 · function

```
dnac::ConstArrayView<float> __anon5d9fffd80111::RotatableDNAReader::getNeutralJointRotationXs() const
```

AST · строки 108–110

```
109 Возвращает dnac::ConstArrayView<float>{neutralJointRotations.xs}
```

<a id="sym-54948"></a>

## __anon5d9fffd80111::RotatableDNAReader::getNeutralJointRotationYs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRotateCommand.cpp, строка 112 · function

```
dnac::ConstArrayView<float> __anon5d9fffd80111::RotatableDNAReader::getNeutralJointRotationYs() const
```

AST · строки 112–114

```
113 Возвращает dnac::ConstArrayView<float>{neutralJointRotations.ys}
```

<a id="sym-54949"></a>

## __anon5d9fffd80111::RotatableDNAReader::getNeutralJointRotationZs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRotateCommand.cpp, строка 116 · function

```
dnac::ConstArrayView<float> __anon5d9fffd80111::RotatableDNAReader::getNeutralJointRotationZs() const
```

AST · строки 116–118

```
117 Возвращает dnac::ConstArrayView<float>{neutralJointRotations.zs}
```

<a id="sym-54950"></a>

## __anon5d9fffd80111::RotatableDNAReader::getNeutralJointTranslation

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRotateCommand.cpp, строка 120 · function

```
dnac::Vector3 __anon5d9fffd80111::RotatableDNAReader::getNeutralJointTranslation(std::uint16_t index) const
```

AST · строки 120–124

```
121 Возвращает dnac::Vector3{neutralJointTranslations.xs[index], neutralJointTranslations.ys[index], neutralJointTranslations.zs[index]}
```

<a id="sym-54951"></a>

## __anon5d9fffd80111::RotatableDNAReader::getNeutralJointTranslationXs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRotateCommand.cpp, строка 126 · function

```
dnac::ConstArrayView<float> __anon5d9fffd80111::RotatableDNAReader::getNeutralJointTranslationXs() const
```

AST · строки 126–128

```
127 Возвращает dnac::ConstArrayView<float>{neutralJointTranslations.xs}
```

<a id="sym-54952"></a>

## __anon5d9fffd80111::RotatableDNAReader::getNeutralJointTranslationYs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRotateCommand.cpp, строка 130 · function

```
dnac::ConstArrayView<float> __anon5d9fffd80111::RotatableDNAReader::getNeutralJointTranslationYs() const
```

AST · строки 130–132

```
131 Возвращает dnac::ConstArrayView<float>{neutralJointTranslations.ys}
```

<a id="sym-54953"></a>

## __anon5d9fffd80111::RotatableDNAReader::getNeutralJointTranslationZs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRotateCommand.cpp, строка 134 · function

```
dnac::ConstArrayView<float> __anon5d9fffd80111::RotatableDNAReader::getNeutralJointTranslationZs() const
```

AST · строки 134–136

```
135 Возвращает dnac::ConstArrayView<float>{neutralJointTranslations.zs}
```

<a id="sym-54954"></a>

## __anon5d9fffd80111::RotatableDNAReader::getVertexPositionCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRotateCommand.cpp, строка 138 · function

```
std::uint32_t __anon5d9fffd80111::RotatableDNAReader::getVertexPositionCount(std::uint16_t) const
```

AST · строки 138–140

```
139 Возвращает static_cast<std::uint32_t>(vertexPositions.size())
```

<a id="sym-54955"></a>

## __anon5d9fffd80111::RotatableDNAReader::getVertexPosition

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRotateCommand.cpp, строка 142 · function

```
dnac::Vector3 __anon5d9fffd80111::RotatableDNAReader::getVertexPosition(std::uint16_t,std::uint32_t vertexIndex) const
```

AST · строки 142–144

```
143 Возвращает dnac::Vector3{vertexPositions.xs[vertexIndex], vertexPositions.ys[vertexIndex], vertexPositions.zs[vertexIndex]}
```

<a id="sym-54956"></a>

## __anon5d9fffd80111::RotatableDNAReader::getVertexPositionXs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRotateCommand.cpp, строка 146 · function

```
dnac::ConstArrayView<float> __anon5d9fffd80111::RotatableDNAReader::getVertexPositionXs(std::uint16_t) const
```

AST · строки 146–148

```
147 Возвращает dnac::ConstArrayView<float>{vertexPositions.xs}
```

<a id="sym-54957"></a>

## __anon5d9fffd80111::RotatableDNAReader::getVertexPositionYs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRotateCommand.cpp, строка 150 · function

```
dnac::ConstArrayView<float> __anon5d9fffd80111::RotatableDNAReader::getVertexPositionYs(std::uint16_t) const
```

AST · строки 150–152

```
151 Возвращает dnac::ConstArrayView<float>{vertexPositions.ys}
```

<a id="sym-54958"></a>

## __anon5d9fffd80111::RotatableDNAReader::getVertexPositionZs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRotateCommand.cpp, строка 154 · function

```
dnac::ConstArrayView<float> __anon5d9fffd80111::RotatableDNAReader::getVertexPositionZs(std::uint16_t) const
```

AST · строки 154–156

```
155 Возвращает dnac::ConstArrayView<float>{vertexPositions.zs}
```

<a id="sym-54959"></a>

## __anon5d9fffd80111::RotatableDNAReader::getBlendShapeChannelCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRotateCommand.cpp, строка 158 · function

```
std::uint16_t __anon5d9fffd80111::RotatableDNAReader::getBlendShapeChannelCount() const
```

AST · строки 158–160

```
159 Возвращает static_cast<std::uint16_t>(blendShapeNames.size())
```

<a id="sym-54960"></a>

## __anon5d9fffd80111::RotatableDNAReader::getBlendShapeChannelName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRotateCommand.cpp, строка 162 · function

```
dnac::StringView __anon5d9fffd80111::RotatableDNAReader::getBlendShapeChannelName(std::uint16_t index) const
```

AST · строки 162–164

```
163 Возвращает dnac::StringView{blendShapeNames[index]}
```

<a id="sym-54961"></a>

## __anon5d9fffd80111::RotatableDNAReader::getBlendShapeTargetCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRotateCommand.cpp, строка 166 · function

```
std::uint16_t __anon5d9fffd80111::RotatableDNAReader::getBlendShapeTargetCount(std::uint16_t meshIndex) const
```

AST · строки 166–171

```
167 Если (meshIndex < getMeshCount())
168   Возвращает static_cast<std::uint16_t>(bsChannelIndices[meshIndex].size())
170 Возвращает {}
```

<a id="sym-54962"></a>

## __anon5d9fffd80111::RotatableDNAReader::getBlendShapeChannelIndex

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRotateCommand.cpp, строка 173 · function

```
std::uint16_t __anon5d9fffd80111::RotatableDNAReader::getBlendShapeChannelIndex(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 173–180

```
174 Если (meshIndex < getMeshCount())
175   Если (blendShapeTargetIndex < getBlendShapeTargetCount(meshIndex))
176     Возвращает bsChannelIndices[meshIndex][blendShapeTargetIndex]
179 Возвращает {}
```

<a id="sym-54963"></a>

## __anon5d9fffd80111::RotatableDNAReader::getBlendShapeTargetDeltaCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRotateCommand.cpp, строка 182 · function

```
std::uint32_t __anon5d9fffd80111::RotatableDNAReader::getBlendShapeTargetDeltaCount(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 182–189

```
183 Если (meshIndex < getMeshCount())
184   Если (blendShapeTargetIndex < getBlendShapeTargetCount(meshIndex))
185     Возвращает static_cast<std::uint32_t>(bsTargetDeltas[meshIndex][blendShapeTargetIndex].size())
188 Возвращает {}
```

<a id="sym-54964"></a>

## __anon5d9fffd80111::RotatableDNAReader::getBlendShapeTargetDelta

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRotateCommand.cpp, строка 191 · function

```
dnac::Vector3 __anon5d9fffd80111::RotatableDNAReader::getBlendShapeTargetDelta(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,std::uint32_t deltaIndex) const
```

AST · строки 191–204

```
194 Если (meshIndex < getMeshCount())
195   Если (blendShapeTargetIndex < getBlendShapeTargetCount(meshIndex))
196     Если (deltaIndex < getBlendShapeTargetDeltaCount(meshIndex, blendShapeTargetIndex))
197       Возвращает dnac::Vector3{bsTargetDeltas[meshIndex][blendShapeTargetIndex].xs[deltaIndex], bsTargetDeltas[meshIndex][blendShapeTargetIndex].ys[deltaIndex], bsTargetDeltas[meshIndex][blendShapeTargetIndex].zs[deltaIndex]}
203 Возвращает {}
```

<a id="sym-54965"></a>

## __anon5d9fffd80111::RotatableDNAReader::getBlendShapeTargetDeltaXs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRotateCommand.cpp, строка 206 · function

```
dnac::ConstArrayView<float> __anon5d9fffd80111::RotatableDNAReader::getBlendShapeTargetDeltaXs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 206–214

```
208 Если (meshIndex < getMeshCount())
209   Если (blendShapeTargetIndex < getBlendShapeTargetCount(meshIndex))
210     Возвращает dnac::ConstArrayView<float>{bsTargetDeltas[meshIndex][blendShapeTargetIndex].xs}
213 Возвращает {}
```

<a id="sym-54966"></a>

## __anon5d9fffd80111::RotatableDNAReader::getBlendShapeTargetDeltaYs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRotateCommand.cpp, строка 216 · function

```
dnac::ConstArrayView<float> __anon5d9fffd80111::RotatableDNAReader::getBlendShapeTargetDeltaYs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 216–224

```
218 Если (meshIndex < getMeshCount())
219   Если (blendShapeTargetIndex < getBlendShapeTargetCount(meshIndex))
220     Возвращает dnac::ConstArrayView<float>{bsTargetDeltas[meshIndex][blendShapeTargetIndex].ys}
223 Возвращает {}
```

<a id="sym-54967"></a>

## __anon5d9fffd80111::RotatableDNAReader::getBlendShapeTargetDeltaZs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRotateCommand.cpp, строка 226 · function

```
dnac::ConstArrayView<float> __anon5d9fffd80111::RotatableDNAReader::getBlendShapeTargetDeltaZs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 226–234

```
228 Если (meshIndex < getMeshCount())
229   Если (blendShapeTargetIndex < getBlendShapeTargetCount(meshIndex))
230     Возвращает dnac::ConstArrayView<float>{bsTargetDeltas[meshIndex][blendShapeTargetIndex].zs}
233 Возвращает {}
```

<a id="sym-54968"></a>

## __anon5d9fffd80111::RotatableDNAReader::getBlendShapeTargetVertexIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRotateCommand.cpp, строка 236 · function

```
dnac::ConstArrayView<std::uint32_t> __anon5d9fffd80111::RotatableDNAReader::getBlendShapeTargetVertexIndices(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 236–244

```
238 Если (meshIndex < getMeshCount())
239   Если (blendShapeTargetIndex < getBlendShapeTargetCount(meshIndex))
240     Возвращает dnac::ConstArrayView<std::uint32_t>{bsTargetVertexIndices[meshIndex][blendShapeTargetIndex]}
243 Возвращает {}
```

<a id="sym-54969"></a>

## __anon5d9fffd80111::RotateCommandTest::SetUp

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRotateCommand.cpp, строка 260 · function

```
void __anon5d9fffd80111::RotateCommandTest::SetUp()
```

AST · строки 260–307

```
261 Объявляет — RotatableDNAReader fixtures;
262 Записывает в output значение dnac::makeScoped<dnac::DNACalibDNAReader>(&fixtures)
263 Записывает в degrees значение {0.0f, 0.0f, 94.0f}
264 Записывает в origin значение {10.0f, 0.0f, 0.0f}
266 Объявляет — float jtxs[] = {7.63512f, 2.5f};
267 Объявляет — float jtys[] = {-9.18735f, 4.5f};
268 Объявляет — float jtzs[] = {4.0f, 8.0f};
269 Вызывает expectedNeutralJointTranslationXs.assign(jtxs, jtxs + 2ul)
270 Вызывает expectedNeutralJointTranslationYs.assign(jtys, jtys + 2ul)
271 Вызывает expectedNeutralJointTranslationZs.assign(jtzs, jtzs + 2ul)
273 Объявляет — float jrxs[] = {1.0f, 2.5f};
274 Объявляет — float jrys[] = {3.0f, 4.5f};
275 Объявляет — float jrzs[] = {98.0f, 8.0f};
276 Вызывает expectedNeutralJointRotationXs.assign(jrxs, jrxs + 2ul)
277 Вызывает expectedNeutralJointRotationYs.assign(jrys, jrys + 2ul)
278 Вызывает expectedNeutralJointRotationZs.assign(jrzs, jrzs + 2ul)
280 Объявляет — float vxs[] = {9.42097f, 7.86536f, 6.0656f, 6.98633f, 5.57023f};
281 Объявляет — float vys[] = {-6.05514f, 1.85561f, 13.2578f, -14.2449f, -8.3293f};
282 Объявляет — float vzs[] = {11.0f, -5.5f, 22.0f, 3.0f, 6.1f};
283 Вызывает expectedVertexPositionXs.assign(vxs, vxs + 5ul)
284 Вызывает expectedVertexPositionYs.assign(vys, vys + 5ul)
285 Вызывает expectedVertexPositionZs.assign(vzs, vzs + 5ul)
287 Объявляет — float dxs0[] = {8.632681f, 8.632681f, 8.632681f, 8.632681f, 8.632681f};
288 Объявляет — float dys0[] = {-9.11759f, -9.11759f, -9.11759f, -9.11759f, -9.11759f};
289 Объявляет — float dzs0[] = {3.0f, 3.0f, 3.0f, 3.0f, 3.0f};
290 Вызывает expectedDelta0Xs.assign(dxs0, dxs0 + 5ul)
291 Вызывает expectedDelta0Ys.assign(dys0, dys0 + 5ul)
292 Вызывает expectedDelta0Zs.assign(dzs0, dzs0 + 5ul)
294 Объявляет — float dxs1[] = {5.430718f, 5.430718f, 5.430718f, 5.430718f, 5.430718f};
295 Объявляет — float dys1[] = {-6.334167f, -6.334167f, -6.334167f, -6.334167f, -6.334167f};
296 Объявляет — float dzs1[] = {6.0f, 6.0f, 6.0f, 6.0f, 6.0f};
297 Вызывает expectedDelta1Xs.assign(dxs1, dxs1 + 5ul)
298 Вызывает expectedDelta1Ys.assign(dys1, dys1 + 5ul)
299 Вызывает expectedDelta1Zs.assign(dzs1, dzs1 + 5ul)
301 Объявляет — float dxs2[] = {2.228757f, 2.228757f, 2.228757f, 2.228757f, 2.228757f};
302 Объявляет — float dys2[] = {-3.550745f, -3.550745f, -3.550745f, -3.550745f, -3.550745f};
303 Объявляет — float dzs2[] = {9.0f, 9.0f, 9.0f, 9.0f, 9.0f};
304 Вызывает expectedDelta2Xs.assign(dxs2, dxs2 + 5ul)
305 Вызывает expectedDelta2Ys.assign(dys2, dys2 + 5ul)
306 Вызывает expectedDelta2Zs.assign(dzs2, dzs2 + 5ul)
```

<a id="sym-54970"></a>

## __anon5d9fffd80111::RotateCommandTest::TearDown

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRotateCommand.cpp, строка 309 · function

```
void __anon5d9fffd80111::RotateCommandTest::TearDown()
```

AST · строки 309–310

```
309 Пустое тело функции.
```

<a id="sym-54971"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestRotateCommand.cpp, строка 340 · function

```
TEST_F(RotateCommandTest,AlongZAxis)
```

AST · строки 340–392

```
341 Объявляет — dnac::RotateCommand cmd(degrees, origin);
342 Вызывает cmd.run(output.get())
344 Вызывает ASSERT_ELEMENTS_NEAR(output->getNeutralJointTranslationXs(), expectedNeutralJointTranslationXs, expectedNeutralJointTranslationXs.size(), 0.0001)
348 Вызывает ASSERT_ELEMENTS_NEAR(output->getNeutralJointTranslationYs(), expectedNeutralJointTranslationYs, expectedNeutralJointTranslationYs.size(), 0.0001)
352 Вызывает ASSERT_ELEMENTS_NEAR(output->getNeutralJointTranslationZs(), expectedNeutralJointTranslationZs, expectedNeutralJointTranslationZs.size(), 0.0001)
357 Вызывает ASSERT_ELEMENTS_NEAR(output->getNeutralJointRotationXs(), expectedNeutralJointRotationXs, expectedNeutralJointRotationXs.size(), 0.0001)
361 Вызывает ASSERT_ELEMENTS_NEAR(output->getNeutralJointRotationYs(), expectedNeutralJointRotationYs, expectedNeutralJointRotationYs.size(), 0.0001)
365 Вызывает ASSERT_ELEMENTS_NEAR(output->getNeutralJointRotationZs(), expectedNeutralJointRotationZs, expectedNeutralJointRotationZs.size(), 0.0001)
370 Вызывает ASSERT_ELEMENTS_NEAR(output->getVertexPositionXs(0), expectedVertexPositionXs, expectedVertexPositionXs.size(), 0.0001)
371 Вызывает ASSERT_ELEMENTS_NEAR(output->getVertexPositionYs(0), expectedVertexPositionYs, expectedVertexPositionYs.size(), 0.0001)
372 Вызывает ASSERT_ELEMENTS_NEAR(output->getVertexPositionZs(0), expectedVertexPositionZs, expectedVertexPositionZs.size(), 0.0001)
374 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaXs(0, 0).size(), expectedDelta0Xs.size())
375 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaYs(0, 0).size(), expectedDelta0Ys.size())
376 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaZs(0, 0).size(), expectedDelta0Zs.size())
377 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaXs(0, 0), expectedDelta0Xs, expectedDelta0Xs.size(), 0.0001)
378 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaYs(0, 0), expectedDelta0Ys, expectedDelta0Ys.size(), 0.0001)
379 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaZs(0, 0), expectedDelta0Zs, expectedDelta0Zs.size(), 0.0001)
380 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaXs(0, 1).size(), expectedDelta1Xs.size())
381 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaYs(0, 1).size(), expectedDelta1Ys.size())
382 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaZs(0, 1).size(), expectedDelta1Zs.size())
383 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaXs(0, 1), expectedDelta1Xs, expectedDelta1Xs.size(), 0.0001)
384 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaYs(0, 1), expectedDelta1Ys, expectedDelta1Ys.size(), 0.0001)
385 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaZs(0, 1), expectedDelta1Zs, expectedDelta1Zs.size(), 0.0001)
386 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaXs(0, 2).size(), expectedDelta2Xs.size())
387 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaYs(0, 2).size(), expectedDelta2Ys.size())
388 Вызывает ASSERT_EQ(output->getBlendShapeTargetDeltaZs(0, 2).size(), expectedDelta2Zs.size())
389 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaXs(0, 2), expectedDelta2Xs, expectedDelta2Xs.size(), 0.0001)
390 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaYs(0, 2), expectedDelta2Ys, expectedDelta2Ys.size(), 0.0001)
391 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaZs(0, 2), expectedDelta2Zs, expectedDelta2Zs.size(), 0.0001)
```

<a id="sym-54972"></a>

## __anon6ea2e1f10111::ScalableDNAReader::ScalableDNAReader

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestScaleCommand.cpp, строка 17 · function

```
__anon6ea2e1f10111::ScalableDNAReader::ScalableDNAReader(dnac::MemoryResource * memRes=nullptr)
```

AST · строки 17–54

```
17 Инициализирует — : neutralJointTranslations{memRes}, jointGroupInputIndices{memRes}, jointGroupOutputIndices{memRes}, jointGroupValues{memRes}, vertexPositions{memRes}, blendShapeTargetDeltas{memRes}
25 Записывает в jointGroupCount значение 1u
26 Записывает в jointHierarchy значение {0, 0}
27 Объявляет — float jxs[] = {1.0f, 2.5f};
28 Объявляет — float jys[] = {3.0f, 4.5f};
29 Объявляет — float jzs[] = {4.0f, 8.0f};
30 Вызывает neutralJointTranslations.xs.assign(jxs, jxs + 2ul)
31 Вызывает neutralJointTranslations.ys.assign(jys, jys + 2ul)
32 Вызывает neutralJointTranslations.zs.assign(jzs, jzs + 2ul)
34 Объявляет — std::uint16_t inputIndices[] = {0, 1, 2};
35 Объявляет — std::uint16_t outputIndices[] = {0, 1, 3, 9};
36 Объявляет — float values[] = {0.5f, 0.2f, 0.3f, 0.25f, 0.4f, 0.15f, 0.1f, 0.1f, 0.9f, 0.1f, 0.75f, 1.0f};
37 Вызывает jointGroupInputIndices.assign(inputIndices, inputIndices + 3ul)
38 Вызывает jointGroupOutputIndices.assign(outputIndices, outputIndices + 4ul)
39 Вызывает jointGroupValues.assign(values, values + 12ul)
41 Объявляет — float vxs[] = {4.0f, 12.0f, 23.5f, -4.0f, 2.0f};
42 Объявляет — float vys[] = {1.0f, 2.0f, 3.0f, 4.0f, 5.0f};
43 Объявляет — float vzs[] = {11.0f, -5.5f, 22.0f, 3.0f, 6.1f};
44 Вызывает vertexPositions.xs.assign(vxs, vxs + 5ul)
45 Вызывает vertexPositions.ys.assign(vys, vys + 5ul)
46 Вызывает vertexPositions.zs.assign(vzs, vzs + 5ul)
48 Объявляет — float bxs[] = {4.0f, 12.0f, 23.5f, -4.0f, 2.0f};
49 Объявляет — float bys[] = {1.0f, 2.0f, 3.0f, 4.0f, 5.0f};
50 Объявляет — float bzs[] = {11.0f, -5.5f, 22.0f, 3.0f, 6.1f};
51 Вызывает blendShapeTargetDeltas.xs.assign(bxs, bxs + 5ul)
52 Вызывает blendShapeTargetDeltas.ys.assign(bys, bys + 5ul)
53 Вызывает blendShapeTargetDeltas.zs.assign(bzs, bzs + 5ul)
```

<a id="sym-54973"></a>

## __anon6ea2e1f10111::ScalableDNAReader::getJointParentIndex

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestScaleCommand.cpp, строка 56 · function

```
std::uint16_t __anon6ea2e1f10111::ScalableDNAReader::getJointParentIndex(std::uint16_t index) const
```

Возвращает результат индексирования jointHierarchy значением index. Проверка допустимости индекса внутри оператора [] зависит от типа jointHierarchy.

AST · строки 56–58

```
57 Возвращает jointHierarchy[index]
```

<a id="sym-54974"></a>

## __anon6ea2e1f10111::ScalableDNAReader::getJointCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestScaleCommand.cpp, строка 60 · function

```
std::uint16_t __anon6ea2e1f10111::ScalableDNAReader::getJointCount() const
```

AST · строки 60–62

```
61 Возвращает static_cast<std::uint16_t>(jointHierarchy.size())
```

<a id="sym-54975"></a>

## __anon6ea2e1f10111::ScalableDNAReader::getJointName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestScaleCommand.cpp, строка 64 · function

```
dnac::StringView __anon6ea2e1f10111::ScalableDNAReader::getJointName(std::uint16_t) const
```

AST · строки 64–66

```
65 Возвращает dnac::StringView{"A", 1ul}
```

<a id="sym-54976"></a>

## __anon6ea2e1f10111::ScalableDNAReader::getMeshCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestScaleCommand.cpp, строка 68 · function

```
std::uint16_t __anon6ea2e1f10111::ScalableDNAReader::getMeshCount() const
```

AST · строки 68–70

```
69 Возвращает 1
```

<a id="sym-54977"></a>

## __anon6ea2e1f10111::ScalableDNAReader::getMeshName

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestScaleCommand.cpp, строка 72 · function

```
dnac::StringView __anon6ea2e1f10111::ScalableDNAReader::getMeshName(std::uint16_t) const
```

AST · строки 72–74

```
73 Возвращает dnac::StringView{"M", 1ul}
```

<a id="sym-54978"></a>

## __anon6ea2e1f10111::ScalableDNAReader::getNeutralJointTranslation

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestScaleCommand.cpp, строка 76 · function

```
dnac::Vector3 __anon6ea2e1f10111::ScalableDNAReader::getNeutralJointTranslation(std::uint16_t index) const
```

AST · строки 76–80

```
77 Возвращает dnac::Vector3{neutralJointTranslations.xs[index], neutralJointTranslations.ys[index], neutralJointTranslations.zs[index]}
```

<a id="sym-54979"></a>

## __anon6ea2e1f10111::ScalableDNAReader::getNeutralJointTranslationXs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestScaleCommand.cpp, строка 82 · function

```
dnac::ConstArrayView<float> __anon6ea2e1f10111::ScalableDNAReader::getNeutralJointTranslationXs() const
```

AST · строки 82–84

```
83 Возвращает dnac::ConstArrayView<float>{neutralJointTranslations.xs}
```

<a id="sym-54980"></a>

## __anon6ea2e1f10111::ScalableDNAReader::getNeutralJointTranslationYs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestScaleCommand.cpp, строка 86 · function

```
dnac::ConstArrayView<float> __anon6ea2e1f10111::ScalableDNAReader::getNeutralJointTranslationYs() const
```

AST · строки 86–88

```
87 Возвращает dnac::ConstArrayView<float>{neutralJointTranslations.ys}
```

<a id="sym-54981"></a>

## __anon6ea2e1f10111::ScalableDNAReader::getNeutralJointTranslationZs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestScaleCommand.cpp, строка 90 · function

```
dnac::ConstArrayView<float> __anon6ea2e1f10111::ScalableDNAReader::getNeutralJointTranslationZs() const
```

AST · строки 90–92

```
91 Возвращает dnac::ConstArrayView<float>{neutralJointTranslations.zs}
```

<a id="sym-54982"></a>

## __anon6ea2e1f10111::ScalableDNAReader::getJointGroupCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestScaleCommand.cpp, строка 94 · function

```
std::uint16_t __anon6ea2e1f10111::ScalableDNAReader::getJointGroupCount() const
```

AST · строки 94–96

```
95 Возвращает jointGroupCount
```

<a id="sym-54983"></a>

## __anon6ea2e1f10111::ScalableDNAReader::getJointGroupInputIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestScaleCommand.cpp, строка 98 · function

```
dnac::ConstArrayView<std::uint16_t> __anon6ea2e1f10111::ScalableDNAReader::getJointGroupInputIndices(std::uint16_t) const
```

AST · строки 98–100

```
99 Возвращает dnac::ConstArrayView<std::uint16_t>{jointGroupInputIndices}
```

<a id="sym-54984"></a>

## __anon6ea2e1f10111::ScalableDNAReader::getJointGroupOutputIndices

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestScaleCommand.cpp, строка 102 · function

```
dnac::ConstArrayView<std::uint16_t> __anon6ea2e1f10111::ScalableDNAReader::getJointGroupOutputIndices(std::uint16_t) const
```

AST · строки 102–104

```
103 Возвращает dnac::ConstArrayView<std::uint16_t>{jointGroupOutputIndices}
```

<a id="sym-54985"></a>

## __anon6ea2e1f10111::ScalableDNAReader::getJointGroupValues

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestScaleCommand.cpp, строка 106 · function

```
dnac::ConstArrayView<float> __anon6ea2e1f10111::ScalableDNAReader::getJointGroupValues(std::uint16_t) const
```

AST · строки 106–108

```
107 Возвращает dnac::ConstArrayView<float>{jointGroupValues}
```

<a id="sym-54986"></a>

## __anon6ea2e1f10111::ScalableDNAReader::getVertexPositionCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestScaleCommand.cpp, строка 110 · function

```
std::uint32_t __anon6ea2e1f10111::ScalableDNAReader::getVertexPositionCount(std::uint16_t) const
```

AST · строки 110–112

```
111 Возвращает static_cast<std::uint32_t>(vertexPositions.size())
```

<a id="sym-54987"></a>

## __anon6ea2e1f10111::ScalableDNAReader::getVertexPosition

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestScaleCommand.cpp, строка 114 · function

```
dnac::Vector3 __anon6ea2e1f10111::ScalableDNAReader::getVertexPosition(std::uint16_t,std::uint32_t vertexIndex) const
```

AST · строки 114–116

```
115 Возвращает dnac::Vector3{vertexPositions.xs[vertexIndex], vertexPositions.ys[vertexIndex], vertexPositions.zs[vertexIndex]}
```

<a id="sym-54988"></a>

## __anon6ea2e1f10111::ScalableDNAReader::getVertexPositionXs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestScaleCommand.cpp, строка 118 · function

```
dnac::ConstArrayView<float> __anon6ea2e1f10111::ScalableDNAReader::getVertexPositionXs(std::uint16_t) const
```

AST · строки 118–120

```
119 Возвращает dnac::ConstArrayView<float>{vertexPositions.xs}
```

<a id="sym-54989"></a>

## __anon6ea2e1f10111::ScalableDNAReader::getVertexPositionYs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestScaleCommand.cpp, строка 122 · function

```
dnac::ConstArrayView<float> __anon6ea2e1f10111::ScalableDNAReader::getVertexPositionYs(std::uint16_t) const
```

AST · строки 122–124

```
123 Возвращает dnac::ConstArrayView<float>{vertexPositions.ys}
```

<a id="sym-54990"></a>

## __anon6ea2e1f10111::ScalableDNAReader::getVertexPositionZs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestScaleCommand.cpp, строка 126 · function

```
dnac::ConstArrayView<float> __anon6ea2e1f10111::ScalableDNAReader::getVertexPositionZs(std::uint16_t) const
```

AST · строки 126–128

```
127 Возвращает dnac::ConstArrayView<float>{vertexPositions.zs}
```

<a id="sym-54991"></a>

## __anon6ea2e1f10111::ScalableDNAReader::getBlendShapeTargetCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestScaleCommand.cpp, строка 130 · function

```
std::uint16_t __anon6ea2e1f10111::ScalableDNAReader::getBlendShapeTargetCount(std::uint16_t) const
```

AST · строки 130–132

```
131 Возвращает 1u
```

<a id="sym-54992"></a>

## __anon6ea2e1f10111::ScalableDNAReader::getBlendShapeTargetDeltaCount

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestScaleCommand.cpp, строка 134 · function

```
std::uint32_t __anon6ea2e1f10111::ScalableDNAReader::getBlendShapeTargetDeltaCount(std::uint16_t,std::uint16_t) const
```

AST · строки 134–136

```
135 Возвращает static_cast<std::uint32_t>(blendShapeTargetDeltas.size())
```

<a id="sym-54993"></a>

## __anon6ea2e1f10111::ScalableDNAReader::getBlendShapeTargetDelta

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestScaleCommand.cpp, строка 138 · function

```
dnac::Vector3 __anon6ea2e1f10111::ScalableDNAReader::getBlendShapeTargetDelta(std::uint16_t,std::uint16_t,std::uint32_t deltaIndex) const
```

AST · строки 138–144

```
141 Возвращает dnac::Vector3{blendShapeTargetDeltas.xs[deltaIndex], blendShapeTargetDeltas.ys[deltaIndex], blendShapeTargetDeltas.zs[deltaIndex]}
```

<a id="sym-54994"></a>

## __anon6ea2e1f10111::ScalableDNAReader::getBlendShapeTargetDeltaXs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestScaleCommand.cpp, строка 146 · function

```
dnac::ConstArrayView<float> __anon6ea2e1f10111::ScalableDNAReader::getBlendShapeTargetDeltaXs(std::uint16_t,std::uint16_t) const
```

AST · строки 146–148

```
147 Возвращает dnac::ConstArrayView<float>{blendShapeTargetDeltas.xs}
```

<a id="sym-54995"></a>

## __anon6ea2e1f10111::ScalableDNAReader::getBlendShapeTargetDeltaYs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestScaleCommand.cpp, строка 150 · function

```
dnac::ConstArrayView<float> __anon6ea2e1f10111::ScalableDNAReader::getBlendShapeTargetDeltaYs(std::uint16_t,std::uint16_t) const
```

AST · строки 150–152

```
151 Возвращает dnac::ConstArrayView<float>{blendShapeTargetDeltas.ys}
```

<a id="sym-54996"></a>

## __anon6ea2e1f10111::ScalableDNAReader::getBlendShapeTargetDeltaZs

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestScaleCommand.cpp, строка 154 · function

```
dnac::ConstArrayView<float> __anon6ea2e1f10111::ScalableDNAReader::getBlendShapeTargetDeltaZs(std::uint16_t,std::uint16_t) const
```

AST · строки 154–156

```
155 Возвращает dnac::ConstArrayView<float>{blendShapeTargetDeltas.zs}
```

<a id="sym-54997"></a>

## __anon6ea2e1f10111::ScaleCommandTest::SetUp

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestScaleCommand.cpp, строка 173 · function

```
void __anon6ea2e1f10111::ScaleCommandTest::SetUp()
```

AST · строки 173–202

```
174 Объявляет — ScalableDNAReader fixtures;
175 Записывает в output значение dnac::makeScoped<dnac::DNACalibDNAReader>(&fixtures)
176 Записывает в scale значение 2.0f
177 Записывает в origin значение {0.0f, 3.0f, 0.0f}
179 Объявляет — float jxs[] = {2.0f, 5.0f};
180 Объявляет — float jys[] = {3.0f, 9.0f};
181 Объявляет — float jzs[] = {8.0f, 16.0f};
182 Вызывает expectedNeutralJointTranslationXs.assign(jxs, jxs + 2ul)
183 Вызывает expectedNeutralJointTranslationYs.assign(jys, jys + 2ul)
184 Вызывает expectedNeutralJointTranslationZs.assign(jzs, jzs + 2ul)
186 Объявляет — float values[] = {1.0f, 0.4f, 0.6f, 0.5f, 0.8f, 0.3f, 0.1f, 0.1f, 0.9f, 0.2f, 1.5f, 2.0f};
187 Вызывает expectedJointGroupValues.assign(values, values + 12ul)
189 Объявляет — float vxs[] = {8.0f, 24.0f, 47.0f, -8.0f, 4.0f};
190 Объявляет — float vys[] = {-1.0f, 1.0f, 3.0f, 5.0f, 7.0f};
191 Объявляет — float vzs[] = {22.0f, -11.0f, 44.0f, 6.0f, 12.2f};
192 Вызывает expectedVertexPositionXs.assign(vxs, vxs + 5ul)
193 Вызывает expectedVertexPositionYs.assign(vys, vys + 5ul)
194 Вызывает expectedVertexPositionZs.assign(vzs, vzs + 5ul)
196 Объявляет — float bxs[] = {8.0f, 24.0f, 47.0f, -8.0f, 4.0f};
197 Объявляет — float bys[] = {2.0f, 4.0f, 6.0f, 8.0f, 10.0f};
198 Объявляет — float bzs[] = {22.0f, -11.0f, 44.0f, 6.0f, 12.2f};
199 Вызывает expectedBlendShapeTargetDeltaXs.assign(bxs, bxs + 5ul)
200 Вызывает expectedBlendShapeTargetDeltaYs.assign(bys, bys + 5ul)
201 Вызывает expectedBlendShapeTargetDeltaZs.assign(bzs, bzs + 5ul)
```

<a id="sym-54998"></a>

## __anon6ea2e1f10111::ScaleCommandTest::TearDown

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestScaleCommand.cpp, строка 204 · function

```
void __anon6ea2e1f10111::ScaleCommandTest::TearDown()
```

AST · строки 204–205

```
204 Пустое тело функции.
```

<a id="sym-54999"></a>

## TEST_F

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestScaleCommand.cpp, строка 227 · function

```
TEST_F(ScaleCommandTest,DoubleUpWithNonZeroOrigin)
```

AST · строки 227–262

```
228 Объявляет — dnac::ScaleCommand setCmd(scale, origin);
229 Вызывает setCmd.run(output.get())
231 Вызывает ASSERT_ELEMENTS_NEAR(output->getNeutralJointTranslationXs(), expectedNeutralJointTranslationXs, expectedNeutralJointTranslationXs.size(), 0.0001)
235 Вызывает ASSERT_ELEMENTS_NEAR(output->getNeutralJointTranslationYs(), expectedNeutralJointTranslationYs, expectedNeutralJointTranslationYs.size(), 0.0001)
239 Вызывает ASSERT_ELEMENTS_NEAR(output->getNeutralJointTranslationZs(), expectedNeutralJointTranslationZs, expectedNeutralJointTranslationZs.size(), 0.0001)
244 Вызывает ASSERT_ELEMENTS_NEAR(output->getJointGroupValues(0), expectedJointGroupValues, expectedJointGroupValues.size(), 0.0001)
246 Вызывает ASSERT_ELEMENTS_NEAR(output->getVertexPositionXs(0), expectedVertexPositionXs, expectedVertexPositionXs.size(), 0.0001)
247 Вызывает ASSERT_ELEMENTS_NEAR(output->getVertexPositionYs(0), expectedVertexPositionYs, expectedVertexPositionYs.size(), 0.0001)
248 Вызывает ASSERT_ELEMENTS_NEAR(output->getVertexPositionZs(0), expectedVertexPositionZs, expectedVertexPositionZs.size(), 0.0001)
250 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaXs(0, 0), expectedBlendShapeTargetDeltaXs, expectedBlendShapeTargetDeltaXs.size(), 0.0001)
254 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaYs(0, 0), expectedBlendShapeTargetDeltaYs, expectedBlendShapeTargetDeltaYs.size(), 0.0001)
258 Вызывает ASSERT_ELEMENTS_NEAR(output->getBlendShapeTargetDeltaZs(0, 0), expectedBlendShapeTargetDeltaZs, expectedBlendShapeTargetDeltaZs.size(), 0.0001)
```

<a id="sym-55000"></a>

## __anon5ebae8ef0111::SetBlendShapeTargetDeltasDNAReader::SetBlendShapeTargetDeltasDNAReader

Plugins/Animation/DNACalib/Source/DNACalibLibTest/Private/dnactests/commands/TestSetBlendShapeTargetDeltasCommand.cpp, строка 17 · function

```
__anon5ebae8ef0111::SetBlendShapeTargetDeltasDNAReader::SetBlendShapeTargetDeltasDNAReader(dnac::MemoryResource * memRes=nullptr)
```

AST · строки 17–41

```
17 Инициализирует — : blendShapeNames{memRes}, meshNames{memRes}, bsChannelIndices{memRes}, bsTargetDeltas{memRes}, bsTargetVertexIndices{memRes}, vertexCounts{memRes}
25 Вызывает blendShapeNames.assign( {{"blendshape1", memRes}, {"blendshape2", memRes}, {"blendshape3", memRes}, {"blendshape4", memRes}})
27 Вызывает meshNames.assign({{"mesh1", memRes}, {"mesh2", memRes}})
29 Вызывает bsChannelIndices.assign({{0u, 1u, 2u}, {3u}})
31 Объявляет — const auto meshCount = SetBlendShapeTargetDeltasDNAReader::getMeshCount();
32 Вызывает bsTargetDeltas.resize(meshCount)
33 Вызывает bsTargetDeltas[0].resize(3u, dnac::RawVector3Vector{memRes})
34 Вызывает bsTargetDeltas[1].resize(1u, dnac::RawVector3Vector{memRes})
36 Вызывает bsTargetVertexIndices.resize(meshCount)
37 Вызывает bsTargetVertexIndices[0].resize(3u)
38 Вызывает bsTargetVertexIndices[1].resize(1u)
40 Записывает в vertexCounts значение {10u, 6u}
```

