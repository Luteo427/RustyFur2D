# Записи 2112001–2113000

[По модулям](README.md) · [Предыдущий том](symbols-2112.md) · [Следующий том](symbols-2114.md)

<a id="sym-2112001"></a>

## CheckPrim

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 622 · function

```
CheckPrim(self, prim)
```

AST · строки 622–645

```
623 Операция — from pxr import UsdSkel
624 Если not prim.HasAPI(UsdSkel.BindingAPI)
625   Записывает в primProperties значение prim.GetPropertyNames()
626   Цикл — for skelProperty in self._skelBindingAPIProps
627     Если skelProperty in primProperties
628       Вызывает self._AddFailedCheck("Found a UsdSkelBinding property " \ "(%s) , but no SkelBindingAPI applied on the prim " \ "<%s>." %(skelProperty, prim.GetPath()))
631       Завершает вызов без значения
632 Иначе
636   Если prim.GetTypeName() == UsdSkel.Tokens.SkelRoot
637     Завершает вызов без значения
638   Записывает в parentPrim значение prim.GetParent()
639   Цикл с условием — while not parentPrim.IsPseudoRoot()
640     Если parentPrim.GetTypeName() == UsdSkel.Tokens.SkelRoot
641       Завершает вызов без значения
642     Записывает в parentPrim значение parentPrim.GetParent()
643   Вызывает self._AddFailedCheck("UsdSkelBindingAPI applied on a prim, which " \ "is not of type SkelRoot or is not rooted at a prim of " \ "type SkelRoot, as required by the UsdSkel schema.")
```

<a id="sym-2112002"></a>

## GetDescription

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 649 · function

```
GetDescription()
```

AST · строки 649–651

```
650 Возвращает "Shader prim's input types must be conforming to their " \ "appropriate Sdf types in the respective sdr shader."
```

<a id="sym-2112003"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 653 · function

```
__init__(self, verbose, consumerLevelChecks, assetLevelChecks)
```

AST · строки 653–656

```
654 Вызывает super(ShaderPropertyTypeConformanceChecker, self).__init__(verbose, consumerLevelChecks, assetLevelChecks)
```

<a id="sym-2112004"></a>

## _FillSdrNameToTypeMap

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 658 · function

```
_FillSdrNameToTypeMap(self, shadeNode, mapping)
```

AST · строки 658–662

```
659 Цикл — for inputName in shadeNode.GetShaderInputNames()
660   Записывает в prop значение shadeNode.GetShaderInput(inputName)
661   Записывает в propName значение prop.GetName()
662   Записывает в mapping[propName] значение prop.GetTypeAsSdfType().GetSdfType()
```

<a id="sym-2112005"></a>

## CheckPrim

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 666 · function

```
CheckPrim(self, prim)
```

AST · строки 666–728

```
667 Операция — from pxr import Sdr, UsdShade
669 Если not prim.IsA(UsdShade.Shader)
670   Завершает вызов без значения
672 Записывает в shader значение UsdShade.Shader(prim)
673 Если not shader
675   Завершает вызов без значения
677 Вызывает self._Msg("Checking shader <%s>." % prim.GetPath())
681 Записывает в sdrNameToTypeMapping значение {}
682 Записывает в sdrShaderNode значение None
683 Записывает в inputs значение []
684 Записывает в expectedImplSources значение [UsdShade.Tokens.id, UsdShade.Tokens.sourceAsset, UsdShade.Tokens.sourceCode]
687 Записывает в implSource значение shader.GetImplementationSource()
688 Если implSource in expectedImplSources
689   Записывает в sourceTypes значение shader.GetSourceTypes()
690   Записывает в hasNoSources значение not len(sourceTypes)
691   Если hasNoSources and implSource == UsdShade.Tokens.id
692     Записывает в shaderId значение shader.GetShaderId( )
693     Если not shaderId
694       Завершает вызов без значения
695     Обновляет sdrShaderNode операцией = \ с Sdr.Registry().GetShaderNodeByIdentifier(shaderId)
697   Иначе, если hasNoSources
698     Вызывает self._AddFailedCheck("Shader <%s> has no sourceType. " % (prim.GetPath()))
700     Завершает вызов без значения
701   Иначе
704     Обновляет sdrShaderNode операцией = \ с shader.GetShaderNodeForSourceType(sourceTypes[0])
706 Иначе
707   Вызывает self._AddFailedCheck("Shader <%s> has invalid implementation " "source '%s'." % (prim.GetPath(), implSource))
709   Завершает вызов без значения
711 Если not sdrShaderNode
712   Вызывает self._AddFailedCheck("Shader <%s> has invalid shader node. " % (prim.GetPath()))
714   Завершает вызов без значения
716 Вызывает self._FillSdrNameToTypeMap(sdrShaderNode, sdrNameToTypeMapping)
719 Записывает в inputs значение shader.GetInputs()
720 Цикл — for input in inputs
721   Записывает в inputName значение input.GetBaseName()
722   Записывает в schemaSdfType значение input.GetTypeName()
723   Если inputName in sdrNameToTypeMapping
724     Записывает в sdrSdfType значение sdrNameToTypeMapping[inputName]
725     Если not (sdrSdfType == schemaSdfType)
726       Вызывает self._AddFailedCheck("Incorrect type for %s. Expected '%s'" "; got '%s'." % (input.GetAttr().GetPath(), sdrSdfType, schemaSdfType))
```

<a id="sym-2112006"></a>

## GetDescription

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 732 · function

```
GetDescription()
```

AST · строки 732–735

```
733 Возвращает "If the root layer is a package, then the composed stage "\ "should not contain references to files outside the package. "\ "In other words, the package should be entirely self-contained."
```

<a id="sym-2112007"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 737 · function

```
__init__(self, verbose, consumerLevelChecks, assetLevelChecks)
```

AST · строки 737–739

```
738 Вызывает super(ARKitPackageEncapsulationChecker, self).\ __init__(verbose, consumerLevelChecks, assetLevelChecks)
```

<a id="sym-2112008"></a>

## CheckDependencies

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 741 · function

```
CheckDependencies(self, usdStage, layerDeps, assetDeps)
```

AST · строки 741–763

```
742 Записывает в rootLayer значение usdStage.GetRootLayer()
743 Если not _IsPackageOrPackagedLayer(rootLayer)
744   Завершает вызов без значения
746 Записывает в packagePath значение usdStage.GetRootLayer().realPath
747 Если packagePath
748   Если Ar.IsPackageRelativePath(packagePath)
749     Записывает в packagePath значение Ar.SplitPackageRelativePathOuter( packagePath)[0]
751   Цикл — for layer in layerDeps: # In-memory layers like session layers (which we must skip when # doing this check) won't have a real path.
754     Если layer.realPath
755       Если not layer.realPath.startswith(packagePath)
756         Вызывает self._AddFailedCheck("Found loaded layer '%s' that " "does not belong to the package '%s'." % (layer.identifier, packagePath))
759   Цикл — for asset in assetDeps
760     Если not asset.startswith(packagePath)
761       Вызывает self._AddFailedCheck("Found asset reference '%s' that " "does not belong to the package '%s'." % (asset, packagePath))
```

<a id="sym-2112009"></a>

## GetDescription

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 770 · function

```
GetDescription()
```

AST · строки 770–772

```
771 Возвращает "All included layers that participate in composition should"\ " have one of the core supported file formats."
```

<a id="sym-2112010"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 774 · function

```
__init__(self, verbose, consumerLevelChecks, assetLevelChecks)
```

AST · строки 774–778

```
776 Вызывает super(ARKitLayerChecker, self).__init__(verbose, consumerLevelChecks, assetLevelChecks)
```

<a id="sym-2112011"></a>

## CheckLayer

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 780 · function

```
CheckLayer(self, layer)
```

AST · строки 780–787

```
781 Вызывает self._Msg("Checking layer <%s>." % layer.identifier)
783 Записывает в formatId значение layer.GetFileFormat().formatId
784 Если not formatId in \ ARKitLayerChecker._allowedLayerFormatIds
786   Вызывает self._AddFailedCheck("Layer '%s' has unsupported formatId " "'%s'." % (layer.identifier, formatId))
```

<a id="sym-2112012"></a>

## GetDescription

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 802 · function

```
GetDescription()
```

AST · строки 802–804

```
803 Возвращает "UsdGeomPointInstancers and custom schemas not provided by "\ "core USD are not allowed."
```

<a id="sym-2112013"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 806 · function

```
__init__(self, verbose, consumerLevelChecks, assetLevelChecks)
```

AST · строки 806–810

```
808 Вызывает super(ARKitPrimTypeChecker, self).__init__(verbose, consumerLevelChecks, assetLevelChecks)
```

<a id="sym-2112014"></a>

## CheckPrim

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 812 · function

```
CheckPrim(self, prim)
```

AST · строки 812–819

```
813 Вызывает self._Msg("Checking prim <%s>." % prim.GetPath())
814 Если ( (prim.GetTypeName() not in ARKitPrimTypeChecker._allowedPrimTypeNames) and (not prim.GetTypeName().startswith("RealityKit")) )
818   Вызывает self._AddFailedCheck("Prim <%s> has unsupported type '%s'." % (prim.GetPath(), prim.GetTypeName()))
```

<a id="sym-2112015"></a>

## GetDescription

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 823 · function

```
GetDescription()
```

AST · строки 823–827

```
824 Возвращает "Shader nodes must have \"id\" as the implementationSource, " \ "with id values that begin with \"Usd*|ND_*\". Also, shader inputs "\ "with connections must each have a single, valid connection " \ "source."
```

<a id="sym-2112016"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 829 · function

```
__init__(self, verbose, consumerLevelChecks, assetLevelChecks)
```

AST · строки 829–831

```
830 Вызывает super(ARKitShaderChecker, self).__init__(verbose, consumerLevelChecks, assetLevelChecks)
```

<a id="sym-2112017"></a>

## CheckPrim

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 833 · function

```
CheckPrim(self, prim)
```

AST · строки 833–885

```
834 Операция — from pxr import UsdShade
836 Если not prim.IsA(UsdShade.Shader)
837   Завершает вызов без значения
839 Записывает в shader значение UsdShade.Shader(prim)
840 Если not shader
842   Завершает вызов без значения
844 Вызывает self._Msg("Checking shader <%s>." % prim.GetPath())
846 Записывает в implSource значение shader.GetImplementationSource()
847 Если implSource != UsdShade.Tokens.id
848   Вызывает self._AddFailedCheck("Shader <%s> has non-id implementation " "source '%s'." % (prim.GetPath(), implSource))
851 Записывает в shaderId значение shader.GetShaderId()
852 Если not shaderId or \ not (shaderId in [NodeTypes.UsdPreviewSurface, NodeTypes.UsdUVTexture, NodeTypes.UsdTransform2d] or shaderId.startswith(NodeTypes.UsdPrimvarReader) or shaderId.startswith("ND_"))
858   Вызывает self._AddFailedCheck("Shader <%s> has unsupported info:id '%s'." % (prim.GetPath(), shaderId))
862 Записывает в shaderInputs значение shader.GetInputs()
863 Цикл — for shdInput in shaderInputs
864   Записывает в connections значение shdInput.GetAttr().GetConnections()
867   Если len(connections) > 0
868     Если len(connections) > 1
869       Вызывает self._AddFailedCheck("Shader input <%s> has %s connection " "sources, but only one is allowed." % (shdInput.GetAttr.GetPath(), len(connections)))
872     Записывает в connectedSource значение shdInput.GetConnectedSource()
873     Если connectedSource is None
874       Вызывает self._AddFailedCheck("Connection source <%s> for shader " "input <%s> is missing." % (connections[0], shdInput.GetAttr().GetPath()))
877     Иначе
879       Записывает в source значение connectedSource[0]
880       Если not source.GetPrim().IsA(UsdShade.Shader) and \ not source.GetPrim().IsA(UsdShade.Material)
882         Вызывает self._AddFailedCheck("Shader input <%s> has an invalid " "connection source prim of type '%s'." % (shdInput.GetAttr().GetPath(), source.GetPrim().GetTypeName()))
```

<a id="sym-2112018"></a>

## GetDescription

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 889 · function

```
GetDescription()
```

AST · строки 889–890

```
890 Возвращает "All material binding relationships must have valid targets."
```

<a id="sym-2112019"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 892 · function

```
__init__(self, verbose, consumerLevelChecks, assetLevelChecks)
```

AST · строки 892–895

```
893 Вызывает super(ARKitMaterialBindingChecker, self).__init__(verbose, consumerLevelChecks, assetLevelChecks)
```

<a id="sym-2112020"></a>

## CheckPrim

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 897 · function

```
CheckPrim(self, prim)
```

AST · строки 897–922

```
898 Операция — from pxr import UsdShade
899 Записывает в relationships значение prim.GetRelationships()
900 Записывает в bindingRels значение [rel for rel in relationships if rel.GetName().startswith(UsdShade.Tokens.materialBinding)]
903 Цикл — for bindingRel in bindingRels
904   Записывает в targets значение bindingRel.GetTargets()
905   Если len(targets) == 1
906     Записывает в directBinding значение UsdShade.MaterialBindingAPI.DirectBinding( bindingRel)
908     Если not directBinding.GetMaterial()
909       Вызывает self._AddFailedCheck("Direct material binding <%s> targets " "an invalid material <%s>." % (bindingRel.GetPath(), directBinding.GetMaterialPath()))
912   Иначе, если len(targets) == 2
913     Записывает в collBinding значение UsdShade.MaterialBindingAPI.CollectionBinding( bindingRel)
915     Если not collBinding.GetMaterial()
916       Вызывает self._AddFailedCheck("Collection-based material binding " "<%s> targets an invalid material <%s>." % (bindingRel.GetPath(), collBinding.GetMaterialPath()))
919     Если not collBinding.GetCollection()
920       Вызывает self._AddFailedCheck("Collection-based material binding " "<%s> targets an invalid collection <%s>." % (bindingRel.GetPath(), collBinding.GetCollectionPath()))
```

<a id="sym-2112021"></a>

## GetDescription

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 930 · function

```
GetDescription()
```

AST · строки 930–931

```
931 Возвращает "Only layer files and textures are allowed in a package."
```

<a id="sym-2112022"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 933 · function

```
__init__(self, verbose, consumerLevelChecks, assetLevelChecks)
```

AST · строки 933–936

```
934 Вызывает super(ARKitFileExtensionChecker, self).__init__(verbose, consumerLevelChecks, assetLevelChecks)
```

<a id="sym-2112023"></a>

## CheckZipFile

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 938 · function

```
CheckZipFile(self, zipFile, packagePath)
```

AST · строки 938–945

```
939 Записывает в fileNames значение zipFile.GetFileNames()
940 Цикл — for fileName in fileNames
941   Записывает в fileExt значение Ar.GetResolver().GetExtension(fileName)
942   Если fileExt not in ARKitFileExtensionChecker._allowedFileExtensions
943     Вызывает self._AddFailedCheck("File '%s' in package '%s' has an " "unknown or unsupported extension '%s'." % (fileName, packagePath, fileExt))
```

<a id="sym-2112024"></a>

## GetBaseRules

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 970 · function

```
GetBaseRules()
```

AST · строки 970–974

```
971 Возвращает [ByteAlignmentChecker, CompressionChecker, ShaderPropertyTypeConformanceChecker, MissingReferenceChecker, StageMetadataChecker, TextureChecker, PrimEncapsulationChecker, NormalMapTextureChecker, MaterialBindingAPIAppliedChecker, SkelBindingAPIAppliedChecker]
```

<a id="sym-2112025"></a>

## GetARKitRules

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 977 · function

```
GetARKitRules(skipARKitRootLayerCheck=False)
```

AST · строки 977–986

```
978 Записывает в arkitRules значение [ARKitLayerChecker, ARKitPrimTypeChecker, ARKitShaderChecker, ARKitMaterialBindingChecker, ARKitFileExtensionChecker, ARKitPackageEncapsulationChecker]
983 Если skipARKitRootLayerCheck
984   Вызывает warnings.warn("skipARKitRootLayerCheck is no longer supported. It will be removed in a future version", PendingDeprecationWarning)
986 Возвращает arkitRules
```

<a id="sym-2112026"></a>

## GetRules

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 989 · function

```
GetRules(arkit=False, skipARKitRootLayerCheck=False)
```

AST · строки 989–995

```
990 Записывает в allRules значение ComplianceChecker.GetBaseRules()
991 Если arkit
992   Записывает в arkitRules значение ComplianceChecker.GetARKitRules( skipARKitRootLayerCheck=skipARKitRootLayerCheck)
994   Обновляет allRules операцией += с arkitRules
995 Возвращает allRules
```

<a id="sym-2112027"></a>

## DumpAllRules

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 998 · function

```
DumpAllRules()
```

AST · строки 998–1006

```
999 Вызывает print('Base rules:')
1000 Цикл — for ruleNum, rule in enumerate(GetBaseRules())
1001   Вызывает print('[%s] %s' % (ruleNum + 1, rule.GetDescription()))
1002 Вызывает print('-' * 30)
1003 Вызывает print('ARKit rules: ')
1004 Цикл — for ruleNum, rule in enumerate(GetBaseRules())
1005   Вызывает print('[%s] %s' % (ruleNum + 1, rule.GetDescription()))
1006 Вызывает print('-' * 30)
```

<a id="sym-2112028"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 1008 · function

```
__init__(self, arkit=False, skipARKitRootLayerCheck=False, rootPackageOnly=False, skipVariants=False, verbose=False, assetLevelChecks=True)
```

AST · строки 1008–1022

```
1011 Записывает в self._rootPackageOnly значение rootPackageOnly
1012 Записывает в self._doVariants значение not skipVariants
1013 Записывает в self._verbose значение verbose
1014 Записывает в self._errors значение []
1015 Записывает в self._warnings значение []
1018 Записывает в self._checkedPackages значение set()
1021 Записывает в self._rules значение [Rule(self._verbose, arkit, assetLevelChecks) for Rule in ComplianceChecker.GetRules(arkit, skipARKitRootLayerCheck)]
```

<a id="sym-2112029"></a>

## _Msg

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 1024 · function

```
_Msg(self, msg)
```

AST · строки 1024–1026

```
1025 Если self._verbose
1026   Вызывает print(msg)
```

<a id="sym-2112030"></a>

## _AddError

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 1028 · function

```
_AddError(self, errMsg)
```

AST · строки 1028–1029

```
1029 Вызывает self._errors.append(errMsg)
```

<a id="sym-2112031"></a>

## _AddWarning

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 1031 · function

```
_AddWarning(self, errMsg)
```

AST · строки 1031–1032

```
1032 Вызывает self._warnings.append(errMsg)
```

<a id="sym-2112032"></a>

## GetErrors

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 1034 · function

```
GetErrors(self)
```

AST · строки 1034–1041

```
1035 Записывает в errors значение self._errors
1036 Цикл — for rule in self._rules
1037   Записывает в errs значение rule.GetErrors()
1038   Цикл — for err in errs
1039     Вызывает errors.append("Error checking rule '%s': %s" % (type(rule).__name__, err))
1041 Возвращает errors
```

<a id="sym-2112033"></a>

## GetWarnings

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 1043 · function

```
GetWarnings(self)
```

AST · строки 1043–1050

```
1044 Записывает в warnings значение self._warnings
1045 Цикл — for rule in self._rules
1046   Записывает в advisories значение rule.GetWarnings()
1047   Цикл — for ad in advisories
1048     Вызывает warnings.append("%s (may violate '%s')" % (ad, type(rule).__name__))
1050 Возвращает warnings
```

<a id="sym-2112034"></a>

## DumpRules

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 1052 · function

```
DumpRules(self)
```

AST · строки 1052–1057

```
1053 Вызывает print('Checking rules: ')
1054 Цикл — for rule in self._rules
1055   Вызывает print('-' * 30)
1056   Вызывает print('[%s]:\n %s' % (type(rule).__name__, rule.GetDescription()))
1057 Вызывает print('-' * 30)
```

<a id="sym-2112035"></a>

## GetFailedChecks

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 1059 · function

```
GetFailedChecks(self)
```

AST · строки 1059–1066

```
1060 Записывает в failedChecks значение []
1061 Цикл — for rule in self._rules
1062   Записывает в fcs значение rule.GetFailedChecks()
1063   Цикл — for fc in fcs
1064     Вызывает failedChecks.append("%s (fails '%s')" % (fc, type(rule).__name__))
1066 Возвращает failedChecks
```

<a id="sym-2112036"></a>

## CheckCompliance

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 1068 · function

```
CheckCompliance(self, inputFile)
```

AST · строки 1068–1136

```
1069 Операция — from pxr import Sdf, Usd, UsdUtils
1070 Если not Usd.Stage.IsSupportedFile(inputFile)
1071   Вызывает self._AddError("Cannot open file '%s' on a USD stage." % inputFile)
1072   Завершает вызов без значения
1075 Записывает в delegate значение UsdUtils.CoalescingDiagnosticDelegate()
1076 Операция — from pxr import Tf
1077 Защищённый блок — try: # It is possible Usd.Stage.Open will raise a TF_RUNTIME_ERROR # (example via usdAbc plugin) which should be appropriately handled.
1080   Записывает в usdStage значение Usd.Stage.Open(inputFile)
1081   Обработчик исключения — except Tf.ErrorException as e
1082     Вызывает self._AddError("Failed to open USD stage from file '%s': %s" % (inputFile, str(e)))
1084     Завершает вызов без значения
1086 Записывает в stageOpenDiagnostics значение delegate.TakeUncoalescedDiagnostics()
1088 Цикл — for rule in self._rules
1089   Вызывает rule.CheckStage(usdStage)
1090   Вызывает rule.CheckDiagnostics(stageOpenDiagnostics)
1092 В контексте — with Ar.ResolverContextBinder(usdStage.GetPathResolverContext()): # This recursively computes all of inputFiles's external # dependencies.
1095   Операция — from pxr import Tf
1096   Защищённый блок — try
1097     Обновляет (allLayers, allAssets, unresolvedPaths) операцией = \ с UsdUtils.ComputeAllDependencies(Sdf.AssetPath(inputFile))
1099     Обработчик исключения — except Tf.ErrorException as e
1100       Вызывает self._AddError( "Failed to compute dependencies for file '%s': %s" % (inputFile, str(e)))
1103       Завершает вызов без значения
1104   Цикл — for rule in self._rules
1105     Вызывает rule.CheckUnresolvedPaths(unresolvedPaths)
1106     Вызывает rule.CheckDependencies(usdStage, allLayers, allAssets)
1108   Если self._rootPackageOnly
1109     Записывает в rootLayer значение usdStage.GetRootLayer()
1110     Если rootLayer.GetFileFormat().IsPackage()
1111       Записывает в packagePath значение Ar.SplitPackageRelativePathInner( rootLayer.identifier)[0]
1113       Вызывает self._CheckPackage(packagePath)
1114     Иначе
1115       Вызывает self._AddError("Root layer of the USD stage (%s) doesn't belong to " "a package, but 'rootPackageOnly' is True!" % Usd.Describe(usdStage))
1118   Иначе
1120     Записывает в packages значение set()
1121     Цикл — for layer in allLayers
1122       Если _IsPackageOrPackagedLayer(layer)
1123         Записывает в packagePath значение Ar.SplitPackageRelativePathInner( layer.identifier)[0]
1125         Вызывает packages.add(packagePath)
1126       Вызывает self._CheckLayer(layer)
1127     Цикл — for package in packages
1128       Вызывает self._CheckPackage(package)
1131     Операция — from pxr import Usd
1133     Вызывает usdStage.SetEditTarget(usdStage.GetSessionLayer())
1134     Записывает в allPrimsIt значение iter(Usd.PrimRange.Stage(usdStage, Usd.TraverseInstanceProxies()))
1136     Вызывает self._TraverseRange(allPrimsIt, isStageRoot=True)
```

<a id="sym-2112037"></a>

## _CheckPackage

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 1138 · function

```
_CheckPackage(self, packagePath)
```

AST · строки 1138–1172

```
1139 Вызывает self._Msg("Checking package <%s>." % packagePath)
1144 Операция — from pxr import Sdf
1145 Записывает в pkgExt значение Ar.GetResolver().GetExtension(packagePath)
1146 Если pkgExt != "usdz"
1147   Вызывает self._AddError("Package at path %s has an invalid extension." % packagePath)
1149   Завершает вызов без значения
1152 Если Ar.IsPackageRelativePath(packagePath)
1153   Записывает в parentPackagePath значение Ar.SplitPackageRelativePathInner(packagePath)[0]
1154   Вызывает self._CheckPackage(parentPackagePath)
1157 Если packagePath in self._checkedPackages
1158   Завершает вызов без значения
1159 Вызывает self._checkedPackages.add(packagePath)
1161 Записывает в resolvedPath значение Ar.GetResolver().Resolve(packagePath)
1162 Если not resolvedPath
1163   Вызывает self._AddError("Failed to resolve package path '%s'." % packagePath)
1164   Завершает вызов без значения
1166 Записывает в zipFile значение Sdf.ZipFile.Open(resolvedPath)
1167 Если not zipFile
1168   Вызывает self._AddError("Could not open package at path '%s'." % resolvedPath)
1170   Завершает вызов без значения
1171 Цикл — for rule in self._rules
1172   Вызывает rule.CheckZipFile(zipFile, packagePath)
```

<a id="sym-2112038"></a>

## _CheckLayer

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 1174 · function

```
_CheckLayer(self, layer)
```

AST · строки 1174–1176

```
1175 Цикл — for rule in self._rules
1176   Вызывает rule.CheckLayer(layer)
```

<a id="sym-2112039"></a>

## _CheckPrim

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 1178 · function

```
_CheckPrim(self, prim)
```

AST · строки 1178–1180

```
1179 Цикл — for rule in self._rules
1180   Вызывает rule.CheckPrim(prim)
```

<a id="sym-2112040"></a>

## _TraverseRange

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 1182 · function

```
_TraverseRange(self, primRangeIt, isStageRoot)
```

AST · строки 1182–1200

```
1183 Записывает в primsWithVariants значение []
1184 Записывает в rootPrim значение primRangeIt.GetCurrentPrim()
1185 Цикл — for prim in primRangeIt: # Skip variant set check on the root prim if it is the stage'.
1187   Если not self._doVariants or (not isStageRoot and prim == rootPrim)
1188     Вызывает self._CheckPrim(prim)
1189     Переходит к следующей итерации — continue
1191   Записывает в vSets значение prim.GetVariantSets()
1192   Записывает в vSetNames значение vSets.GetNames()
1193   Если len(vSetNames) == 0
1194     Вызывает self._CheckPrim(prim)
1195   Иначе
1196     Вызывает primsWithVariants.append(prim)
1197     Вызывает primRangeIt.PruneChildren()
1199 Цикл — for prim in primsWithVariants
1200   Вызывает self._TraverseVariants(prim)
```

<a id="sym-2112041"></a>

## _TraverseVariants

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/complianceChecker.py, строка 1202 · function

```
_TraverseVariants(self, prim)
```

AST · строки 1202–1227

```
1203 Операция — from pxr import Usd
1204 Если prim.IsInstanceProxy()
1205   Возвращает True
1207 Записывает в vSets значение prim.GetVariantSets()
1208 Записывает в vSetNames значение vSets.GetNames()
1209 Записывает в allVariantNames значение []
1210 Цикл — for vSetName in vSetNames
1211   Записывает в vSet значение vSets.GetVariantSet(vSetName)
1212   Записывает в vNames значение vSet.GetVariantNames()
1213   Вызывает allVariantNames.append(vNames)
1215 Операция — import itertools
1216 Записывает в allVariations значение itertools.product(*allVariantNames)
1218 Цикл — for variation in allVariations
1219   Вызывает self._Msg("Testing variation %s of prim <%s>" % (variation, prim.GetPath()))
1221   Цикл — for (idx, sel) in enumerate(variation)
1222     Вызывает vSets.SetSelection(vSetNames[idx], sel)
1223   Цикл — for rule in self._rules
1224     Вызывает rule.ResetCaches()
1225   Записывает в primRangeIt значение iter(Usd.PrimRange(prim, Usd.TraverseInstanceProxies()))
1227   Вызывает self._TraverseRange(primRangeIt, isStageRoot=False)
```

<a id="sym-2112042"></a>

## __new__

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/constantsGroup.py, строка 18 · function

```
__new__(metacls, cls, bases, classdict)
```

AST · строки 18–48

```
19 Операция — """Discover constants and create a new ConstantsGroup class."""
23 Если cls == "ConstantsGroup"
24   Возвращает super(_MetaConstantsGroup, metacls).__new__(metacls, cls, bases, classdict)
28 Записывает в allConstants значение list()
29 Цикл — for key, value in classdict.items()
30   Если (key.startswith("_") or isinstance(value, classmethod) or isinstance(value, staticmethod))
34     Операция — pass
35   Иначе
37     Вызывает allConstants.append(value)
41     Если isinstance(value, types.FunctionType)
42       Записывает в classdict[key] значение staticmethod(value)
45 Записывает в classdict["_all"] значение tuple(allConstants)
48 Возвращает super(_MetaConstantsGroup, metacls).__new__(metacls, cls, bases, classdict)
```

<a id="sym-2112043"></a>

## __setattr__

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/constantsGroup.py, строка 50 · function

```
__setattr__(cls, name, value)
```

AST · строки 50–52

```
51 Операция — """Prevent modification of properties after a group is created."""
52 Выбрасывает исключение — raise AttributeError("Constant groups cannot be modified.")
```

<a id="sym-2112044"></a>

## __delattr__

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/constantsGroup.py, строка 54 · function

```
__delattr__(cls, name)
```

AST · строки 54–56

```
55 Операция — """Prevent deletion of properties after a group is created."""
56 Выбрасывает исключение — raise AttributeError("Constant groups cannot be modified.")
```

<a id="sym-2112045"></a>

## __len__

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/constantsGroup.py, строка 58 · function

```
__len__(self)
```

AST · строки 58–60

```
59 Операция — """Get the number of constants in the group."""
60 Возвращает len(self._all)
```

<a id="sym-2112046"></a>

## __contains__

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/constantsGroup.py, строка 62 · function

```
__contains__(self, value)
```

AST · строки 62–64

```
63 Операция — """Check if a constant exists in the group."""
64 Возвращает (value in self._all)
```

<a id="sym-2112047"></a>

## __iter__

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/constantsGroup.py, строка 66 · function

```
__iter__(self)
```

AST · строки 66–68

```
67 Операция — """Iterate over each constant in the group."""
68 Возвращает iter(self._all)
```

<a id="sym-2112048"></a>

## __new__

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/constantsGroup.py, строка 76 · function

```
__new__(cls, *args, **kwargs)
```

AST · строки 76–77

```
77 Выбрасывает исключение — raise TypeError("ConstantsGroup objects cannot be created.")
```

<a id="sym-2112049"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/fixBrokenPixarSchemas.py, строка 16 · function

```
__init__(self, usdLayer)
```

AST · строки 16–20

```
17 Записывает в self._usdLayer значение usdLayer
18 Записывает в self._skelBindingAPIProps значение None
20 Записывает в self._layerUpdated значение False
```

<a id="sym-2112050"></a>

## _ApplyAPI

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/fixBrokenPixarSchemas.py, строка 22 · function

```
_ApplyAPI(self, listOp, apiSchema)
```

AST · строки 22–31

```
23 Если listOp.isExplicit
24   Записывает в items значение listOp.explicitItems
25   Вызывает items.append(apiSchema)
26   Записывает в listOp.explicitItems значение items
27 Иначе
28   Записывает в items значение listOp.prependedItems
29   Вызывает items.append(apiSchema)
30   Записывает в listOp.prependedItems значение items
31 Возвращает listOp
```

<a id="sym-2112051"></a>

## IsLayerUpdated

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/fixBrokenPixarSchemas.py, строка 33 · function

```
IsLayerUpdated(self)
```

AST · строки 33–40

```
34 Операция — """
    Returns the update status of the usdLayer, an instance of 
    FixBrokenPixarSchemas is holding. Fixer methods will set 
    self._layerUpdated to True if any of the Fixer methods applies fixes to 
    the layer.
    """
40 Возвращает self._layerUpdated
```

<a id="sym-2112052"></a>

## FixupCoordSysAPI

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/fixBrokenPixarSchemas.py, строка 42 · function

```
FixupCoordSysAPI(self)
```

AST · строки 42–106

```
43 Операция — """
    Makes sure CoordSysAPI multiapply schema is applied and the instanced
    binding relationship is used, instead of old non-applied CoordSysAPI
    "coordSys:name" binding.
    """
48 Вложенное определение — def _PrimSpecProvidesCoordSysAPI(path):
106 Вызывает self._usdLayer.Traverse("/", _PrimSpecProvidesCoordSysAPI)
```

<a id="sym-2112053"></a>

## FixupCoordSysAPI::_PrimSpecProvidesCoordSysAPI

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/fixBrokenPixarSchemas.py, строка 48 · function

```
FixupCoordSysAPI::_PrimSpecProvidesCoordSysAPI(path)
```

AST · строки 48–104

```
49 Операция — from pxr import Sdf
50 Если not path.IsPrimPath()
51   Завершает вызов без значения
52 Записывает в primSpec значение self._usdLayer.GetPrimAtPath(path)
53 Записывает в apiSchemas значение primSpec.GetInfo("apiSchemas")
55 Записывает в relationshipToUpdate значение []
56 Записывает в missingApiSchema значение []
57 Цикл — for rel in primSpec.relationships
58   Записывает в relName значение rel.name
60   Если (relName.startswith("coordSys:") and \ (not relName.endswith(":binding") or \ relName.count(":") == 1))
63     Вызывает relationshipToUpdate.append(rel)
69   Если (relName.startswith("coordSys:") and \ relName.endswith(":binding") and \ relName.count(":") > 1)
72     Записывает в instanceName значение rel.name.split("coordSys:")[-1]. \ split(":binding")[0]
74     Записывает в coordSysAPIName значение "CoordSysAPI:%s" %instanceName
75     Если not apiSchemas.HasItem(coordSysAPIName)
76       Вызывает missingApiSchema.append(coordSysAPIName)
79 Если len(relationshipToUpdate) == 0 and len(missingApiSchema) == 0
80   Завершает вызов без значения
83 Записывает в self._layerUpdated значение True
87 В контексте — with Sdf.ChangeBlock()
88   Цикл — for rel in relationshipToUpdate
89     Записывает в instanceName значение rel.name.split("coordSys:")[-1]
91     Записывает в coordSysAPIName значение "CoordSysAPI:%s" %instanceName
92     Записывает в apiSchemas значение self._ApplyAPI(apiSchemas, coordSysAPIName)
94     Записывает в newRelPath значение rel.path.ReplaceName(rel.name+":binding")
96     Вызывает Sdf.CopySpec(self._usdLayer, rel.path, self._usdLayer, newRelPath)
99     Вызывает primSpec.RemoveProperty(rel)
101   Цикл — for missingAPI in missingApiSchema
102     Записывает в apiSchemas значение self._ApplyAPI(apiSchemas, missingAPI)
104   Вызывает primSpec.SetInfo("apiSchemas", apiSchemas)
```

<a id="sym-2112054"></a>

## FixupMaterialBindingAPI

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/fixBrokenPixarSchemas.py, строка 109 · function

```
FixupMaterialBindingAPI(self)
```

AST · строки 109–130

```
110 Операция — """
    Makes sure MaterialBindingAPI is applied on the prim, which defines a
    material:binding property spec. Marks the layer updated if fixes are
    applied.
    """
115 Вложенное определение — def _PrimSpecProvidesMaterialBinding(path):
130 Вызывает self._usdLayer.Traverse("/", _PrimSpecProvidesMaterialBinding)
```

<a id="sym-2112055"></a>

## FixupMaterialBindingAPI::_PrimSpecProvidesMaterialBinding

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/fixBrokenPixarSchemas.py, строка 115 · function

```
FixupMaterialBindingAPI::_PrimSpecProvidesMaterialBinding(path)
```

AST · строки 115–128

```
116 Если not path.IsPrimPath()
117   Завершает вызов без значения
118 Записывает в primSpec значение self._usdLayer.GetPrimAtPath(path)
119 Обновляет hasMaterialBindingRel операцией = \ с any(prop.name.startswith("material:binding") \ for prop in primSpec.properties)
122 Записывает в apiSchemas значение primSpec.GetInfo("apiSchemas")
123 Записывает в hasMaterialBindingAPI значение "MaterialBindingAPI" in \ apiSchemas.GetAddedOrExplicitItems()
125 Если hasMaterialBindingRel and not hasMaterialBindingAPI
126   Записывает в self._layerUpdated значение True
127   Записывает в newApiSchemas значение self._ApplyAPI(apiSchemas, "MaterialBindingAPI")
128   Вызывает primSpec.SetInfo("apiSchemas", newApiSchemas)
```

<a id="sym-2112056"></a>

## FixupSkelBindingAPI

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/fixBrokenPixarSchemas.py, строка 133 · function

```
FixupSkelBindingAPI(self)
```

AST · строки 133–164

```
134 Операция — """
    Makes sure SkelBindingAPI is applied on the prim, which defines
    appropriate UsdSkel properties which are imparted by SkelBindingAPI.
    Marks the layer as updated if fixes are applied.
    """
140 Вложенное определение — def _PrimSpecProvidesSkelBindingProperties(path):
164 Вызывает self._usdLayer.Traverse("/", _PrimSpecProvidesSkelBindingProperties)
```

<a id="sym-2112057"></a>

## FixupSkelBindingAPI::_PrimSpecProvidesSkelBindingProperties

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/fixBrokenPixarSchemas.py, строка 140 · function

```
FixupSkelBindingAPI::_PrimSpecProvidesSkelBindingProperties(path)
```

AST · строки 140–162

```
141 Если not path.IsPrimPath()
142   Завершает вызов без значения
145 Если not self._skelBindingAPIProps
146   Операция — from pxr import Usd, UsdSkel
147   Записывает в usdSchemaRegistry значение Usd.SchemaRegistry()
148   Записывает в primDef значение usdSchemaRegistry.BuildComposedPrimDefinition("", ["SkelBindingAPI"])
150   Записывает в self._skelBindingAPIProps значение primDef.GetPropertyNames()
152 Записывает в primSpec значение self._usdLayer.GetPrimAtPath(path)
153 Записывает в primSpecProps значение [prop.name for prop in primSpec.properties]
154 Записывает в apiSchemas значение primSpec.GetInfo("apiSchemas")
155 Записывает в hasSkelBindingAPI значение "SkelBindingAPI" in \ apiSchemas.GetAddedOrExplicitItems()
157 Цикл — for skelProperty in self._skelBindingAPIProps
158   Если (skelProperty in primSpecProps) and not hasSkelBindingAPI
159     Записывает в self._layerUpdated значение True
160     Записывает в newApiSchemas значение self._ApplyAPI(apiSchemas, "SkelBindingAPI")
161     Вызывает primSpec.SetInfo("apiSchemas", newApiSchemas)
162     Завершает вызов без значения
```

<a id="sym-2112058"></a>

## FixupUpAxis

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/fixBrokenPixarSchemas.py, строка 167 · function

```
FixupUpAxis(self)
```

AST · строки 167–178

```
168 Операция — """
    Makes sure the layer specifies a upAxis metadata, and if not upAxis
    metadata is set to the default provided by UsdGeom. Marks the layer as 
    updated if fixes are applied.
    """
173 Операция — from pxr import Usd, UsdGeom
174 Записывает в usdStage значение Usd.Stage.Open(self._usdLayer)
175 Если not usdStage.HasAuthoredMetadata(UsdGeom.Tokens.upAxis)
176   Записывает в self._layerUpdated значение True
177   Вызывает usdStage.SetMetadata(UsdGeom.Tokens.upAxis, UsdGeom.GetFallbackUpAxis())
```

<a id="sym-2112059"></a>

## FixupRenderSettingsTerminalsAPI

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/fixBrokenPixarSchemas.py, строка 181 · function

```
FixupRenderSettingsTerminalsAPI(self)
```

AST · строки 181–220

```
182 Операция — """
    Makes sure that RenderSettings terminals targeting display filters,
    integrators, and sample filters are relationships instead of output
    connections. Marks the layer as updated if fixes are applied.
    """
187 Записывает в replaceAttrs значение ["outputs:ri:displayFilters", "outputs:ri:sampleFilters", "outputs:ri:integrator"]
191 Вложенное определение — def _RenderSettingsTerminalAPIUsesRelationships(path):
220 Вызывает self._usdLayer.Traverse("/", _RenderSettingsTerminalAPIUsesRelationships)
```

<a id="sym-2112060"></a>

## FixupRenderSettingsTerminalsAPI::_RenderSettingsTerminalAPIUsesRelationships

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/fixBrokenPixarSchemas.py, строка 191 · function

```
FixupRenderSettingsTerminalsAPI::_RenderSettingsTerminalAPIUsesRelationships(path)
```

AST · строки 191–218

```
192 Если not path.IsPrimPath()
193   Завершает вызов без значения
195 Операция — from pxr import Usd, Sdf
196 Записывает в primSpec значение self._usdLayer.GetPrimAtPath(path)
197 Если primSpec.typeName != "RenderSettings"
198   Завершает вызов без значения
200 Записывает в registry значение Usd.SchemaRegistry()
201 Записывает в primDef значение registry.FindConcretePrimDefinition(primSpec.typeName)
202 Если "PxrRenderTerminalsAPI" not in primDef.GetAppliedAPISchemas()
203   Завершает вызов без значения
205 Цикл — for attr in primSpec.attributes
206   Записывает в attrName значение attr.name
207   Если attrName in replaceAttrs
208     Записывает в conns значение attr.connectionPathList.GetAppliedItems()
209     Если conns
210       Записывает в self._layerUpdated значение True
211       Записывает в relName значение attrName.replace("outputs:", "")
212       Записывает в relPath значение primSpec.path.AppendProperty(relName)
213       Записывает в rel значение Sdf.CreateRelationshipInLayer(self._usdLayer, relPath, Sdf.VariabilityUniform, attr.custom)
215       Вызывает rel.targetPathList.ClearEditsAndMakeExplicit()
216       Записывает в primPaths значение [p.GetPrimPath() for p in conns]
217       Записывает в rel.targetPathList.explicitItems значение primPaths
218       Вызывает primSpec.RemoveProperty(attr)
```

<a id="sym-2112061"></a>

## FixupCameraProjectionAPI

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/fixBrokenPixarSchemas.py, строка 223 · function

```
FixupCameraProjectionAPI(self)
```

AST · строки 223–263

```
224 Операция — """
    Makes sure that PxrCameraProjectionAPI supplies a relationship for
    the ri:projection to be used with a projection plugin target, instead of
    an output connection. Marks the layer as updated if fixes are applied.
    """
229 Записывает в replaceAttr значение "outputs:ri:projection"
231 Вложенное определение — def _CameraProjectionAPIUsesRelationship(path):
```

<a id="sym-2112062"></a>

## FixupCameraProjectionAPI::_CameraProjectionAPIUsesRelationship

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/fixBrokenPixarSchemas.py, строка 231 · function

```
FixupCameraProjectionAPI::_CameraProjectionAPIUsesRelationship(path)
```

AST · строки 231–263

```
232 Если not path.IsPrimPath()
233   Завершает вызов без значения
235 Операция — from pxr import Usd, Sdf
236 Записывает в primSpec значение self._usdLayer.GetPrimAtPath(path)
239 Если primSpec.typeName != "Camera"
240   Завершает вызов без значения
242 Записывает в registry значение Usd.SchemaRegistry()
243 Записывает в primDef значение registry.FindConcretePrimDefinition(primSpec.typeName)
244 Если "PxrCameraProjectionAPI" not in primDef.GetAppliedAPISchemas()
245   Завершает вызов без значения
247 Если replaceAttr not in [attr.name for attr in primSpec.attributes]
248   Завершает вызов без значения
250 Записывает в attr значение primSpec.GetAttribute(replaceAttr)
251 Записывает в conns значение attr.connectionPathList.GetAppliedItems()
252 Если not conns
253   Завершает вызов без значения
255 Записывает в self._layerUpdated значение True
256 Записывает в relName значение replaceAttr.replace("outputs:", "")
257 Записывает в relPath значение primSpec.path.AppendProperty(relName)
258 Записывает в rel значение Sdf.CreateRelationshipInLayer(self._usdLayer, relPath, Sdf.VariabilityUniform, attr.custom)
260 Вызывает rel.targetPathList.ClearEditsAndMakeExplicit()
261 Записывает в primPaths значение [p.GetPrimPath() for p in conns]
262 Записывает в rel.targetPathList.explicitItems значение primPaths
263 Вызывает primSpec.RemoveProperty(attr)
```

<a id="sym-2112063"></a>

## FindUsdBinary

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/toolPaths.py, строка 12 · function

```
FindUsdBinary(name)
```

AST · строки 12–44

```
13 Операция — """Returns the full path to the named executable if it can be found, or
    None if the executable cannot be located. This first searches in PATH, and
    if the executable is not found, it then searches in the parent directory
    of the current process, as identified by sys.argv[0].

    On Windows, this function searches for both name.EXE and name.CMD to
    ensure that CMD-wrapped executables are located if they exist.
    """
23 Записывает в binpath значение shutil.which(name)
24 Если binpath
25   Возвращает binpath
28 Записывает в binpath значение shutil.which(name, path=os.path.abspath(os.path.dirname(sys.argv[0])))
30 Если binpath
31   Возвращает binpath
33 Если platform.system() == 'Windows'
36   Записывает в path значение os.environ.get('PATH', '').split(os.pathsep)
37   Цикл — for base in [os.path.join(p, name) for p in path]: # We need to test for name.cmd first because on Windows, the USD # executables are wrapped due to lack of UNIX style shebang support.
40     Цикл — for binpath in [base + ext for ext in ('.cmd', '')]
41       Если os.access(binpath, os.X_OK)
42         Возвращает binpath
44 Возвращает None
```

<a id="sym-2112064"></a>

## _IsNSPrefixConnectableAPICompliant

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/updateSchemaWithSdrNode.py, строка 55 · function

```
_IsNSPrefixConnectableAPICompliant(nsPrefix)
```

AST · строки 55–57

```
56 Возвращает (nsPrefix == UsdShade.Tokens.inputs[:1] or \ nsPrefix == UsdShade.Tokens.outputs[:1])
```

<a id="sym-2112065"></a>

## _CreateAttrSpecFromNodeAttribute

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/updateSchemaWithSdrNode.py, строка 59 · function

```
_CreateAttrSpecFromNodeAttribute(primSpec, prop, stage, primDefForAttrPruning, schemaPropertyNSPrefixOverride, isSdrInput=True)
```

AST · строки 59–172

```
61 Записывает в propMetadata значение prop.GetMetadata()
64 Если ((PropertyDefiningKeys.USD_SUPPRESS_PROPERTY in propMetadata) and propMetadata[PropertyDefiningKeys.USD_SUPPRESS_PROPERTY] == "True")
66   Возвращает None
68 Записывает в propertyNSPrefixOverride значение schemaPropertyNSPrefixOverride
69 Если PropertyDefiningKeys.PROPERTY_NS_PREFIX_OVERRIDE in propMetadata
70   Обновляет propertyNSPrefixOverride операцией = \ с propMetadata[PropertyDefiningKeys.PROPERTY_NS_PREFIX_OVERRIDE]
73 Записывает в propName значение prop.GetName()
77 Если (not isSdrInput and propertyNSPrefixOverride is not None and \ propertyNSPrefixOverride != UsdShade.Tokens.outputs[:-1])
79   Вызывает Tf.RaiseRuntimeError("Presence of (%s) output parameter contradicts " \ "the presence of propertyNSPrefixOverride (\"%s\"), as it is " \ "illegal for non-shader nodes to contain output parameters, or " \ "shader nodes' outputs to not have the \"outputs\" namespace " \ "prefix." %(propName, propertyNSPrefixOverride))
85 Записывает в attrType значение prop.GetTypeAsSdfType().GetSdfType()
87 Если not Sdf.Path.IsValidNamespacedIdentifier(propName)
88   Вызывает Tf.RaiseRuntimeError("Property name (%s) for schema (%s) is an " \ "invalid namespace identifier." %(propName, primSpec.name))
95 Если propertyNSPrefixOverride is None
96   Записывает в propertyNSPrefixOverride значение UsdShade.Tokens.inputs[:-1] if isSdrInput \ else UsdShade.Tokens.outputs[:-1]
100 Записывает в propName значение Sdf.Path.JoinIdentifier([propertyNSPrefixOverride, propName])
104 Если primDefForAttrPruning
105   Записывает в primDefAttr значение primDefForAttrPruning.GetAttributeDefinition(propName)
106   Если primDefAttr
107     Записывает в usdAttrType значение primDefAttr.GetTypeName()
108     Если (usdAttrType != attrType)
109       Вызывает Tf.Warn("Generated schema's property type '%s', " "differs usd schema's property type '%s', for " "duplicated property '%s'" %(attrType, usdAttrType, propName))
113     Возвращает propName
116 Записывает в options значение prop.GetOptions()
117 Если options and attrType == Sdf.ValueTypeNames.String
118   Записывает в attrType значение Sdf.ValueTypeNames.Token
120 Записывает в attrVariability значение Sdf.VariabilityUniform \ if ((PropertyDefiningKeys.USD_VARIABILITY in propMetadata) and propMetadata[PropertyDefiningKeys.USD_VARIABILITY] == PropertyDefiningKeys.SDF_VARIABILITY_UNIFORM_STRING) \ else Sdf.VariabilityVarying
125 Записывает в attrSpec значение Sdf.AttributeSpec(primSpec, propName, attrType, attrVariability)
130 Записывает в attr значение stage.GetAttributeAtPath(attrSpec.path)
131 Если not attr
132   Вызывает Tf.RaiseCodingError( "Failed to find composed attribute (%s) on " \ "schema (%s)" % (propName, primSpec.name))
136 Записывает в attrHints значение UsdUI.AttributeHints(attr)
137 Если not attrHints
138   Вызывает Tf.RaiseCodingError( "Failed to populate UI hints for attribute (%s) on " \ "schema (%s)" % (propName, primSpec.name))
142 Если PropertyDefiningKeys.WIDGET in prop.GetMetadata().keys()
143   Если (prop.GetMetadata()[PropertyDefiningKeys.WIDGET] == \ PropertyDefiningKeys.NULL_VALUE)
145     Вызывает attrHints.SetHidden(True)
147 Если prop.GetHelp()
148   Вызывает _SetSchemaUserDocFields(attrSpec, prop.GetHelp())
149 Иначе, если prop.GetLabel()
150   Вызывает _SetSchemaUserDocFields(attrSpec, prop.GetLabel())
152 Если prop.GetPage()
153   Вызывает attrHints.SetDisplayGroup(prop.GetPage())
154 Если prop.GetLabel()
155   Вызывает attrHints.SetDisplayName(prop.GetLabel())
156 Если prop.GetShownIf()
157   Вызывает attrHints.SetShownIf(prop.GetShownIf())
159 Вызывает _PopulateArraySizeConstraint(attr, prop)
160 Вызывает _PopulateLimits(attr, prop)
161 Вызывает _PopulateOptions(attrHints, attrSpec, prop, propName, attrType)
163 Записывает в attrSpec.default значение prop.GetDefaultValueAsSdfType()
167 Если propertyNSPrefixOverride == UsdShade.Tokens.inputs[:-1] and \ not prop.IsConnectable()
169   Вызывает attrSpec.SetInfo(PropertyDefiningKeys.CONNECTABILITY, UsdShade.Tokens.interfaceOnly)
172 Возвращает propName
```

<a id="sym-2112066"></a>

## _SetSchemaUserDocFields

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/updateSchemaWithSdrNode.py, строка 174 · function

```
_SetSchemaUserDocFields(spec, doc)
```

AST · строки 174–184

```
175 Операция — """
    Sets the user doc custom metadata fields in the generated schema for prim 
    and attribute specs. 
    """
181 Записывает в spec.customData[UserDocConstants.USERDOC_BRIEF] значение doc
184 Записывает в spec.customData[UserDocConstants.USERDOC_FULL] значение doc
```

<a id="sym-2112067"></a>

## StringToBool

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/updateSchemaWithSdrNode.py, строка 187 · function

```
StringToBool(val)
```

AST · строки 187–201

```
188 Операция — """Convert a string representation of truth to True or False.

    True values are 'y', 'yes', 't', 'true', 'on', and '1';
    False values are 'n', 'no', 'f', 'false', 'off', and '0'.

    Raises ValueError if `val` is anything else.
    """
195 Записывает в val значение val.lower()
196 Если val in ('y', 'yes', 't', 'true', 'on', '1')
197   Возвращает True
198 Иначе, если val in ('n', 'no', 'f', 'false', 'off', '0')
199   Возвращает False
200 Иначе
201   Выбрасывает исключение — raise ValueError(f"Invalid truth value: {val}")
```

<a id="sym-2112068"></a>

## _PopulateArraySizeConstraint

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/updateSchemaWithSdrNode.py, строка 203 · function

```
_PopulateArraySizeConstraint(attr, sdrProp)
```

AST · строки 203–253

```
204 Если not sdrProp.IsArray()
205   Завершает вызов без значения
211 Записывает в staticSizeTypes значение [ Sdf.ValueTypeNames.Int2, Sdf.ValueTypeNames.Int3, Sdf.ValueTypeNames.Int4, Sdf.ValueTypeNames.Float2, Sdf.ValueTypeNames.Float3, Sdf.ValueTypeNames.Float4, ]
219 Если sdrProp.GetTypeAsSdfType().GetSdfType() in staticSizeTypes
220   Завершает вызов без значения
224 Записывает в arraySize значение sdrProp.GetArraySize()
225 Записывает в hasFixedArraySize значение arraySize > 0 and not sdrProp.IsDynamicArray()
227 Записывает в tupleSize значение sdrProp.GetTupleSize()
235 Если tupleSize > 0
236   Вызывает attr.SetArraySizeConstraint(-tupleSize)
245   Если hasFixedArraySize
246     Записывает в consistentStr значение 'inconsistent ' \ if arraySize % tupleSize != 0 else ''
248     Вызывает Tf.Warn("Ignoring %sarraySize (%d) specified with tupleSize (%d) " "for attribute (%s) on schema (%s)" % \ (consistentStr, arraySize, tupleSize, attr.GetName(), attr.GetPrim().GetName()))
252 Иначе, если hasFixedArraySize
253   Вызывает attr.SetArraySizeConstraint(arraySize)
```

<a id="sym-2112069"></a>

## _ParseLimitsValue

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/updateSchemaWithSdrNode.py, строка 255 · function

```
_ParseLimitsValue(key, attr, sdrProp)
```

AST · строки 255–266

```
258 Если v := sdrProp.GetMetadata().get(key)
259   Записывает в parsed, err значение Sdr.MetadataHelpers.ParseSdfValue(v, sdrProp)
260   Если not err
261     Возвращает parsed
262   Иначе
263     Вызывает Tf.Warn("Failed to parse %s value ('%s') for attribute %s " \ "on schema %s: %s" % \ (key, v, attr.GetName(), attr.GetPrim().GetName(), err))
266 Возвращает None
```

<a id="sym-2112070"></a>

## _SetLimits

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/updateSchemaWithSdrNode.py, строка 268 · function

```
_SetLimits(limits, minimum, maximum)
```

AST · строки 268–272

```
269 Если minimum is not None
270   Вызывает limits.SetMinimum(minimum)
271 Если maximum is not None
272   Вызывает limits.SetMaximum(maximum)
```

<a id="sym-2112071"></a>

## _PopulateLimits

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/updateSchemaWithSdrNode.py, строка 274 · function

```
_PopulateLimits(attr, sdrProp)
```

AST · строки 274–333

```
280 Записывает в minimum значение _ParseLimitsValue(PropertyDefiningKeys.MIN, attr, sdrProp)
281 Записывает в maximum значение _ParseLimitsValue(PropertyDefiningKeys.MAX, attr, sdrProp)
282 Записывает в sliderMin значение _ParseLimitsValue(PropertyDefiningKeys.SLIDER_MIN, attr, sdrProp)
283 Записывает в sliderMax значение _ParseLimitsValue(PropertyDefiningKeys.SLIDER_MAX, attr, sdrProp)
285 Записывает в strict значение None
286 Если v := sdrProp.GetMetadata().get(PropertyDefiningKeys.STRICT_LIMITS)
287   Защищённый блок — try
288     Записывает в strict значение StringToBool(v)
289     Обработчик исключения — except
290       Вызывает Tf.Warn("Failed to parse strictLimits value ('%s') for attribute " \ "%s on schema %s" % \ (v, attr.GetName(), attr.GetPrim().GetName()))
307 Записывает в sliderValsSpecified значение sliderMin is not None or sliderMax is not None
308 Записывает в regularValsSpecified значение minimum is not None or maximum is not None
310 Если sliderValsSpecified
311   Если regularValsSpecified
312     Если strict in (None, True)
314       Вызывает _SetLimits(attr.GetSoftLimits(), sliderMin, sliderMax)
315       Вызывает _SetLimits(attr.GetHardLimits(), minimum, maximum)
316     Иначе
319       Вызывает _SetLimits(attr.GetSoftLimits(), minimum, maximum)
320   Иначе, если strict in (None, False)
322     Вызывает _SetLimits(attr.GetSoftLimits(), sliderMin, sliderMax)
323   Иначе
326     Вызывает _SetLimits(attr.GetHardLimits(), sliderMin, sliderMax)
327 Иначе, если regularValsSpecified
328   Если strict in (None, True)
330     Вызывает _SetLimits(attr.GetHardLimits(), minimum, maximum)
331   Иначе
333     Вызывает _SetLimits(attr.GetSoftLimits(), minimum, maximum)
```

<a id="sym-2112072"></a>

## _ParseOptionValues

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/updateSchemaWithSdrNode.py, строка 335 · function

```
_ParseOptionValues(values, attrSpec, sdrProp, propName)
```

AST · строки 335–348

```
336 Записывает в result значение []
337 Цикл — for v in values
338   Записывает в parsedVal, err значение Sdr.MetadataHelpers.ParseSdfValue(v, sdrProp)
340   Если not err
341     Вызывает result.append(parsedVal)
342   Иначе
343     Вызывает Tf.Warn("Failed to parse option value ('%s') for attribute (%s) " \ "on schema (%s): %s" % \ (v, propName, attrSpec.owner.name, err))
346     Возвращает []
348 Возвращает result
```

<a id="sym-2112073"></a>

## _PopulateOptions

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/updateSchemaWithSdrNode.py, строка 350 · function

```
_PopulateOptions(attrHints, attrSpec, sdrProp, propName, attrType)
```

AST · строки 350–410

```
356 Записывает в options значение sdrProp.GetOptions()
357 Если not options or sdrProp.IsAssetIdentifier()
358   Завершает вызов без значения
368 Записывает в names, vals значение zip(*options)
369 Записывает в namesProvided значение not all(len(n) == 0 for n in names)
370 Записывает в valsProvided значение not all(len(v) == 0 for v in vals)
372 Записывает в isTokenValued значение attrType == Sdf.ValueTypeNames.Token
374 Записывает в populateLabels значение namesProvided and valsProvided
375 Записывает в populateTokens значение isTokenValued and \ (not populateLabels or Tf.GetEnvSetting('USD_POPULATE_LEGACY_ALLOWED_TOKENS'))
379 Если populateLabels
382   Записывает в parsedVals значение _ParseOptionValues(vals, attrSpec, sdrProp, propName)
383   Если parsedVals
384     Вызывает attrHints.SetValueLabels( dict(zip(names, parsedVals)))
386     Вызывает attrHints.SetValueLabelsOrder(names)
387   Иначе
388     Вызывает Tf.Warn("Could not set valueLabels for attribute (%s) on " \ "schema (%s)" % (propName, attrSpec.owner.name))
391 Если populateTokens
394   Если valsProvided
395     Записывает в attrSpec.allowedTokens значение vals
396   Иначе, если namesProvided
397     Записывает в attrSpec.allowedTokens значение names
399   Если populateLabels
403     Вызывает Tf.Warn("Wrote both valueLabels and allowedTokens for attribute " \ "(%s) on schema (%s). " % (propName, attrSpec.owner.name))
407 Если not isTokenValued and not populateLabels
408   Вызывает Tf.Warn("Ignoring allowedTokens provided for non-token (%s) " \ "valued attribute (%s) on schema (%s): %s" \ % (attrType, propName, attrSpec.owner.name, options))
```

<a id="sym-2112074"></a>

## UpdateSchemaWithSdrNode

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/updateSchemaWithSdrNode.py, строка 412 · function

```
UpdateSchemaWithSdrNode(schemaLayer, sdrNode, renderContext="", overrideIdentifier="")
```

AST · строки 412–854

```
414 Операция — """
    Updates the given schemaLayer with primSpec and propertySpecs from sdrNode
    metadata. 

    A renderContext can be provided which is used in determining the
    shaderId namespace, which follows the pattern: 
    "<renderContext>:<SdrShaderNodeContext>:shaderId". Note that we are using a
    node's context (SDR_NODE_CONTEXT_TOKENS) here to construct the shaderId
    namespace, so shader parsers should make sure to use appropriate
    SDR_NODE_CONTEXT_TOKENS in the node definitions.

    overrideIdentifier parameter is the identifier which should be used when 
    the identifier of the node being processed differs from the one Sdr will 
    discover at runtime, such as when this function is def a node constructed 
    from an explicit asset path. This should only be used when clients know the 
    identifier being passed is the true identifier which sdr Runtime will 
    provide when querying using GetShaderNodeByIdentifierAndType, etc.

    It consumes the following attributes (that manifest as Sdr 
    metadata) in addition to many of the standard Sdr metadata
    specified and parsed (via its parser plugin).

    Node Level Metadata:
        - "schemaName": Name of the new schema populated from the given sdrNode
          (Required)
        - "schemaKind": Specifies the UsdSchemaKind for the schema being
          populated from the sdrNode. (Note that this does not support
          multiple apply schema kinds).
        - "schemaBase": Base schema from which the new schema should inherit
          from. Note this defaults to "APISchemaBase" for an API schema or 
          "Typed" for a concrete scheme.
        - "apiSchemasForAttrPruning": A list of core API schemas which will be
          composed together and any shared shader property from this prim
          definition is pruned from the resultant schema. 
        - "typedSchemaForAttrPruning": A core typed schema which will be
          composed together with the apiSchemasForAttrPruning and any shared 
          shader property from this prim definition is pruned from the 
          resultant schema. If no typedSchemaForAttrPruning is provided then 
          only the apiSchemasForAttrPruning are composed to create a prim 
          definition. This will only be used when creating an APISchema.
        - "apiSchemaAutoApplyTo": The schemas to which the sdrNode populated 
          API schema will autoApply to.
        - "apiSchemaCanOnlyApplyTo": If specified, the API schema generated 
          from the sdrNode can only be validly applied to this set of schemas.
        - "providesUsdShadeConnectableAPIBehavior": Used to enable a 
          connectability behavior for an API schema.
        - "isUsdShadeContainer": Only used when
          providesUsdShadeConnectableAPIBehavior is set to true. Marks the
          connectable prim as a UsdShade container type.
        - "requiresUsdShadeEncapsulation": Only used when
          providesUsdShadeConnectableAPIBehavior is set to true. Configures the
          UsdShade encapsulation rules governing its connectableBehavior.
        - "tfTypeNameSuffix": Class name which will get registered with TfType 
          system. This gets appended to the domain name to register with TfType.
        - "schemaPropertyNSPrefixOverride": Node level metadata which can drive
          all node's properties namespace prefix. This can be useful for
          non connectable nodes which should not get UsdShade inputs and outputs
          namespace prefix.

    Property Level Metadata:
        - "usdVariability": Property level metadata which specifies a specific 
          sdrNodeProperty should have its USD variability set to Uniform or 
          Varying
        - "usdSuppressProperty": A property level metadata which determines if 
          the property should be suppressed from translation from args to 
          property spec.
        - "propertyNSPrefixOverride": Provides a way to override a property's
          namespace from the default (inputs:/outputs:) or from a node's
          schemaPropertyNSPrefixOverride metadata.

    Sdr Property Metadata to SdfPropertySpec Translations
        - A "null" value for Widget SdrShaderProperty metadata translates to
          'hidden' in the SdfPropertySpec's uiHints metadata dictionary.
        - SdrShaderProperty's Help metadata (Label metadata if Help metadata not
          provided) translates to the SdfPropertySpec's userDocBrief and userDoc
          custom metadata strings.  
        - SdrShaderProperty's Page metadata translates to 'displayGroup'
          in the SdfPropertySpec's uiHints metadata dictionary.
        - SdrShaderProperty's Label metadata translates to 'displayName'
          in the SdfPropertySpec's uiHints metadata dictionary.
        - SdrShaderProperty's Options translates to either 'allowedTokens'
          (when either labels or values are provided) or 'valueLabels' (when
          both labels and values are provided) in the SdfPropertySpec's uiHints
          metadata dictionary. For backwards compatibility, set
          USD_POPULATE_LEGACY_ALLOWED_TOKENS to write allowedTokens in addition
          to valueLabels for string- and token-valued attributes that provide
          both labels and values.
        - SdrShaderProperty's Default value translates to the SdfPropertySpec's
          Default value.
        - Connectable input properties translates to InterfaceOnly
          SdfPropertySpec's CONNECTABILITY.
    """
507 Операция — import os
510 Если not schemaLayer
511   Вызывает Tf.Warn("No Schema Layer provided")
512   Завершает вызов без значения
513 Если sdrNode is None
518   Вызывает Tf.Warn("No valid sdrNode provided")
519   Завершает вызов без значения
521 Записывает в sdrNodeMetadata значение sdrNode.GetMetadata()
523 Если SchemaDefiningKeys.SCHEMA_NAME not in sdrNodeMetadata
524   Вызывает Tf.Warn("Sdr Node (%s) does not define a schema name metadata." \ %(sdrNode.GetName()))
526   Завершает вызов без значения
527 Записывает в schemaName значение sdrNodeMetadata[SchemaDefiningKeys.SCHEMA_NAME]
528 Если not Tf.IsValidIdentifier(schemaName)
529   Вызывает Tf.RaiseRuntimeError("schemaName (%s) is an invalid identifier; " "Provide a valid USD identifer for schemaName, example (%s) " %(schemaName, Tf.MakeValidIdentifier(schemaName)))
533 Записывает в tfTypeNameSuffix значение None
534 Если SchemaDefiningKeys.TF_TYPENAME_SUFFIX in sdrNodeMetadata
535   Записывает в tfTypeNameSuffix значение sdrNodeMetadata[SchemaDefiningKeys.TF_TYPENAME_SUFFIX]
536   Если not Tf.IsValidIdentifier(tfTypeNameSuffix)
537     Вызывает Tf.RaiseRuntimeError("tfTypeNameSuffix (%s) is an invalid " \ "identifier" %(tfTypeNameSuffix))
540 Если SchemaDefiningKeys.SCHEMA_KIND not in sdrNodeMetadata
541   Записывает в schemaKind значение SchemaDefiningMiscConstants.TYPED_SCHEMA
542 Иначе
543   Записывает в schemaKind значение sdrNodeMetadata[SchemaDefiningKeys.SCHEMA_KIND]
546 Записывает в isAPI значение schemaKind == SchemaDefiningMiscConstants.SINGLE_APPLY_SCHEMA
547 Записывает в isTyped значение schemaKind == SchemaDefiningMiscConstants.TYPED_SCHEMA
550 Если isAPI and \ not schemaName.endswith(SchemaDefiningMiscConstants.API_STRING)
552   Вызывает Tf.Warn("node metadata implies the generated schema being created is " "an API schema, fixing schemaName to reflect that")
554   Записывает в schemaName значение schemaName + SchemaDefiningMiscConstants.API_STRING
556 Если isAPI and tfTypeNameSuffix and \ not tfTypeNameSuffix.endswith(SchemaDefiningMiscConstants.API_STRING)
558   Вызывает Tf.Warn("node metadata implies the generated schema being created " "is an API schema, fixing tfTypeNameSuffix to reflect that")
560   Записывает в tfTypeNameSuffix значение tfTypeNameSuffix + \ SchemaDefiningMiscConstants.API_STRING
563 Если SchemaDefiningKeys.SCHEMA_BASE not in sdrNodeMetadata
564   Вызывает Tf.Warn("No schemaBase specified in node metadata, defaulting to " "APISchemaBase for API schemas else Typed")
566   Записывает в schemaBase значение SchemaDefiningMiscConstants.API_SCHEMA_BASE if isAPI \ else SchemaDefiningMiscConstants.TYPED_SCHEMA
568 Иначе
569   Записывает в schemaBase значение sdrNodeMetadata[SchemaDefiningKeys.SCHEMA_BASE]
571 Записывает в apiSchemaAutoApplyTo значение None
572 Если SchemaDefiningKeys.API_SCHEMA_AUTO_APPLY_TO in sdrNodeMetadata
573   Обновляет apiSchemaAutoApplyTo операцией = \ с sdrNodeMetadata[SchemaDefiningKeys.API_SCHEMA_AUTO_APPLY_TO] \ .split('|')
577 Записывает в apiSchemaCanOnlyApplyTo значение None
578 Если SchemaDefiningKeys.API_SCHEMA_CAN_ONLY_APPLY_TO in sdrNodeMetadata
579   Обновляет apiSchemaCanOnlyApplyTo операцией = \ с sdrNodeMetadata[SchemaDefiningKeys.API_SCHEMA_CAN_ONLY_APPLY_TO] \ .split('|')
583 Записывает в providesUsdShadeConnectableAPIBehavior значение False
584 Если SchemaDefiningKeys.PROVIDES_USD_SHADE_CONNECTABLE_API_BEHAVIOR in \ sdrNodeMetadata
586   Обновляет providesUsdShadeConnectableAPIBehavior операцией = \ с StringToBool(sdrNodeMetadata[SchemaDefiningKeys. \ PROVIDES_USD_SHADE_CONNECTABLE_API_BEHAVIOR])
590 Записывает в apiSchemasForAttrPruning значение None
591 Если SchemaDefiningKeys.API_SCHEMAS_FOR_ATTR_PRUNING in sdrNodeMetadata
592   Обновляет apiSchemasForAttrPruning операцией = \ с sdrNodeMetadata[SchemaDefiningKeys.API_SCHEMAS_FOR_ATTR_PRUNING] \ .split('|')
596 Записывает в typedSchemaForAttrPruning значение ""
597 Если isAPI and \ SchemaDefiningKeys.TYPED_SCHEMA_FOR_ATTR_PRUNING in sdrNodeMetadata
599   Обновляет typedSchemaForAttrPruning операцией = \ с sdrNodeMetadata[SchemaDefiningKeys.TYPED_SCHEMA_FOR_ATTR_PRUNING]
602 Записывает в schemaPropertyNSPrefixOverride значение None
603 Если SchemaDefiningKeys.SCHEMA_PROPERTY_NS_PREFIX_OVERRIDE in sdrNodeMetadata
604   Обновляет schemaPropertyNSPrefixOverride операцией = \ с sdrNodeMetadata[ \ SchemaDefiningKeys.SCHEMA_PROPERTY_NS_PREFIX_OVERRIDE]
608 Записывает в usdSchemaReg значение Usd.SchemaRegistry()
621 Записывает в schemaBaseProvidesConnectability значение UsdShade.ConnectableAPI. \ HasConnectableAPI(usdSchemaReg.GetTypeFromName(schemaBase))
624 Записывает в emitSdrOutput значение True
625 Цикл — for outputName in sdrNode.GetShaderOutputNames()
626   Если PropertyDefiningKeys.USD_SUPPRESS_PROPERTY in \ sdrNode.GetShaderOutput(outputName).GetMetadata()
628     Записывает в emitSdrOutput значение False
629     Выходит из ближайшего цикла или switch — break
631 Если (emitSdrOutput and \ len(sdrNode.GetShaderOutputNames()) > 0 and \ schemaPropertyNSPrefixOverride is not None and \ not _IsNSPrefixConnectableAPICompliant( \ schemaPropertyNSPrefixOverride))
636   Вызывает Tf.RaiseRuntimeError("Presence of (%s) output parameters contradicts " \ "the presence of schemaPropertyNSPrefixOverride (\"%s\"), as it " \ "is illegal for non-connectable nodes to contain output " \ "parameters, or shader nodes' outputs to not have the \"outputs\"" \ "namespace prefix." %(len(sdrNode.GetShaderOutputNames()), \ schemaPropertyNSPrefixOverride))
643 Если (schemaBaseProvidesConnectability and \ schemaPropertyNSPrefixOverride is not None and \ not _IsNSPrefixConnectableAPICompliant( \ schemaPropertyNSPrefixOverride))
647   Вызывает Tf.Warn("Node %s provides UsdShade-Connectability as it derives from " \ "%s, schemaPropertyNSPrefixOverride \"%s\" will not be used." \ %(schemaName, schemaBase, schemaPropertyNSPrefixOverride))
652   Записывает в schemaPropertyNSPrefixOverride значение "inputs"
654 Записывает в primSpec значение schemaLayer.GetPrimAtPath(schemaName)
656 Если (primSpec)
659   Если primSpec.nameParent
660     Операция — del primSpec.nameParent.nameChildren[primSpec.name]
661   Иначе
662     Операция — del primSpec.nameRoot.nameChildren[primSpec.name]
664 Записывает в primSpec значение Sdf.PrimSpec(schemaLayer, schemaName, Sdf.SpecifierClass, "" if isAPI else schemaName)
667 Записывает в primSpec.inheritPathList.explicitItems значение ["/" + schemaBase]
669 Записывает в primSpecCustomData значение {}
670 Если isAPI
671   Записывает в primSpecCustomData["apiSchemaType"] значение schemaKind
672 Если tfTypeNameSuffix
677   Записывает в primSpecCustomData["className"] значение tfTypeNameSuffix
679 Если apiSchemaAutoApplyTo
680   Обновляет primSpecCustomData['apiSchemaAutoApplyTo'] операцией = \ с Vt.TokenArray(apiSchemaAutoApplyTo)
682 Если apiSchemaCanOnlyApplyTo
683   Обновляет primSpecCustomData['apiSchemaCanOnlyApplyTo'] операцией = \ с Vt.TokenArray(apiSchemaCanOnlyApplyTo)
686 Если providesUsdShadeConnectableAPIBehavior
687   Записывает в extraPlugInfo значение { SchemaDefiningKeys.PROVIDES_USD_SHADE_CONNECTABLE_API_BEHAVIOR \ : True }
691   Цикл — for propKey in [SchemaDefiningKeys.IS_USD_SHADE_CONTAINER, \ SchemaDefiningKeys.REQUIRES_USD_SHADE_ENCAPSULATION]
693     Если propKey in sdrNodeMetadata
697       Записывает в propValue значение StringToBool(sdrNodeMetadata[propKey])
698       Записывает в extraPlugInfo[propKey] значение bool(propValue)
700   Записывает в primSpecCustomData['extraPlugInfo'] значение extraPlugInfo
702 Записывает в primSpec.customData значение primSpecCustomData
704 Записывает в doc значение sdrNode.GetHelp()
705 Если doc != ""
706   Вызывает _SetSchemaUserDocFields(primSpec, doc)
713 Записывает в delegate значение UsdUtils.CoalescingDiagnosticDelegate()
714 Записывает в stage значение Usd.Stage.Open(schemaLayer)
715 Операция — del delegate
717 Если not stage
718   Вызывает Tf.RaiseCodingError( "Failed to open schema layer '%s' on a stage" \ % schemaLayer.identifier)
723 Записывает в nodePrim значение stage.GetPrimAtPath(primSpec.path)
724 Если not nodePrim
725   Вызывает Tf.RaiseCodingError( "Failed to find composed node prim '%s'" % primSpec.name)
728 Записывает в primHints значение UsdUI.PrimHints(nodePrim)
729 Цикл — for page in sdrNode.GetOpenPages()
730   Вызывает primHints.SetDisplayGroupExpanded(page, True)
734 Записывает в primDefForAttrPruning значение None
735 Если apiSchemasForAttrPruning
736   Записывает в primDefForAttrPruning значение usdSchemaReg.BuildComposedPrimDefinition( typedSchemaForAttrPruning, apiSchemasForAttrPruning)
738 Иначе
739   Обновляет primDefForAttrPruning операцией = \ с usdSchemaReg.FindConcretePrimDefinition(typedSchemaForAttrPruning)
745 Записывает в propOrder значение []
753 Записывает в attrsWithShownIf значение []
754 Записывает в attrRenames значение {}
756 Вложенное определение — def _recordAttrInfo(attrName, sdrProp):
768 Цикл — for propName in sdrNode.GetShaderInputNames()
769   Записывает в sdrProp значение sdrNode.GetShaderInput(propName)
770   Записывает в attrName значение _CreateAttrSpecFromNodeAttribute( primSpec, sdrProp, stage, primDefForAttrPruning, schemaPropertyNSPrefixOverride)
773   Если attrName
774     Вызывает _recordAttrInfo(attrName, sdrProp)
778 Цикл — for propName in sdrNode.GetShaderOutputNames()
779   Записывает в sdrProp значение sdrNode.GetShaderOutput(propName)
780   Записывает в attrName значение _CreateAttrSpecFromNodeAttribute( primSpec, sdrProp, stage, primDefForAttrPruning, UsdShade.Tokens.outputs[:-1], False)
783   Если attrName
784     Вызывает _recordAttrInfo(attrName, sdrProp)
788 Цикл — for attr in attrsWithShownIf
789   Записывает в attrHints значение UsdUI.AttributeHints(attr)
790   Если attrHints
793     Вызывает attrHints.SetShownIf( UsdUtils._BooleanExpressionRenameVariables( attrHints.GetShownIf(), attrRenames))
797 Записывает в pagesShownIf значение sdrNode.GetPagesShownIf()
798 Цикл — for page, expr in pagesShownIf.items(): # XXX: Ditto above
800   Обновляет pagesShownIf[page] операцией = \ с UsdUtils._BooleanExpressionRenameVariables(expr, attrRenames)
803 Если pagesShownIf
804   Вызывает primHints.SetDisplayGroupsShownIf(pagesShownIf)
808 Если (isTyped or isAPI) and propOrder
809   Записывает в primSpec.propertyOrder значение propOrder
812 Если (schemaBaseProvidesConnectability or \ schemaPropertyNSPrefixOverride is None or \ _IsNSPrefixConnectableAPICompliant(schemaPropertyNSPrefixOverride))
818   Записывает в sdrRegistry значение Sdr.Registry()
819   Записывает в shaderNodesForShaderIdAttrs значение [ node for node in sdrRegistry.GetShaderNodesByIdentifier( sdrNode.GetIdentifier())]
822   Записывает в shaderIdAttrNames значение set()
823   Цикл — for node in shaderNodesForShaderIdAttrs
825     Вызывает shaderIdAttrNames.add(Sdf.Path.JoinIdentifier( \ [renderContext, node.GetContext(), PropertyDefiningKeys.SHADER_ID]))
829   Цикл — for shaderIdAttrName in shaderIdAttrNames
830     Записывает в shaderIdAttrSpec значение Sdf.AttributeSpec(primSpec, shaderIdAttrName, Sdf.ValueTypeNames.Token, Sdf.VariabilityUniform)
835     Обновляет shaderIdAttrSpec.displayGroup операцией = \ с PropertyDefiningKeys.INTERNAL_DISPLAY_GROUP
841     Записывает в shaderIdAttrSpec.default значение sdrNode.GetIdentifier()
844 Обновляет schemaBasePrimDefinition операцией = \ с Usd.SchemaRegistry().FindConcretePrimDefinition(schemaBase)
846 Если schemaBasePrimDefinition and \ SchemaDefiningMiscConstants.NodeDefAPI in \ schemaBasePrimDefinition.GetAppliedAPISchemas()
849   Записывает в infoIdAttrSpec значение Sdf.AttributeSpec(primSpec, \ UsdShade.Tokens.infoId, Sdf.ValueTypeNames.Token, \ Sdf.VariabilityUniform)
852   Записывает в infoIdAttrSpec.default значение nodeIdentifier
854 Вызывает schemaLayer.Save()
```

<a id="sym-2112075"></a>

## UpdateSchemaWithSdrNode::_recordAttrInfo

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/updateSchemaWithSdrNode.py, строка 756 · function

```
UpdateSchemaWithSdrNode::_recordAttrInfo(attrName, sdrProp)
```

AST · строки 756–765

```
757 Вызывает propOrder.append(attrName)
758 Записывает в attrRenames[sdrProp.GetName()] значение attrName
760 Записывает в attr значение stage.GetAttributeAtPath( primSpec.path.AppendProperty(attrName))
762 Записывает в attrHints значение UsdUI.AttributeHints(attr)
764 Если attrHints and attrHints.GetShownIf()
765   Вызывает attrsWithShownIf.append(attr)
```

<a id="sym-2112076"></a>

## _Print

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/usdzUtils.py, строка 20 · function

```
_Print(msg)
```

AST · строки 20–21

```
21 Вызывает print(msg)
```

<a id="sym-2112077"></a>

## _Err

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/usdzUtils.py, строка 23 · function

```
_Err(msg)
```

AST · строки 23–24

```
24 Вызывает sys.stderr.write(msg + '\n')
```

<a id="sym-2112078"></a>

## _AllowedUsdzExtensions

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/usdzUtils.py, строка 26 · function

```
_AllowedUsdzExtensions()
```

AST · строки 26–27

```
27 Возвращает [".usdz"]
```

<a id="sym-2112079"></a>

## _AllowedUsdExtensions

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/usdzUtils.py, строка 29 · function

```
_AllowedUsdExtensions()
```

AST · строки 29–30

```
30 Возвращает [".usd", ".usda", ".usdc"]
```

<a id="sym-2112080"></a>

## ExtractUsdzPackage

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/usdzUtils.py, строка 32 · function

```
ExtractUsdzPackage(usdzFile, extractDir, recurse, verbose, force)
```

AST · строки 32–81

```
33 Операция — """
    Given a usdz package usdzFile, extracts the contents of the archive under
    the extractDir directory. Since usdz packages can contain other usdz
    packages, recurse flag can be used to extract the nested structure
    appropriately.
    """
39 Если (not usdzFile.endswith('.usdz'))
40   Вызывает _Print("\'%s\' does not have .usdz extension" % usdzFile)
41   Возвращает False
43 Если (not os.path.exists(usdzFile))
44   Вызывает _Print("usdz file \'%s\' does not exist." % usdzFile)
46 Если (not extractDir)
47   Вызывает _Print("No extract dir specified")
48   Возвращает False
50 Если force and os.path.isdir(os.path.abspath(extractDir))
51   Вызывает shutil.rmtree(os.path.abspath(extractDir))
53 Если os.path.isdir(extractDir)
54   Вызывает _Print("Extract Dir: \'%s\' already exists." % extractDir)
55   Возвращает False
57 Вложенное определение — def _ExtractZip(zipFile, extractedDir, recurse, verbose):
75 Записывает в tmpExtractPath значение tempfile.mkdtemp()
76 Защищённый блок — try
77   Вызывает _ExtractZip(usdzFile, tmpExtractPath, recurse, verbose)
78   Вызывает shutil.move(os.path.abspath(tmpExtractPath), os.path.abspath(extractDir))
79   Обработчик исключения — except
80     Вызывает shutil.rmtree(tmpExtractPath)
81 Возвращает True
```

<a id="sym-2112081"></a>

## ExtractUsdzPackage::_ExtractZip

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/usdzUtils.py, строка 57 · function

```
ExtractUsdzPackage::_ExtractZip(zipFile, extractedDir, recurse, verbose)
```

AST · строки 57–70

```
58 В контексте — with zipfile.ZipFile(zipFile) as usdzArchive
59   Если verbose
60     Вызывает _Print("Extracting usdz file \'%s\' to \'%s\'" \ %(zipFile, extractedDir))
62   Вызывает usdzArchive.extractall(extractedDir)
63   Если recurse
64     Цикл — for item in os.listdir(extractedDir)
65       Если item.endswith('.usdz')
66         Вызывает _Print("Extracting item \'%s\'." %item)
67         Записывает в itemPath значение os.path.join(extractedDir, item)
68         Вызывает _ExtractZip(itemPath, os.path.splitext(itemPath)[0], recurse, verbose)
70         Вызывает os.remove(os.path.abspath(itemPath))
```

<a id="sym-2112082"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/usdzUtils.py, строка 92 · function

```
__init__(self, usdzFile, verbose, parentDir=None)
```

AST · строки 92–107

```
96 Если parentDir
97   Записывает в self._tmpDir значение None
98 Иначе
99   Записывает в self._tmpDir значение tempfile.mkdtemp()
100 Записывает в usdzFileDir значение os.path.splitext(usdzFile)[0]
101 Записывает в self.extractDir значение os.path.join(parentDir, usdzFileDir) if parentDir \ else os.path.join(self._tmpDir, usdzFileDir)
103 Записывает в self.usdzFile значение os.path.abspath(usdzFile)
104 Записывает в self.verbose значение verbose
105 Если self.verbose
106   Вызывает _Print("Initializing UsdzAssetIterator for (%s) with (%s) temp " \ "extract dir" %(self.usdzFile, self.extractDir))
```

<a id="sym-2112083"></a>

## _ExtractedFiles

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/usdzUtils.py, строка 109 · function

```
_ExtractedFiles(self)
```

AST · строки 109–112

```
110 Возвращает [os.path.relpath(os.path.join(root, f), self.extractDir) \ for root, dirs, files in os.walk(self.extractDir) \ for f in files]
```

<a id="sym-2112084"></a>

## _CreateUsdzPackage

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/usdzUtils.py, строка 116 · function

```
_CreateUsdzPackage(usdzFile, filesToAdd, verbose)
```

AST · строки 116–134

```
117 Если (not usdzFile.endswith('.usdz'))
118   Возвращает False
120 Операция — from pxr import Sdf, Tf
121 В контексте — with Sdf.ZipFileWriter.CreateNew(usdzFile) as usdzWriter: # Note that any exception raised here will result in ZipFileWriter's # exit discarding the usdzFile.
124   Цикл — for f in filesToAdd
125     Если verbose
126       Вызывает print('.. adding: %s' % f)
127     Защищённый блок — try
128       Вызывает usdzWriter.AddFile(f)
129       Обработчик исключения — except Tf.ErrorException as e
130         Вызывает _Err('CreateUsdzPackage failed to add file \'%s\' to ' 'package. Discarding package.' % f)
133         Выбрасывает исключение — raise
134   Возвращает True
```

<a id="sym-2112085"></a>

## __enter__

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/usdzUtils.py, строка 136 · function

```
__enter__(self)
```

AST · строки 136–140

```
138 Вызывает ExtractUsdzPackage(self.usdzFile, self.extractDir, False, self.verbose, True)
140 Возвращает self
```

<a id="sym-2112086"></a>

## __exit__

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/usdzUtils.py, строка 142 · function

```
__exit__(self, excType, excVal, excTB)
```

AST · строки 142–163

```
144 Операция — from pxr import Tf
146 Если not os.path.exists(self.extractDir)
147   Завершает вызов без значения
148 Записывает в restoreDir значение os.getcwd()
149 Вызывает os.chdir(self.extractDir)
150 Записывает в filesToAdd значение self._ExtractedFiles()
151 Если self.verbose
152   Вызывает _Print("Packing files [%s] in (%s) directory as (%s) usdz " \ "package." %(", ".join(filesToAdd), self.extractDir, self.usdzFile))
156 Защищённый блок — try
157   Если excType is None
158     Вызывает UsdzAssetIterator._CreateUsdzPackage( self.usdzFile, filesToAdd, self.verbose)
160 finally
162   Вызывает os.chdir(restoreDir)
163   Вызывает shutil.rmtree(self.extractDir)
```

<a id="sym-2112087"></a>

## UsdAssets

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/usdzUtils.py, строка 165 · function

```
UsdAssets(self)
```

AST · строки 165–190

```
166 Операция — """
    Generator for UsdAssets respecting nested usdz assets.
    """
169 Если not os.path.exists(self.extractDir)
170   Передаёт управление итератору — yield
171   Завершает вызов без значения
173 Записывает в allowedExtensions значение _AllowedUsdzExtensions() + _AllowedUsdExtensions()
174 Записывает в extractedFiles значение [f for f in self._ExtractedFiles() if \ os.path.splitext(f)[1] in allowedExtensions]
176 Записывает в restoreDir значение os.getcwd()
177 Вызывает os.chdir(self.extractDir)
178 Цикл — for extractedFile in extractedFiles
179   Если os.path.splitext(extractedFile)[1] in _AllowedUsdzExtensions()
180     Если self.verbose
181       Вызывает _Print("Iterating nested usdz asset: %s" %extractedFile)
183     В контексте — with UsdzAssetIterator(extractedFile, self.verbose, self.extractDir) as nestedUsdz
185       Передаёт управление итератору — yield from nestedUsdz.UsdAssets()
186   Иначе
187     Если self.verbose
188       Вызывает _Print("Iterating usd asset: %s" %extractedFile)
189     Передаёт управление итератору — yield extractedFile
190 Вызывает os.chdir(restoreDir)
```

<a id="sym-2112088"></a>

## AllAssets

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/UsdUtils/usdzUtils.py, строка 192 · function

```
AllAssets(self)
```

AST · строки 192–215

```
193 Операция — """
    Generator for all assets packed in the usdz package, respecting nested
    usdz assets.
    """
197 Если not os.path.exists(self.extractDir)
198   Передаёт управление итератору — yield
199   Завершает вызов без значения
201 Записывает в extractedFiles значение self._ExtractedFiles()
202 Записывает в restoreDir значение os.getcwd()
203 Вызывает os.chdir(self.extractDir)
204 Цикл — for extractedFile in extractedFiles
205   Если os.path.splitext(extractedFile)[1] in _AllowedUsdzExtensions()
206     Если self.verbose
207       Вызывает _Print("Iterating nested usdz asset: %s" %extractedFile)
208     В контексте — with UsdzAssetIterator(extractedFile, self.verbose, self.extractDir) as nestedUsdz
210       Передаёт управление итератору — yield from nestedUsdz.AllAssets()
211   Иначе
212     Если self.verbose
213       Вызывает _Print("Iterating usd asset: %s" %extractedFile)
214     Передаёт управление итератору — yield extractedFile
215 Вызывает os.chdir(restoreDir)
```

<a id="sym-2112089"></a>

## _CopyArrayFromBufferFuncs

Plugins/Runtime/USDCore/Content/Python/Lib/Mac/site-packages/pxr/Vt/__init__.py, строка 20 · function

```
_CopyArrayFromBufferFuncs(moduleContents)
```

AST · строки 20–31

```
21 Записывает в funcs значение dict([(key, val) for (key, val) in moduleContents.items() if key.endswith('FromBuffer')])
23 Записывает в classes значение dict([(key, val) for (key, val) in moduleContents.items() if key.endswith('Array') and isinstance(val, type)])
26 Цикл — for funcName, func in funcs.items()
27   Записывает в className значение funcName[:-len('FromBuffer')]
28   Записывает в cls значение classes.get(className)
29   Если cls
30     Вызывает setattr(cls, 'FromBuffer', staticmethod(func))
31     Вызывает setattr(cls, 'FromNumpy', staticmethod(func))
```

<a id="sym-2112090"></a>

## _TestPrimIndex

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Pcp/__init__.py, строка 13 · function

```
_TestPrimIndex(primIndex, expected)
```

AST · строки 13–73

```
14 Операция — '''Generator for verifying the expected structure and
    values throughout the given prim index.

    The "expected" parameter is a list that mirrors the tree
    structure of the prim index:

    expected  : [nodeEntry]
    nodeEntry : (tuple of arbitrary data), [nodeEntry, ...]

    The first item in a nodeEntry is a tuple of arbitrary data
    associated with a node in the prim index. The second item is
    a list of nodeEntries corresponding to the children of that
    node.

    This generator will visit each node in the prim index and
    yield the node and the associated data tuple.

    For example:

    expected = [
        (Pcp.ArcTypeRoot, "/Root"), [
            (Pcp.ArcTypeReference, "/Ref1"), [],
            (Pcp.ArcTypeReference, "/Ref2"), []
        ]
    ]

    for node, entry in Pcp._TestPrimIndex(primIndex, expected):
        assert node.arcType == entry.arcType
        assert node.path == entry.path

    '''
45 Вложенное определение — def _recurse(node, expected):
73 Передаёт управление итератору — yield from _recurse(primIndex.rootNode, expected)
```

<a id="sym-2112091"></a>

## _TestPrimIndex::_recurse

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Pcp/__init__.py, строка 45 · function

```
_TestPrimIndex::_recurse(node, expected)
```

AST · строки 45–71

```
46 Защищённый блок — try
47   Передаёт управление итератору — yield node, expected[0]
48   Обработчик исключения — except IndexError as e
49     Выбрасывает исключение — raise RuntimeError( "No entry in expected corresponding to node {}" .format(node.site)) from e
53 Если len(expected[1]) % 2 != 0
54   Выбрасывает исключение — raise RuntimeError( "Invalid children list. Each element in the list " "must be a tuple of node data followed by another list")
58 Записывает в numExpectedChildren значение len(expected[1]) // 2
59 Если len(node.children) != numExpectedChildren
60   Выбрасывает исключение — raise RuntimeError( "Expected {} children but have {} for node {}" .format(numExpectedChildren, len(node.children), node.site))
64 Цикл — for idx, n in enumerate(node.children)
65   Защищённый блок — try
66     Записывает в expectedSubtree значение expected[1][(idx*2):(idx*2)+2]
67     Обработчик исключения — except IndexError as e
68       Выбрасывает исключение — raise RuntimeError( "No entry in expected corresponding to node {}" .format(n.site)) from e
71   Передаёт управление итератору — yield from _recurse(n, expectedSubtree)
```

<a id="sym-2112092"></a>

## Find

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Sdf/__init__.py, строка 11 · function

```
Find(layerFileName, scenePath=None)
```

AST · строки 11–23

```
12 Операция — '''Find(layerFileName, scenePath) -> object

layerFileName: string
scenePath: Path

If given a single string argument, returns the layer with 
the given filename.  If given two arguments (a string and a Path), finds 
the layer with the given filename and returns the scene object 
within it at the given path.'''
21 Записывает в layer значение Layer.Find(layerFileName)
22 Если (scenePath is None)
22   Возвращает layer
23 Возвращает layer.GetObjectAtPath(scenePath)
```

<a id="sym-2112093"></a>

## _PathElemsToPrefixes

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Sdf/__init__.py, строка 27 · function

```
_PathElemsToPrefixes(absolute, elements, numPrefixes=0)
```

AST · строки 27–70

```
29 Записывает в prefixes значение []
31 Записывает в string значение "/" if absolute else ""
33 Записывает в lastElemWasDotDot значение False
34 Записывает в didFirst значение False
36 Цикл — for elem in elements
37   Если elem == Path.parentPathElement
39     Если didFirst
40       Записывает в string значение string + "/"
41     Иначе
42       Записывает в didFirst значение True
43     Записывает в string значение string + elem
44     Вызывает prefixes.append(Path(string))
45     Записывает в lastElemWasDotDot значение True
46   Иначе, если elem[0] == "."
48     Если lastElemWasDotDot
49       Записывает в string значение string + "/"
50     Записывает в string значение string + elem
51     Вызывает prefixes.append(Path(string))
52     Записывает в lastElemWasDotDot значение False
53   Иначе, если elem[0] == "["
55     Записывает в string значение string + elem
56     Вызывает prefixes.append(Path(string))
57     Записывает в lastElemWasDotDot значение False
58   Иначе
59     Если didFirst
60       Записывает в string значение string + "/"
61     Иначе
62       Записывает в didFirst значение True
63     Записывает в string значение string + elem
64     Вызывает prefixes.append(Path(string))
65     Записывает в lastElemWasDotDot значение False
67 Если not string
68   Возвращает []
70 Возвращает prefixes if numPrefixes == 0 else prefixes[-numPrefixes:]
```

<a id="sym-2112094"></a>

## IsNodeOSL

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Sdr/shaderParserTestUtils.py, строка 22 · function

```
IsNodeOSL(node)
```

AST · строки 22–27

```
23 Операция — """
    Determines if the given node has an OSL source type.
    """
27 Возвращает node.GetSourceType() == "OSL"
```

<a id="sym-2112095"></a>

## GetType

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Sdr/shaderParserTestUtils.py, строка 30 · function

```
GetType(property)
```

AST · строки 30–38

```
31 Операция — """
    Given a property (SdrShaderProperty), return the SdfValueTypeName type.
    """
34 Записывает в sdfTypeIndicator значение property.GetTypeAsSdfType()
35 Записывает в sdfValueTypeName значение sdfTypeIndicator.GetSdfType()
36 Записывает в tfType значение sdfValueTypeName.type
38 Возвращает tfType
```

<a id="sym-2112096"></a>

## TestBasicProperties

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Sdr/shaderParserTestUtils.py, строка 40 · function

```
TestBasicProperties(node)
```

AST · строки 40–117

```
41 Операция — """
    Test the correctness of the properties on the specified node (only the
    non-shading-specific aspects).
    """
46 Записывает в isOSL значение IsNodeOSL(node)
50 Записывает в metadata значение { "widget": "number", "label": "inputA label", "page": "inputs1", "open" : "1", "help": "inputA help message", "uncategorized": "1" }
59 Если not isOSL
60   Записывает в metadata["name"] значение "inputA"
61   Записывает в metadata["default"] значение "0.0"
62   Записывает в metadata["type"] значение "float"
63   Операция — del metadata["open"]
67 Записывает в properties значение { "inputA": node.GetShaderInput("inputA"), "inputB": node.GetShaderInput("inputB"), "inputC": node.GetShaderInput("inputC"), "inputD": node.GetShaderInput("inputD"), "inputF2": node.GetShaderInput("inputF2"), "inputStrArray": node.GetShaderInput("inputStrArray"), "inputArrayWithTuples": node.GetShaderInput("inputArrayWithTuples"), "resultF": node.GetShaderOutput("resultF"), "resultI": node.GetShaderOutput("resultI"), }
79 Операция — assert properties["inputA"].GetName() == "inputA"
80 Операция — assert properties["inputA"].GetType() == "float"
81 Операция — assert properties["inputA"].GetDefaultValue() == 0.0
82 Операция — assert not properties["inputA"].IsOutput()
83 Операция — assert not properties["inputA"].IsArray()
84 Операция — assert not properties["inputA"].IsDynamicArray()
85 Операция — assert properties["inputA"].GetArraySize() == 0
86 Операция — assert properties["inputA"].GetTupleSize() == 0
87 Операция — assert properties["inputA"].GetInfoString() == "inputA (type: 'float'); input"
88 Операция — assert properties["inputA"].IsConnectable()
89 Операция — assert properties["inputA"].CanConnectTo(properties["resultF"])
90 Операция — assert not properties["inputA"].CanConnectTo(properties["resultI"])
91 Операция — assert properties["inputA"].GetMetadata() == metadata
97 Операция — assert properties["inputD"].IsDynamicArray()
98 Операция — assert properties["inputD"].GetArraySize() == 1 if isOSL else -1
99 Операция — assert properties["inputD"].GetTupleSize() == 0
100 Операция — assert properties["inputD"].IsArray()
101 Операция — assert list(properties["inputD"].GetDefaultValue()) == [1]
103 Операция — assert not properties["inputF2"].IsDynamicArray()
104 Операция — assert properties["inputF2"].GetArraySize() == 2
105 Операция — assert properties["inputD"].GetTupleSize() == 0
106 Операция — assert properties["inputF2"].IsArray()
107 Операция — assert not properties["inputF2"].IsConnectable()
108 Операция — assert list(properties["inputF2"].GetDefaultValue()) == [1.0, 2.0]
110 Операция — assert properties["inputStrArray"].GetArraySize() == 4
111 Операция — assert properties["inputStrArray"].GetTupleSize() == 0
112 Операция — assert list(properties["inputStrArray"].GetDefaultValue()) == \ ["test", "string", "array", "values"]
115 Операция — assert properties["inputArrayWithTuples"].GetArraySize() == 8
116 Операция — assert properties["inputArrayWithTuples"].GetTupleSize() == 2
117 Операция — assert properties["inputArrayWithTuples"].IsArray()
```

<a id="sym-2112097"></a>

## TestShadingProperties

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Sdr/shaderParserTestUtils.py, строка 119 · function

```
TestShadingProperties(node)
```

AST · строки 119–249

```
120 Операция — """
    Test the correctness of the properties on the specified node (only the
    shading-specific aspects).
    """
125 Записывает в isOSL значение IsNodeOSL(node)
127 Записывает в properties значение { "inputA": node.GetShaderInput("inputA"), "inputB": node.GetShaderInput("inputB"), "inputC": node.GetShaderInput("inputC"), "inputD": node.GetShaderInput("inputD"), "inputF2": node.GetShaderInput("inputF2"), "inputF3": node.GetShaderInput("inputF3"), "inputF4": node.GetShaderInput("inputF4"), "inputF5": node.GetShaderInput("inputF5"), "inputInterp": node.GetShaderInput("inputInterp"), "inputOptions": node.GetShaderInput("inputOptions"), "inputPoint": node.GetShaderInput("inputPoint"), "inputNormal": node.GetShaderInput("inputNormal"), "inputStruct": node.GetShaderInput("inputStruct"), "inputAssetIdentifier": node.GetShaderInput("inputAssetIdentifier"), "resultF": node.GetShaderOutput("resultF"), "resultF2": node.GetShaderOutput("resultF2"), "resultF3": node.GetShaderOutput("resultF3"), "resultI": node.GetShaderOutput("resultI"), "vstruct1": node.GetShaderOutput("vstruct1"), "vstruct1_bump": node.GetShaderOutput("vstruct1_bump"), "outputPoint": node.GetShaderOutput("outputPoint"), "outputNormal": node.GetShaderOutput("outputNormal"), "outputColor": node.GetShaderOutput("outputColor"), "outputVector": node.GetShaderOutput("outputVector"), }
154 Записывает в hints значение { "uncategorized": "1", "open": "1" } if isOSL else \ { "uncategorized": "1", }
157 Операция — assert properties["inputA"].GetLabel() == "inputA label"
158 Операция — assert properties["inputA"].GetHelp() == "inputA help message"
159 Операция — assert properties["inputA"].GetPage() == "inputs1"
160 Операция — assert properties["inputA"].GetWidget() == "number"
161 Операция — assert properties["inputA"].GetHints() == hints
162 Операция — assert properties["inputA"].GetOptions() == []
163 Операция — assert properties["inputA"].GetVStructMemberOf() == ""
164 Операция — assert properties["inputA"].GetVStructMemberName() == ""
165 Операция — assert not properties["inputA"].IsVStructMember()
166 Операция — assert not properties["inputA"].IsVStruct()
167 Операция — assert properties["inputA"].IsConnectable()
168 Операция — assert properties["inputA"].GetValidConnectionTypes() == []
169 Операция — assert properties["inputA"].CanConnectTo(properties["resultF"])
170 Операция — assert not properties["inputA"].CanConnectTo(properties["resultI"])
175 Операция — assert set(properties["inputOptions"].GetOptions()) == { ("opt1", "opt1val"), ("opt2", "opt2val") }
180 Операция — assert set(properties["inputInterp"].GetOptions()) == { ("linear", ""), ("catmull-rom", ""), ("bspline", ""), ("constant", ""), }
190 Операция — assert properties["inputPoint"].CanConnectTo(properties["outputNormal"])
191 Операция — assert properties["inputNormal"].CanConnectTo(properties["outputPoint"])
192 Операция — assert properties["inputNormal"].CanConnectTo(properties["outputColor"])
193 Операция — assert properties["inputNormal"].CanConnectTo(properties["outputVector"])
194 Операция — assert properties["inputNormal"].CanConnectTo(properties["resultF3"])
195 Операция — assert properties["inputF2"].CanConnectTo(properties["resultF2"])
196 Операция — assert properties["inputD"].CanConnectTo(properties["resultI"])
197 Операция — assert not properties["inputNormal"].CanConnectTo(properties["resultF2"])
198 Операция — assert not properties["inputF4"].CanConnectTo(properties["resultF2"])
199 Операция — assert not properties["inputF2"].CanConnectTo(properties["resultF3"])
204 Записывает в expected_mappings значение {"inputB": (SdfTypes.Int, "int"), "inputF2": (SdfTypes.Float2, Sdr.PropertyTypes.Float), "inputF3": (SdfTypes.Float3, Sdr.PropertyTypes.Float), "inputF4": (SdfTypes.Float4, Sdr.PropertyTypes.Float), "inputF5": (SdfTypes.FloatArray, Sdr.PropertyTypes.Float), "inputStruct": (SdfTypes.Token, Sdr.PropertyTypes.Struct)}
216 Цикл — for prop, expected in expected_mappings.items()
217   Записывает в indicator значение properties[prop].GetTypeAsSdfType()
218   Операция — assert indicator.GetSdfType() == expected[0]
219   Операция — assert indicator.GetSdrType() == expected[1]
224 Операция — assert properties["inputAssetIdentifier"].IsAssetIdentifier()
225 Операция — assert not properties["inputOptions"].IsAssetIdentifier()
226 Записывает в indicator значение properties["inputAssetIdentifier"].GetTypeAsSdfType()
227 Операция — assert indicator.GetSdfType() == SdfTypes.Asset
228 Операция — assert indicator.GetSdrType() == Sdr.PropertyTypes.String
231 Если not isOSL
235   Операция — assert properties["vstruct1"].GetPage() == "VStructs:Nested"
236   Операция — assert properties["vstruct1_bump"].GetPage() == "VStructs:Nested:More"
241   Операция — assert properties["vstruct1"].IsVStruct()
242   Операция — assert properties["vstruct1"].GetVStructMemberOf() == ""
243   Операция — assert properties["vstruct1"].GetVStructMemberName() == ""
244   Операция — assert not properties["vstruct1"].IsVStructMember()
246   Операция — assert not properties["vstruct1_bump"].IsVStruct()
247   Операция — assert properties["vstruct1_bump"].GetVStructMemberOf() == "vstruct1"
248   Операция — assert properties["vstruct1_bump"].GetVStructMemberName() == "bump"
249   Операция — assert properties["vstruct1_bump"].IsVStructMember()
```

<a id="sym-2112098"></a>

## TestBasicNode

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Sdr/shaderParserTestUtils.py, строка 252 · function

```
TestBasicNode(node, nodeSourceType, nodeDefinitionURI, nodeImplementationURI)
```

AST · строки 252–346

```
253 Операция — """
    Test basic, non-shader-specific correctness on the specified node.
    """
264 Записывает в isOSL значение IsNodeOSL(node)
265 Записывает в nodeContext значение "OSL" if isOSL else "pattern"
269 Записывает в nodeName значение "TestNodeOSL" if isOSL else "TestNodeARGS"
270 Записывает в numOutputs значение 8 if isOSL else 10
271 Записывает в outputNames значение { "resultF", "resultF2", "resultF3", "resultI", "outputPoint", "outputNormal", "outputColor", "outputVector" }
275 Записывает в metadata значение { "category": "testing", "departments": "testDept", "help": "This is the test node", "label": "TestNodeLabel", "primvars": "primvar1|primvar2|primvar3|$primvarNamingProperty|" "$invalidPrimvarNamingProperty", "uncategorizedMetadata": "uncategorized" }
285 Если not isOSL
286   Вызывает metadata.pop("category")
287   Вызывает metadata.pop("label")
288   Вызывает metadata.pop("uncategorizedMetadata")
290   Вызывает outputNames.add("vstruct1")
291   Вызывает outputNames.add("vstruct1_bump")
294 Записывает в nodeInputs значение {propertyName: node.GetShaderInput(propertyName) for propertyName in node.GetShaderInputNames()}
297 Записывает в nodeOutputs значение {propertyName: node.GetShaderOutput(propertyName) for propertyName in node.GetShaderOutputNames()}
300 Операция — assert node.GetName() == nodeName
301 Операция — assert node.GetContext() == nodeContext
302 Операция — assert node.GetSourceType() == nodeSourceType
303 Операция — assert node.GetFamily() == ""
304 Операция — assert node.GetResolvedDefinitionURI() == nodeDefinitionURI
305 Операция — assert node.GetResolvedImplementationURI() == nodeImplementationURI
306 Операция — assert node.IsValid()
307 Операция — assert len(nodeInputs) == 18
308 Операция — assert len(nodeOutputs) == numOutputs
309 Операция — assert nodeInputs["inputA"] is not None
310 Операция — assert nodeInputs["inputB"] is not None
311 Операция — assert nodeInputs["inputC"] is not None
312 Операция — assert nodeInputs["inputD"] is not None
313 Операция — assert nodeInputs["inputF2"] is not None
314 Операция — assert nodeInputs["inputF3"] is not None
315 Операция — assert nodeInputs["inputF4"] is not None
316 Операция — assert nodeInputs["inputF5"] is not None
317 Операция — assert nodeInputs["inputInterp"] is not None
318 Операция — assert nodeInputs["inputOptions"] is not None
319 Операция — assert nodeInputs["inputPoint"] is not None
320 Операция — assert nodeInputs["inputNormal"] is not None
321 Операция — assert nodeInputs["inputArrayWithTuples"] is not None
322 Операция — assert nodeOutputs["resultF2"] is not None
323 Операция — assert nodeOutputs["resultI"] is not None
324 Операция — assert nodeOutputs["outputPoint"] is not None
325 Операция — assert nodeOutputs["outputNormal"] is not None
326 Операция — assert nodeOutputs["outputColor"] is not None
327 Операция — assert nodeOutputs["outputVector"] is not None
328 Вызывает print(set(node.GetShaderInputNames()))
329 Операция — assert set(node.GetShaderInputNames()) == { "inputA", "inputB", "inputC", "inputD", "inputF2", "inputF3", "inputF4", "inputF5", "inputInterp", "inputOptions", "inputPoint", "inputNormal", "inputStruct", "inputAssetIdentifier", "primvarNamingProperty", "invalidPrimvarNamingProperty", "inputStrArray", "inputArrayWithTuples" }
335 Операция — assert set(node.GetShaderOutputNames()) == outputNames
340 Записывает в nodeMetadata значение node.GetMetadata()
341 Цикл — for i,j in metadata.items()
342   Операция — assert i in nodeMetadata
343   Операция — assert nodeMetadata[i] == metadata[i]
346 Вызывает TestBasicProperties(node)
```

<a id="sym-2112099"></a>

## TestShaderSpecificNode

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Sdr/shaderParserTestUtils.py, строка 349 · function

```
TestShaderSpecificNode(node)
```

AST · строки 349–422

```
350 Операция — """
    Test shader-specific correctness on the specified node.
    """
354 Записывает в isOSL значение IsNodeOSL(node)
358 Записывает в numOutputs значение 8 if isOSL else 10
359 Записывает в label значение "TestNodeLabel" if isOSL else ""
360 Записывает в category значение "testing" if isOSL else ""
361 Записывает в vstructNames значение [] if isOSL else ["vstruct1"]
362 Записывает в pages значение {"", "inputs1", "inputs2", "results"} if isOSL else \ {"", "inputs1", "inputs2", "results", "VStructs:Nested", "VStructs:Nested:More"}
365 Записывает в openPages значение {"inputs1", "results"} if isOSL else \ {"inputs1", "VStructs", "VStructs:Nested"}
369 Записывает в shaderInputs значение {propertyName: node.GetShaderInput(propertyName) for propertyName in node.GetShaderInputNames()}
372 Записывает в shaderOutputs значение {propertyName: node.GetShaderOutput(propertyName) for propertyName in node.GetShaderOutputNames()}
375 Операция — assert len(shaderInputs) == 18
376 Операция — assert len(shaderOutputs) == numOutputs
377 Операция — assert shaderInputs["inputA"] is not None
378 Операция — assert shaderInputs["inputB"] is not None
379 Операция — assert shaderInputs["inputC"] is not None
380 Операция — assert shaderInputs["inputD"] is not None
381 Операция — assert shaderInputs["inputF2"] is not None
382 Операция — assert shaderInputs["inputF3"] is not None
383 Операция — assert shaderInputs["inputF4"] is not None
384 Операция — assert shaderInputs["inputF5"] is not None
385 Операция — assert shaderInputs["inputInterp"] is not None
386 Операция — assert shaderInputs["inputOptions"] is not None
387 Операция — assert shaderInputs["inputPoint"] is not None
388 Операция — assert shaderInputs["inputNormal"] is not None
389 Операция — assert shaderInputs["inputArrayWithTuples"] is not None
390 Операция — assert shaderOutputs["resultF"] is not None
391 Операция — assert shaderOutputs["resultF2"] is not None
392 Операция — assert shaderOutputs["resultF3"] is not None
393 Операция — assert shaderOutputs["resultI"] is not None
394 Операция — assert shaderOutputs["outputPoint"] is not None
395 Операция — assert shaderOutputs["outputNormal"] is not None
396 Операция — assert shaderOutputs["outputColor"] is not None
397 Операция — assert shaderOutputs["outputVector"] is not None
398 Операция — assert node.GetLabel() == label
399 Операция — assert node.GetCategory() == category
400 Операция — assert node.GetHelp() == "This is the test node"
401 Операция — assert node.GetDepartments() == ["testDept"]
402 Операция — assert set(node.GetPages()) == pages
403 Операция — assert set(node.GetOpenPages()) == openPages
404 Операция — assert set(node.GetPrimvars()) == {"primvar1", "primvar2", "primvar3"}
405 Операция — assert set(node.GetAdditionalPrimvarProperties()) == {"primvarNamingProperty"}
406 Операция — assert set(node.GetPropertyNamesForPage("results")) == { "resultF", "resultF2", "resultF3", "resultI" }
409 Операция — assert set(node.GetPropertyNamesForPage("")) == { "outputPoint", "outputNormal", "outputColor", "outputVector" }
412 Операция — assert set(node.GetPropertyNamesForPage("inputs1")) == {"inputA"}
413 Операция — assert set(node.GetPropertyNamesForPage("inputs2")) == { "inputB", "inputC", "inputD", "inputF2", "inputF3", "inputF4", "inputF5", "inputInterp", "inputOptions", "inputPoint", "inputNormal", "inputStruct", "inputAssetIdentifier", "primvarNamingProperty", "invalidPrimvarNamingProperty", "inputStrArray", "inputArrayWithTuples" }
419 Операция — assert node.GetAllVstructNames() == vstructNames
422 Вызывает TestShadingProperties(node)
```

<a id="sym-2112100"></a>

## TestShaderPropertiesNode

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Sdr/shaderParserTestUtils.py, строка 425 · function

```
TestShaderPropertiesNode(node)
```

AST · строки 425–638

```
426 Операция — """
    Tests property correctness on the specified shader node, which must be
    one of the following pre-defined nodes:
    * 'TestShaderPropertiesNodeOSL'
    * 'TestShaderPropertiesNodeARGS'
    * 'TestShaderPropertiesNodeUSD'
    These pre-defined nodes have a property of every type that Sdr supports.

    Property correctness is defined as:
    * The shader property has the expected SdrPropertyType
    * The shader property has the expected SdfValueTypeName
    * If the shader property has a default value, the default value's type
      matches the shader property's type
    """
442 Записывает в allowedNodeNames значение ["TestShaderPropertiesNodeOSL", "TestShaderPropertiesNodeARGS", "TestShaderPropertiesNodeUSD"]
448 Операция — assert node.GetName() in allowedNodeNames
452 Если node.GetName() == "TestShaderPropertiesNodeOSL"
453   Операция — assert node.GetSourceType() == "OSL"
454 Иначе, если node.GetName() == "TestShaderPropertiesNodeARGS"
455   Операция — assert node.GetSourceType() == "RmanCpp"
456 Иначе, если node.GetName() == "TestShaderPropertiesNodeUSD"
457   Операция — assert node.GetSourceType() == "glslfx"
459 Записывает в nodeInputs значение {propertyName: node.GetShaderInput(propertyName) for propertyName in node.GetShaderInputNames()}
462 Записывает в nodeOutputs значение {propertyName: node.GetShaderOutput(propertyName) for propertyName in node.GetShaderOutputNames()}
470 Записывает в property значение nodeInputs["inputInt"]
471 Операция — assert property.GetType() == Sdr.PropertyTypes.Int
472 Операция — assert GetType(property) == Tf.Type.FindByName("int")
473 Операция — assert Sdr._ValidateProperty(node, property)
475 Записывает в property значение nodeInputs["inputString"]
476 Операция — assert property.GetType() == Sdr.PropertyTypes.String
477 Операция — assert GetType(property) == Tf.Type.FindByName("string")
478 Операция — assert Sdr._ValidateProperty(node, property)
480 Записывает в property значение nodeInputs["inputFloat"]
481 Операция — assert property.GetType() == Sdr.PropertyTypes.Float
482 Операция — assert GetType(property) == Tf.Type.FindByName("float")
483 Операция — assert Sdr._ValidateProperty(node, property)
485 Записывает в property значение nodeInputs["inputColor"]
486 Операция — assert property.GetType() == Sdr.PropertyTypes.Color
487 Операция — assert GetType(property) == Tf.Type.FindByName("GfVec3f")
488 Операция — assert Sdr._ValidateProperty(node, property)
490 Записывает в property значение nodeInputs["inputPoint"]
491 Операция — assert property.GetType() == Sdr.PropertyTypes.Point
492 Операция — assert GetType(property) == Tf.Type.FindByName("GfVec3f")
493 Операция — assert Sdr._ValidateProperty(node, property)
495 Записывает в property значение nodeInputs["inputNormal"]
496 Операция — assert property.GetType() == Sdr.PropertyTypes.Normal
497 Операция — assert GetType(property) == Tf.Type.FindByName("GfVec3f")
498 Операция — assert Sdr._ValidateProperty(node, property)
500 Записывает в property значение nodeInputs["inputVector"]
501 Операция — assert property.GetType() == Sdr.PropertyTypes.Vector
502 Операция — assert GetType(property) == Tf.Type.FindByName("GfVec3f")
503 Операция — assert Sdr._ValidateProperty(node, property)
505 Записывает в property значение nodeInputs["inputMatrix"]
506 Операция — assert property.GetType() == Sdr.PropertyTypes.Matrix
507 Операция — assert GetType(property) == Tf.Type.FindByName("GfMatrix4d")
508 Операция — assert Sdr._ValidateProperty(node, property)
510 Если node.GetName() != "TestShaderPropertiesNodeUSD"
515   Записывает в property значение nodeInputs["inputStruct"]
516   Операция — assert property.GetType() == Sdr.PropertyTypes.Struct
517   Операция — assert GetType(property) == Tf.Type.FindByName("TfToken")
518   Операция — assert Sdr._ValidateProperty(node, property)
520   Записывает в property значение nodeInputs["inputVstruct"]
521   Операция — assert property.GetType() == Sdr.PropertyTypes.Vstruct
522   Операция — assert GetType(property) == Tf.Type.FindByName("TfToken")
523   Операция — assert Sdr._ValidateProperty(node, property)
525 Записывает в property значение nodeInputs["inputIntArray"]
526 Операция — assert property.GetType() == Sdr.PropertyTypes.Int
527 Операция — assert GetType(property) == Tf.Type.FindByName("VtArray<int>")
528 Операция — assert Sdr._ValidateProperty(node, property)
530 Записывает в property значение nodeInputs["inputStringArray"]
531 Операция — assert property.GetType() == Sdr.PropertyTypes.String
532 Операция — assert GetType(property) == Tf.Type.FindByName("VtArray<string>")
533 Операция — assert Sdr._ValidateProperty(node, property)
535 Записывает в property значение nodeInputs["inputFloatArray"]
536 Операция — assert property.GetType() == Sdr.PropertyTypes.Float
537 Операция — assert GetType(property) == Tf.Type.FindByName("VtArray<float>")
538 Операция — assert Sdr._ValidateProperty(node, property)
540 Записывает в property значение nodeInputs["inputColorArray"]
541 Операция — assert property.GetType() == Sdr.PropertyTypes.Color
542 Операция — assert GetType(property) == Tf.Type.FindByName("VtArray<GfVec3f>")
543 Операция — assert Sdr._ValidateProperty(node, property)
545 Записывает в property значение nodeInputs["inputPointArray"]
546 Операция — assert property.GetType() == Sdr.PropertyTypes.Point
547 Операция — assert GetType(property) == Tf.Type.FindByName("VtArray<GfVec3f>")
548 Операция — assert Sdr._ValidateProperty(node, property)
550 Записывает в property значение nodeInputs["inputNormalArray"]
551 Операция — assert property.GetType() == Sdr.PropertyTypes.Normal
552 Операция — assert GetType(property) == Tf.Type.FindByName("VtArray<GfVec3f>")
553 Операция — assert Sdr._ValidateProperty(node, property)
555 Записывает в property значение nodeInputs["inputVectorArray"]
556 Операция — assert property.GetType() == Sdr.PropertyTypes.Vector
557 Операция — assert GetType(property) == Tf.Type.FindByName("VtArray<GfVec3f>")
558 Операция — assert Sdr._ValidateProperty(node, property)
560 Записывает в property значение nodeInputs["inputMatrixArray"]
561 Операция — assert property.GetType() == Sdr.PropertyTypes.Matrix
562 Операция — assert GetType(property) == Tf.Type.FindByName("VtArray<GfMatrix4d>")
563 Операция — assert Sdr._ValidateProperty(node, property)
565 Записывает в property значение nodeInputs["inputFloat2"]
566 Операция — assert property.GetType() == Sdr.PropertyTypes.Float
567 Операция — assert GetType(property) == Tf.Type.FindByName("GfVec2f")
568 Операция — assert Sdr._ValidateProperty(node, property)
570 Записывает в property значение nodeInputs["inputFloat3"]
571 Операция — assert property.GetType() == Sdr.PropertyTypes.Float
572 Операция — assert GetType(property) == Tf.Type.FindByName("GfVec3f")
573 Операция — assert Sdr._ValidateProperty(node, property)
575 Записывает в property значение nodeInputs["inputFloat4"]
576 Операция — assert property.GetType() == Sdr.PropertyTypes.Float
577 Операция — assert GetType(property) == Tf.Type.FindByName("GfVec4f")
578 Операция — assert Sdr._ValidateProperty(node, property)
580 Записывает в property значение nodeInputs["inputAsset"]
581 Операция — assert property.GetType() == Sdr.PropertyTypes.String
582 Операция — assert GetType(property) == Tf.Type.FindByName("SdfAssetPath")
583 Операция — assert Sdr._ValidateProperty(node, property)
585 Записывает в property значение nodeInputs["inputAssetArray"]
586 Операция — assert property.GetType() == Sdr.PropertyTypes.String
587 Операция — assert GetType(property) == Tf.Type.FindByName("VtArray<SdfAssetPath>")
588 Операция — assert Sdr._ValidateProperty(node, property)
590 Записывает в property значение nodeInputs["inputColorRoleNone"]
591 Операция — assert property.GetType() == Sdr.PropertyTypes.Float
592 Операция — assert GetType(property) == Tf.Type.FindByName("GfVec3f")
593 Операция — assert Sdr._ValidateProperty(node, property)
595 Записывает в property значение nodeInputs["inputPointRoleNone"]
596 Операция — assert property.GetType() == Sdr.PropertyTypes.Float
597 Операция — assert GetType(property) == Tf.Type.FindByName("GfVec3f")
598 Операция — assert Sdr._ValidateProperty(node, property)
600 Записывает в property значение nodeInputs["inputNormalRoleNone"]
601 Операция — assert property.GetType() == Sdr.PropertyTypes.Float
602 Операция — assert GetType(property) == Tf.Type.FindByName("GfVec3f")
603 Операция — assert Sdr._ValidateProperty(node, property)
605 Записывает в property значение nodeInputs["inputVectorRoleNone"]
606 Операция — assert property.GetType() == Sdr.PropertyTypes.Float
607 Операция — assert GetType(property) == Tf.Type.FindByName("GfVec3f")
608 Операция — assert Sdr._ValidateProperty(node, property)
610 Записывает в property значение nodeOutputs["outputSurface"]
611 Операция — assert property.GetType() == Sdr.PropertyTypes.Terminal
612 Операция — assert GetType(property) == Tf.Type.FindByName("TfToken")
613 Операция — assert Sdr._ValidateProperty(node, property)
616 Записывает в property значение nodeInputs["normal"]
617 Операция — assert property.GetImplementationName() == "aliasedNormalInput"
618 Операция — assert Sdr._ValidateProperty(node, property)
620 Если node.GetName() != "TestShaderPropertiesNodeOSL" and \ node.GetName() != "TestShaderPropertiesNodeARGS"
624   Записывает в property значение nodeInputs["inputColor4"]
625   Операция — assert property.GetType() == Sdr.PropertyTypes.Color4
626   Операция — assert GetType(property) == Tf.Type.FindByName("GfVec4f")
627   Операция — assert Sdr._ValidateProperty(node, property)
630   Записывает в property значение nodeInputs["inputColor4Array"]
631   Операция — assert property.GetType() == Sdr.PropertyTypes.Color4
632   Операция — assert GetType(property) == Tf.Type.FindByName("VtArray<GfVec4f>")
633   Операция — assert Sdr._ValidateProperty(node, property)
635   Записывает в property значение nodeInputs["inputColor4RoleNone"]
636   Операция — assert property.GetType() == Sdr.PropertyTypes.Float
637   Операция — assert GetType(property) == Tf.Type.FindByName("GfVec4f")
638   Операция — assert Sdr._ValidateProperty(node, property)
```

<a id="sym-2112101"></a>

## WindowsImportWrapper

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Tf/__init__.py, строка 20 · function

```
WindowsImportWrapper()
```

AST · строки 20–53

```
21 Операция — import os
22 Записывает в dirs значение []
23 Записывает в import_paths значение os.getenv('PXR_USD_WINDOWS_DLL_PATH')
24 Если import_paths is None
25   Записывает в import_paths значение os.getenv('PATH', '')
40 Цикл — for path in reversed(import_paths.split(os.pathsep)): # Calling add_dll_directory raises an exception if paths don't # exist, or if you pass in dot
43   Если os.path.exists(path) and path != '.'
44     Записывает в abs_path значение os.path.abspath(path)
45     Вызывает dirs.append(os.add_dll_directory(abs_path))
48 Защищённый блок — try
49   Передаёт управление итератору — yield
50 finally
51   Цикл — for dll_dir in dirs
52     Вызывает dll_dir.close()
53 Операция — del os
```

<a id="sym-2112102"></a>

## __enter__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Tf/__init__.py, строка 57 · function

```
__enter__(self)
```

AST · строки 57–58

```
58 Операция — pass
```

<a id="sym-2112103"></a>

## __exit__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Tf/__init__.py, строка 59 · function

```
__exit__(self, exc_type, ex_val, exc_tb)
```

AST · строки 59–60

```
60 Операция — pass
```

<a id="sym-2112104"></a>

## PreparePythonModule

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Tf/__init__.py, строка 64 · function

```
PreparePythonModule(moduleName=None)
```

AST · строки 64–106

```
65 Операция — """Prepare an extension module at import time.  This will import the
    Python module associated with the caller's module (e.g. '_tf' for 'pxr.Tf')
    or the module with the specified moduleName and copy its contents into
    the caller's local namespace.

    Generally, this should only be called by the __init__.py script for a module
    upon loading a boost python module (generally '_libName.so')."""
72 Операция — import importlib
73 Операция — import inspect
74 Записывает в frame значение inspect.currentframe().f_back
75 Защищённый блок — try
76   Записывает в f_locals значение frame.f_locals
81   Если moduleName is None
82     Записывает в moduleName значение f_locals["__name__"].split(".")[-1]
83     Записывает в moduleName значение "_" + moduleName[0].lower() + moduleName[1:]
85   В контексте — with WindowsImportWrapper()
86     Записывает в module значение importlib.import_module( "." + moduleName, f_locals["__name__"])
89   Вызывает PrepareModule(module, f_locals)
90   Защищённый блок — try
91     Операция — del f_locals[moduleName]
92     Обработчик исключения — except KeyError
93       Операция — pass
95   Защищённый блок — try
96     Записывает в module значение importlib.import_module(".__DOC", f_locals["__name__"])
97     Вызывает module.Execute(f_locals)
98     Защищённый блок — try
99       Операция — del f_locals["__DOC"]
100       Обработчик исключения — except KeyError
101         Операция — pass
102     Обработчик исключения — except Exception
103       Операция — pass
105 finally
106   Операция — del frame
```

<a id="sym-2112105"></a>

## PrepareModule

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Tf/__init__.py, строка 108 · function

```
PrepareModule(module, result)
```

AST · строки 108–131

```
109 Операция — """PrepareModule(module, result) -- Prepare an extension module at import
    time.  Generally, this should only be called by the __init__.py script for a
    module upon loading a boost python module (generally '_libName.so')."""
113 Записывает в ignore значение frozenset(['__name__', '__package__', '__builtins__', '__doc__', '__file__', '__path__'])
115 Записывает в newModuleName значение result.get('__name__')
117 Цикл — for key, value in module.__dict__.items()
118   Если not key in ignore
119     Записывает в result[key] значение value
122     Если newModuleName and hasattr(value, '__module__')
123       Защищённый блок — try
124         Вызывает setattr(value, '__module__', newModuleName)
125         Обработчик исключения — except AttributeError as e: # The __module__ attribute of Boost.Python.function # objects is not writable, so we get this exception # a lot. Just ignore it. We're really only concerned # about the data objects like enum values and such. #
131           Операция — pass
```

<a id="sym-2112106"></a>

## GetCodeLocation

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Tf/__init__.py, строка 133 · function

```
GetCodeLocation(framesUp)
```

AST · строки 133–161

```
134 Операция — """Returns a tuple (moduleName, functionName, fileName, lineNo).

    To trace the current location of python execution, use GetCodeLocation().
    By default, the information is returned at the current stack-frame; thus

        info = GetCodeLocation()

    will return information about the line that GetCodeLocation() was called 
    from. One can write:

        def genericDebugFacility():
            info = GetCodeLocation(1)
            # print out data


        def someCode():
            ...
            if bad:
                genericDebugFacility()

    and genericDebugFacility() will get information associated with its caller, 
    i.e. the function someCode()."""
156 Операция — import sys
157 Записывает в f_back значение sys._getframe(framesUp).f_back
158 Возвращает (f_back.f_globals.get('__name__', '<unknown>'), f_back.f_code.co_name, f_back.f_code.co_filename, f_back.f_lineno)
```

<a id="sym-2112107"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Tf/__init__.py, строка 167 · function

```
__init__(self, *args)
```

AST · строки 167–169

```
168 Вызывает RuntimeError.__init__(self, *args)
169 Записывает в self.__TfException значение True
```

<a id="sym-2112108"></a>

## __str__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Tf/__init__.py, строка 171 · function

```
__str__(self)
```

AST · строки 171–172

```
172 Возвращает '\n\t' + '\n\t'.join([str(e) for e in self.args])
```

<a id="sym-2112109"></a>

## Warn

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Tf/__init__.py, строка 175 · function

```
Warn(msg, template="")
```

AST · строки 175–181

```
176 Операция — """Issue a warning via the TfDiagnostic system.

    At this time, template is ignored.
    """
180 Записывает в codeInfo значение GetCodeLocation(framesUp=1)
181 Вызывает _Warn(msg, codeInfo[0], codeInfo[1], codeInfo[2], codeInfo[3])
```

<a id="sym-2112110"></a>

## Status

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Tf/__init__.py, строка 183 · function

```
Status(msg, verbose=True)
```

AST · строки 183–193

```
184 Операция — """Issues a status update to the Tf diagnostic system.

    If verbose is True (the default) then information about where in the code
    the status update was issued from is included.
    """
189 Если verbose
190   Записывает в codeInfo значение GetCodeLocation(framesUp=1)
191   Вызывает _Status(msg, codeInfo[0], codeInfo[1], codeInfo[2], codeInfo[3])
192 Иначе
193   Вызывает _Status(msg)
```

<a id="sym-2112111"></a>

## RaiseCodingError

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Tf/__init__.py, строка 195 · function

```
RaiseCodingError(msg)
```

AST · строки 195–198

```
196 Операция — """Raise a coding error to the Tf Diagnostic system."""
197 Записывает в codeInfo значение GetCodeLocation(framesUp=1)
198 Вызывает _RaiseCodingError(msg, codeInfo[0], codeInfo[1], codeInfo[2], codeInfo[3])
```

<a id="sym-2112112"></a>

## RaiseRuntimeError

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Tf/__init__.py, строка 200 · function

```
RaiseRuntimeError(msg)
```

AST · строки 200–203

```
201 Операция — """Raise a runtime error to the Tf Diagnostic system."""
202 Записывает в codeInfo значение GetCodeLocation(framesUp=1)
203 Вызывает _RaiseRuntimeError(msg, codeInfo[0], codeInfo[1], codeInfo[2], codeInfo[3])
```

<a id="sym-2112113"></a>

## Fatal

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Tf/__init__.py, строка 205 · function

```
Fatal(msg)
```

AST · строки 205–208

```
206 Операция — """Raise a fatal error to the Tf Diagnostic system."""
207 Записывает в codeInfo значение GetCodeLocation(framesUp=1)
208 Вызывает _Fatal(msg, codeInfo[0], codeInfo[1], codeInfo[2], codeInfo[3])
```

<a id="sym-2112114"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Tf/__init__.py, строка 220 · function

```
__init__(self, suffix='', prefix='', dir=None, text=False)
```

AST · строки 220–224

```
224 Записывает в self._args значение (suffix, prefix, dir, text)
```

<a id="sym-2112115"></a>

## __enter__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Tf/__init__.py, строка 226 · function

```
__enter__(self)
```

AST · строки 226–237

```
227 Операция — from tempfile import mkstemp
228 Операция — from os import close
230 Записывает в fd, path значение mkstemp(*self._args)
231 Вызывает close(fd)
235 Записывает в self._name значение path
237 Возвращает self
```

<a id="sym-2112116"></a>

## __exit__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Tf/__init__.py, строка 239 · function

```
__exit__(self, *args)
```

AST · строки 239–241

```
240 Операция — import os
241 Вызывает os.remove(self.name)
```

<a id="sym-2112117"></a>

## name

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Tf/__init__.py, строка 244 · function

```
name(self)
```

AST · строки 244–246

```
245 Операция — """The path for the temporary file created."""
246 Возвращает self._name
```

<a id="sym-2112118"></a>

## __enter__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Tf/__init__.py, строка 295 · function

```
__enter__(self)
```

AST · строки 295–296

```
296 Возвращает self
```

<a id="sym-2112119"></a>

## __exit__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Tf/__init__.py, строка 298 · function

```
__exit__(self, excType, excValue, tb)
```

AST · строки 298–301

```
299 Возвращает (RepostErrors(excValue) if isinstance(excValue, ErrorException) else False)
```

<a id="sym-2112120"></a>

## TraceScope

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Trace/__init__.py, строка 18 · function

```
TraceScope(label)
```

AST · строки 18–26

```
19 Операция — """A context manager that calls BeginEvent on the global collector on enter 
    and EndEvent on exit."""
21 Защищённый блок — try
22   Записывает в collector значение Collector()
23   Записывает в eventId значение collector.BeginEvent(label)
24   Передаёт управление итератору — yield
25 finally
26   Вызывает collector.EndEvent(label)
```

<a id="sym-2112121"></a>

## TraceFunction

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Trace/__init__.py, строка 30 · function

```
TraceFunction(obj)
```

AST · строки 30–67

```
31 Операция — """A decorator that enables tracing the function that it decorates.
    If you decorate with 'TraceFunction' the function will be traced in the
    global collector."""
35 Записывает в collector значение Collector()
37 Вложенное определение — def decorate(func):
67 Возвращает decorate(obj)
```

<a id="sym-2112122"></a>

## TraceFunction::decorate

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Trace/__init__.py, строка 37 · function

```
TraceFunction::decorate(func)
```

AST · строки 37–65

```
38 Операция — import inspect
40 Если inspect.ismethod(func)
41   Записывает в callableTypeLabel значение 'method'
42   Записывает в classLabel значение func.__self__.__class__.__name__+'.'
43 Иначе
44   Записывает в callableTypeLabel значение 'func'
45   Записывает в classLabel значение ''
47 Записывает в module значение inspect.getmodule(func)
48 Если module is not None
49   Записывает в moduleLabel значение module.__name__+'.'
50 Иначе
51   Записывает в moduleLabel значение ''
53 Записывает в label значение 'Python {0}: {1}{2}{3}'.format( callableTypeLabel, moduleLabel, classLabel, func.__name__)
58 Вложенное определение — def invoke(*args, **kwargs):
62 Записывает в invoke.__name__ значение func.__name__
64 Операция — import functools
65 Возвращает functools.update_wrapper(invoke, func)
```

<a id="sym-2112123"></a>

## TraceFunction.decorate::invoke

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Trace/__init__.py, строка 58 · function

```
TraceFunction.decorate::invoke(*args, **kwargs)
```

AST · строки 58–60

```
59 В контексте — with TraceScope(label)
60   Возвращает func(*args, **kwargs)
```

<a id="sym-2112124"></a>

## TraceMethod

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Trace/__init__.py, строка 69 · function

```
TraceMethod(obj)
```

AST · строки 69–72

```
70 Операция — """A convenience.  Same as TraceFunction but changes the recorded
    label to use the term 'method' rather than 'function'."""
72 Возвращает TraceFunction(obj)
```

<a id="sym-2112125"></a>

## Main

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Trace/__main__.py, строка 45 · function

```
Main()
```

AST · строки 45–46

```
46 Вызывает exec(compile(open(args.file).read(), args.file, 'exec'), env)
```

<a id="sym-2112126"></a>

## Main

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Trace/__main__.py, строка 49 · function

```
Main()
```

AST · строки 49–50

```
50 Вызывает exec(args.cmd, env)
```

<a id="sym-2112127"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 49 · function

```
__init__(self, quiet=False)
```

AST · строки 49–50

```
50 Записывает в self._quiet значение quiet
```

<a id="sym-2112128"></a>

## __PrintImpl

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 52 · function

```
__PrintImpl(self, stream, *args)
```

AST · строки 52–56

```
53 Если len(args)
54   Вызывает print(*args, file=stream)
55 Иначе
56   Вызывает print(file=stream)
```

<a id="sym-2112129"></a>

## __call__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 58 · function

```
__call__(self, *args)
```

AST · строки 58–60

```
59 Если not self._quiet
60   Вызывает self.__PrintImpl(sys.stdout, *args)
```

<a id="sym-2112130"></a>

## Err

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 62 · function

```
Err(self, *args)
```

AST · строки 62–63

```
63 Вызывает self.__PrintImpl(sys.stderr, *args)
```

<a id="sym-2112131"></a>

## SetQuiet

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 65 · function

```
SetQuiet(self, quiet)
```

AST · строки 65–66

```
66 Записывает в self._quiet значение quiet
```

<a id="sym-2112132"></a>

## _SanitizeDoc

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 121 · function

```
_SanitizeDoc(doc, leader)
```

AST · строки 121–130

```
122 Операция — """Cleanup the doc string in several ways:
      * Convert None to empty string
      * Replace new line chars with doxygen comments
      * Strip leading white space per line
    """
127 Если doc is None
128   Возвращает ''
130 Возвращает leader.join([line.lstrip() for line in doc.split('\n')])
```

<a id="sym-2112133"></a>

## _ListOpToList

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 133 · function

```
_ListOpToList(listOp)
```

AST · строки 133–135

```
134 Операция — """Apply listOp to an empty list, yielding a list."""
135 Возвращает listOp.ApplyOperations([]) if listOp else []
```

<a id="sym-2112134"></a>

## _GetDefiningLayerAndPrim

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 137 · function

```
_GetDefiningLayerAndPrim(stage, schemaName)
```

AST · строки 137–152

```
138 Операция — """ Searches the stage LayerStack for a prim whose name is equal to
        schemaName.
    """
143 Если schemaName == 'SchemaBase'
144   Возвращает (stage.GetLayerStack()[-1], None)
146 Иначе
147   Цикл — for layer in stage.GetLayerStack()
148     Цикл — for sdfPrim in layer.rootPrims
149       Если sdfPrim.name == schemaName
150         Возвращает (layer, sdfPrim)
152 Выбрасывает исключение — raise Exception("Could not find the defining layer for schema: %s" % schemaName)
```

<a id="sym-2112135"></a>

## _GetLibMetadata

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 155 · function

```
_GetLibMetadata(layer)
```

AST · строки 155–170

```
156 Операция — """ Return a dictionary of library-specific data found in layer."""
158 Записывает в globalPrim значение layer.GetPrimAtPath('/GLOBAL')
159 Если not globalPrim
160   Выбрасывает исключение — raise Exception("Code generation requires a \"/GLOBAL\" prim with " "customData to define at least libraryName. GLOBAL prim not found.")
163 Если not globalPrim.customData
164   Выбрасывает исключение — raise Exception("customData is either empty or not defined on /GLOBAL " "prim. At least \"libraryName\" entries in customData are required " "for code generation.")
170 Возвращает dict(globalPrim.customData)
```

<a id="sym-2112136"></a>

## _GetLibName

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 173 · function

```
_GetLibName(layer)
```

AST · строки 173–181

```
174 Операция — """ Return the libraryName defined in layer."""
176 Записывает в libData значение _GetLibMetadata(layer)
177 Если 'libraryName' not in libData
178   Выбрасывает исключение — raise Exception("Code generation requires that \"libraryName\" be defined " "in customData on /GLOBAL prim.")
181 Возвращает libData['libraryName']
```

<a id="sym-2112137"></a>

## _GetLibPath

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 184 · function

```
_GetLibPath(layer)
```

AST · строки 184–197

```
185 Операция — """ Return the libraryPath defined in layer."""
187 Если _SkipCodeGenForLayer(layer)
188   Возвращает ""
190 Записывает в libData значение _GetLibMetadata(layer)
191 Если 'libraryPath' not in libData
192   Выбрасывает исключение — raise Exception("Code generation requires that \"libraryPath\" be " "defined in customData on /GLOBAL prim or the schema must be " "declared codeless, by specifying skipCodeGeneration=true. " "The format for libraryPath is \"path/to/lib\".")
197 Возвращает libData['libraryPath']
```

<a id="sym-2112138"></a>

## _GetLibPrefix

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 200 · function

```
_GetLibPrefix(layer)
```

AST · строки 200–205

```
201 Операция — """ Return the libraryPrefix defined in layer. If not defined, fall
    back to ProperCase(libraryName). Used to prefix all class names"""
204 Возвращает _GetLibMetadata(layer).get('libraryPrefix', _ProperCase(_GetLibName(layer)))
```

<a id="sym-2112139"></a>

## _GetLibTokens

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 208 · function

```
_GetLibTokens(layer)
```

AST · строки 208–210

```
209 Операция — """ Return dictionary of library-wide tokens defined in layer. """
210 Возвращает _GetLibMetadata(layer).get('libraryTokens', {})
```

<a id="sym-2112140"></a>

## _GetTokensPrefix

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 213 · function

```
_GetTokensPrefix(layer)
```

AST · строки 213–217

```
214 Операция — """ Return the tokensPrefix defined in layer."""
216 Возвращает _GetLibMetadata(layer).get('tokensPrefix', _GetLibPrefix(layer))
```

<a id="sym-2112141"></a>

## _GetUseExportAPI

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 220 · function

```
_GetUseExportAPI(layer)
```

AST · строки 220–223

```
221 Операция — """ Return the useExportAPI defined in layer."""
223 Возвращает _GetLibMetadata(layer).get('useExportAPI', True)
```

<a id="sym-2112142"></a>

## _SkipCodeGenForLayer

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 225 · function

```
_SkipCodeGenForLayer(layer)
```

AST · строки 225–234

```
226 Операция — """ Return whether the layer specifies that code generation should 
    be skipped for its schemas."""
231 Защищённый блок — try
232   Возвращает _GetLibMetadata(layer).get('skipCodeGeneration', False)
233   Обработчик исключения — except
234     Возвращает False
```

<a id="sym-2112143"></a>

## _UseLiteralIdentifierForLayer

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 236 · function

```
_UseLiteralIdentifierForLayer(layer)
```

AST · строки 236–241

```
237 Операция — """ Return whether the layer specifies useLiteralIdentifier metadata and 
    sets it to false, and hence is opting out of using literal identifiers in
    the generated tokens structs to instead use the old style of forced
    camelCase identifiers."""
241 Возвращает _GetLibMetadata(layer).get('useLiteralIdentifier', True)
```

<a id="sym-2112144"></a>

## _SkipCodeGenForSchemaLib

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 243 · function

```
_SkipCodeGenForSchemaLib(stage)
```

AST · строки 243–251

```
244 Операция — """ Return whether the stage has a layer that specifies that code generation
    should be skipped for its schemas and therefore for the the entire schema
    library."""
248 Цикл — for layer in stage.GetLayerStack()
249   Если _SkipCodeGenForLayer(layer)
250     Возвращает True
251 Возвращает False
```

<a id="sym-2112145"></a>

## _UpperCase

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 253 · function

```
_UpperCase(aString)
```

AST · строки 253–254

```
254 Возвращает aString.upper()
```

<a id="sym-2112146"></a>

## _LowerCase

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 257 · function

```
_LowerCase(aString)
```

AST · строки 257–258

```
258 Возвращает aString.lower()
```

<a id="sym-2112147"></a>

## _ProperCase

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 261 · function

```
_ProperCase(aString)
```

AST · строки 261–269

```
262 Операция — """Returns the given string (camelCase or ProperCase) in ProperCase,
        stripping out any non-alphanumeric characters.
    """
265 Если len(aString) > 1
266   Возвращает ''.join([s[0].upper() + s[1:] for s in re.split(r'\W+', aString) \ if len(s) > 0])
268 Иначе
269   Возвращает aString.upper()
```

<a id="sym-2112148"></a>

## _CamelCase

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 272 · function

```
_CamelCase(aString)
```

AST · строки 272–280

```
273 Операция — """Returns the given string (camelCase or ProperCase) in camelCase,
        stripping out any non-alphanumeric characters.
    """
276 Если len(aString) > 1
277   Записывает в pcase значение _ProperCase(aString)
278   Возвращает pcase[0].lower() + pcase[1:]
279 Иначе
280   Возвращает aString.lower()
```

<a id="sym-2112149"></a>

## _GetNameAndGeneratedSchemaPropNameForPropInfo

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 285 · function

```
_GetNameAndGeneratedSchemaPropNameForPropInfo(sdfPropName, classInfo)
```

AST · строки 285–311

```
286 Если classInfo.propertyNamespace
291   Обновляет generatedSchemaPropName операцией = \ с Usd.SchemaRegistry.MakeMultipleApplyNameTemplate( classInfo.propertyNamespace.prefix, sdfPropName)
300   Записывает в name значение _CamelCase( Usd.SchemaRegistry.MakeMultipleApplyNameInstance( generatedSchemaPropName, "_MultipleApplyTemplate_"))
303 Иначе
304   Записывает в generatedSchemaPropName значение sdfPropName
310   Записывает в name значение _MakeValidToken(sdfPropName, False)
311 Возвращает (name, generatedSchemaPropName)
```

<a id="sym-2112150"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 325 · function

```
__init__(self, sdfProp, classInfo)
```

AST · строки 325–366

```
327 Записывает в self.customData значение dict(sdfProp.customData)
329 Записывает в sdfPropName значение sdfProp.name
337 Если sdfPropName == INSTANCE_NAME_PLACEHOLDER
338   Записывает в sdfPropName значение ""
340 Обновляет self.name, self.generatedSchemaPropName операцией = \ с _GetNameAndGeneratedSchemaPropNameForPropInfo( sdfPropName, classInfo)
346 Записывает в self.isAPISchemaOverride значение self.customData.get( 'apiSchemaOverride', False)
351 Если self.isAPISchemaOverride
352   Записывает в self.apiName значение ''
353 Иначе
354   Записывает в self.apiName значение self.customData.get( 'apiName', _CamelCase(sdfPropName))
356 Записывает в self.apiGet значение self.customData.get( 'apiGetImplementation', self.CodeGen.Generated)
358 Если self.apiGet not in [self.CodeGen.Generated, self.CodeGen.Custom]
359   Вызывает Print.Err("Token '%s' is not valid." % self.apiGet)
360 Записывает в self.doc значение _SanitizeDoc(sdfProp.documentation, '\n    /// ')
363 Записывает в self._sdfPropSpec значение sdfProp
366 Записывает в self._layer значение sdfProp.layer
```

<a id="sym-2112151"></a>

## __getattr__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 370 · function

```
__getattr__(self, attr)
```

AST · строки 370–371

```
371 Возвращает getattr(self._sdfPropSpec, attr)
```

<a id="sym-2112152"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 374 · function

```
__init__(self, sdfProp, classInfo)
```

AST · строки 374–375

```
375 Вызывает super(RelInfo, self).__init__(sdfProp, classInfo)
```

<a id="sym-2112153"></a>

## _GetSchemaDefException

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 385 · function

```
_GetSchemaDefException(msg, path)
```

AST · строки 385–393

```
386 Записывает в errorPrefix значение ('Invalid schema definition at ' + '<' + str(path) + '>')
388 Записывает в errorSuffix значение ('See ' 'https://openusd.org/release/api/' '_usd__page__generating_schemas.html ' 'for more information.\n')
392 Записывает в errorMsg значение lambda s: errorPrefix + '\n' + s + '\n' + errorSuffix
393 Возвращает Exception(errorMsg(msg))
```

<a id="sym-2112154"></a>

## _GetSchemaDefException::errorMsg

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 392 · function

```
_GetSchemaDefException::errorMsg(s)
```

Лямбда Python · строки 392–392

```
392 При вызове возвращает результат выражения errorPrefix + '\n' + s + '\n' + errorSuffix
```

<a id="sym-2112155"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 396 · function

```
__init__(self, sdfProp, classInfo)
```

AST · строки 396–429

```
397 Вызывает super(AttrInfo, self).__init__(sdfProp, classInfo)
398 Записывает в self.allowedTokens значение sdfProp.GetInfo('allowedTokens')
400 Записывает в self.variability значение str(sdfProp.variability).replace('Sdf.', 'Sdf')
401 Записывает в self.fallback значение sdfProp.default
402 Записывает в self.typeName значение sdfProp.typeName
404 Если sdfProp.typeName not in valueTypeNameToStr
405   Выбрасывает исключение — raise _GetSchemaDefException( "Code generation requires that all attributes " "have a known type " "(<%s> has type '%s', which is not a member of " "Sdf.ValueTypeNames.)" % (sdfProp.path, sdfProp.typeName), sdfProp.path)
411 Иначе
412   Записывает в self.usdType значение "SdfValueTypeNames->%s" % ( valueTypeNameToStr[sdfProp.typeName])
415 Записывает в self.details значение [ ('Declaration', '`%s`' % _GetAttrDeclaration(sdfProp)), ('C++ Type', self.typeName.cppTypeName), ('\\ref Usd_Datatypes "Usd Type"', self.usdType), ]
421 Если self.variability == "SdfVariabilityUniform"
422   Вызывает self.details.append(('\\ref SdfVariability "Variability"', self.variability))
424 Если self.allowedTokens
425   Записывает в tokenListStr значение ', '.join( [x if x else '""' for x in self.allowedTokens])
427   Вызывает self.details.append(('\\ref ' + \ _GetTokensPrefix(sdfProp.layer) + \ 'Tokens "Allowed Values"', tokenListStr))
```

<a id="sym-2112156"></a>

## _GetAttrDeclaration

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 432 · function

```
_GetAttrDeclaration(attrSpec)
```

AST · строки 432–437

```
433 Записывает в anon значение Sdf.Layer.CreateAnonymous()
434 Записывает в ps значение Sdf.PrimSpec(anon, '_', Sdf.SpecifierDef)
435 Записывает в tmpAttr значение Sdf.AttributeSpec(ps, attrSpec.name, attrSpec.typeName, attrSpec.variability)
436 Записывает в tmpAttr.default значение attrSpec.default
437 Возвращает tmpAttr.GetAsText().strip()
```

<a id="sym-2112157"></a>

## _ExtractNames

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 440 · function

```
_ExtractNames(sdfPrim, customData)
```

AST · строки 440–446

```
441 Записывает в usdPrimTypeName значение sdfPrim.path.name
442 Записывает в className значение customData.get('className', _ProperCase(usdPrimTypeName))
443 Записывает в cppClassName значение _GetLibPrefix(sdfPrim.layer) + className
444 Записывает в baseFileName значение customData.get('fileName', _CamelCase(className))
446 Возвращает usdPrimTypeName, className, cppClassName, baseFileName
```

<a id="sym-2112158"></a>

## _FindAllInherits

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 448 · function

```
_FindAllInherits(p)
```

AST · строки 448–457

```
449 Если p.GetMetadata('inheritPaths')
450   Записывает в inherits значение list(p.GetMetadata('inheritPaths').ApplyOperations([]))
451 Иначе
452   Записывает в inherits значение []
453 Цикл — for path in inherits
454   Записывает в p2 значение p.GetStage().GetPrimAtPath(path)
455   Если p2
456     Обновляет inherits операцией += с _FindAllInherits(p2)
457 Возвращает inherits
```

<a id="sym-2112159"></a>

## _IsTyped

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 460 · function

```
_IsTyped(p)
```

AST · строки 460–461

```
461 Возвращает Sdf.Path('/Typed') in set(_FindAllInherits(p))
```

<a id="sym-2112160"></a>

## _InheritsOwnFamily

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 465 · function

```
_InheritsOwnFamily(p)
```

AST · строки 465–471

```
466 Записывает в allInheritedFamilies значение [ Usd.SchemaRegistry.ParseSchemaFamilyAndVersionFromIdentifier(path.name)[0] for path in _FindAllInherits(p)]
469 Записывает в family, _ значение Usd.SchemaRegistry.ParseSchemaFamilyAndVersionFromIdentifier( p.GetPath().name)
471 Возвращает family in allInheritedFamilies
```

<a id="sym-2112161"></a>

## Create

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 479 · function

```
Create(cls, prefix, useLiteralIdentifier)
```

AST · строки 479–481

```
480 Возвращает cls(prefix, _MakeValidToken(prefix, useLiteralIdentifier)) \ if prefix else None
```

<a id="sym-2112162"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 485 · function

```
__init__(self, usdPrim, sdfPrim, useLiteralIdentifier=False)
```

AST · строки 485–724

```
487 Если (sdfPrim.typeName != sdfPrim.path.name and sdfPrim.typeName != '')
489   Выбрасывает исключение — raise _GetSchemaDefException( "Code generation requires that every instantiable " "class's name must match its declared type " "('%s' and '%s' do not match.)" % (sdfPrim.typeName, sdfPrim.path.name), sdfPrim.path)
498 Записывает в inherits значение usdPrim.GetMetadata('inheritPaths')
499 Записывает в inheritsList значение _ListOpToList(inherits)
502 Записывает в numInherits значение len(inheritsList)
503 Если numInherits > 1
504   Выбрасывает исключение — raise _GetSchemaDefException( 'Schemas can only inherit from one other schema ' 'at most. This schema inherits from %d (%s).' % (numInherits, ', '.join(map(str, inheritsList))), sdfPrim.path)
511 Записывает в self.customData значение dict(sdfPrim.customData)
514 Записывает в self.useLiteralIdentifier значение useLiteralIdentifier
517 Записывает в self.attrs значение {}
518 Записывает в self.rels значение {}
519 Записывает в self.attrOrder значение []
520 Записывает в self.relOrder значение []
521 Записывает в self.propertyOrder значение []
522 Записывает в self.apiSchemaOverridePropertyNames значение []
523 Записывает в self.tokens значение set()
526 Записывает в (self.usdPrimTypeName, self.className, self.cppClassName, self.baseFileName) значение _ExtractNames(sdfPrim, self.customData)
531 Записывает в self.parentCppClassName значение ''
536 Записывает в self.primName значение sdfPrim.path.name
539 Записывает в parentClass значение inheritsList[0].name if inheritsList else 'SchemaBase'
540 Записывает в (parentLayer, parentPrim) значение _GetDefiningLayerAndPrim(usdPrim.GetStage(), parentClass)
542 Записывает в self.parentLibPath значение _GetLibPath(parentLayer)
543 Записывает в parentCustomData значение {}
544 Если parentPrim is not None
545   Записывает в parentCustomData значение dict(parentPrim.customData)
546   Обновляет (parentUsdName, parentClassName, self.parentCppClassName, self.parentBaseFileName) операцией = \ с _ExtractNames(parentPrim, parentCustomData)
552 Иначе, если self.cppClassName in ["UsdTyped", 'UsdAPISchemaBase']
553   Записывает в self.parentCppClassName значение "UsdSchemaBase"
554   Записывает в self.parentBaseFileName значение "schemaBase"
557 Записывает в self.doc значение _SanitizeDoc(sdfPrim.documentation, '\n/// ')
558 Записывает в self.typeName значение sdfPrim.typeName
559 Записывает в self.extraIncludes значение self.customData.get('extraIncludes', None)
566 Записывает в self.apiSchemasMetadata значение sdfPrim.GetInfo('apiSchemas')
571 Обновляет self.allAppliedAPISchemas операцией = \ с usdPrim.GetPrimTypeInfo().GetAppliedAPISchemas()
578 Если self.apiSchemasMetadata != Sdf.TokenListOp()
579   Если (self.apiSchemasMetadata.isExplicit or self.apiSchemasMetadata.addedItems or self.apiSchemasMetadata.deletedItems or self.apiSchemasMetadata.explicitItems or self.apiSchemasMetadata.orderedItems)
584     Выбрасывает исключение — raise _GetSchemaDefException( "The 'apiSchemas' metadata list operation is only allowed " "to prepend API schemas.", sdfPrim.path)
589 Если inherits
590   Цикл — for path in inherits.GetAddedOrExplicitItems()
591     Записывает в parentTypeName значение parentLayer.GetPrimAtPath(path).typeName
592     Если parentTypeName == self.typeName
593       Записывает в self.typeName значение ''
595 Записывает в self.isConcrete значение bool(self.typeName)
596 Записывает в self.isTyped значение _IsTyped(usdPrim)
597 Записывает в self.isTypedBase значение self.cppClassName == 'UsdTyped'
598 Записывает в self.isAPISchemaBase значение self.cppClassName == 'UsdAPISchemaBase'
600 Записывает в self.fallbackPrimTypes значение self.customData.get(FALLBACK_TYPES)
602 Записывает в self.isApi значение not self.isTyped and not self.isConcrete and \ not self.isAPISchemaBase and not self.isTypedBase
604 Записывает в self.apiSchemaType значение self.customData.get(API_SCHEMA_TYPE, SINGLE_APPLY if self.isApi else None)
606 Записывает в self.propertyNamespace значение MultiApplyPropertyNamespace.Create( self.customData.get(PROPERTY_NAMESPACE_PREFIX), useLiteralIdentifier )
610 Записывает в self.apiAutoApply значение self.customData.get(API_AUTO_APPLY)
611 Записывает в self.apiCanOnlyApply значение self.customData.get(API_CAN_ONLY_APPLY)
612 Записывает в self.apiAllowedInstanceNames значение self.customData.get( API_ALLOWED_INSTANCE_NAMES)
614 Записывает в self.apiSchemaInstances значение self.customData.get(API_SCHEMA_INSTANCES)
616 Если _InheritsOwnFamily(usdPrim)
617   Выбрасывает исключение — raise _GetSchemaDefException( "Invalid inheritance: A schema cannot directly or indirectly " "inherit from another schema in the same schema family.", sdfPrim.path)
622 Если self.apiSchemaType != MULTIPLE_APPLY
623   Если self.propertyNamespace
624     Выбрасывает исключение — raise _GetSchemaDefException( "%s should only be used as a customData field on " "multiple-apply API schemas." % PROPERTY_NAMESPACE_PREFIX, sdfPrim.path)
629   Если self.apiAllowedInstanceNames
630     Выбрасывает исключение — raise _GetSchemaDefException( "%s should only be used as a customData field on " "multiple-apply API schemas." % API_ALLOWED_INSTANCE_NAMES, sdfPrim.path)
635   Если self.apiSchemaInstances
636     Выбрасывает исключение — raise _GetSchemaDefException( "%s should only be used as a customData field on " "multiple-apply API schemas." % API_SCHEMA_INSTANCES, sdfPrim.path)
641 Если self.isApi and \ self.apiSchemaType not in API_SCHEMA_TYPE_TOKENS
643   Выбрасывает исключение — raise _GetSchemaDefException( "CustomData 'apiSchemaType' is %s. It must be one of %s for an " "API schema." % (self.apiSchemaType, API_SCHEMA_TYPE_TOKENS), sdfPrim.path)
648 Если self.apiAutoApply and self.apiSchemaType != SINGLE_APPLY
649   Выбрасывает исключение — raise _GetSchemaDefException("%s should only be used as a " "customData field on single-apply API schemas." % API_AUTO_APPLY, sdfPrim.path)
653 Обновляет self.isAppliedAPISchema операцией = \ с self.apiSchemaType in [SINGLE_APPLY, MULTIPLE_APPLY]
655 Записывает в self.isMultipleApply значение self.apiSchemaType == MULTIPLE_APPLY
657 Если self.apiCanOnlyApply and not self.isAppliedAPISchema
658   Выбрасывает исключение — raise _GetSchemaDefException("%s should only be used as a " "customData field on applied API schemas." % API_CAN_ONLY_APPLY, sdfPrim.path)
661 Если self.isApi
662   Если not self.isAppliedAPISchema
663     Записывает в self.schemaKind значение "nonAppliedAPI"
664   Иначе, если self.isMultipleApply
665     Записывает в self.schemaKind значение "multipleApplyAPI"
666   Иначе
667     Записывает в self.schemaKind значение "singleApplyAPI"
668 Иначе, если self.isTyped and not self.isTypedBase
669   Если self.isConcrete
670     Записывает в self.schemaKind значение "concreteTyped"
671   Иначе
672     Записывает в self.schemaKind значение "abstractTyped"
673 Иначе
674   Записывает в self.schemaKind значение "abstractBase"
675 Записывает в self.schemaKindEnumValue значение "UsdSchemaKind::" + _ProperCase(self.schemaKind)
677 Если self.isConcrete and not self.isTyped
678   Выбрасывает исключение — raise _GetSchemaDefException('Schema classes must either inherit ' 'Typed(IsA), or neither inherit typed ' 'nor provide a typename(API).', sdfPrim.path)
683 Если not Usd.SchemaRegistry.IsAllowedSchemaIdentifier(sdfPrim.path.name)
684   Выбрасывает исключение — raise _GetSchemaDefException( 'Schema name is not an allowed schema identifier.', sdfPrim.path)
688 Обновляет self.family, self.version операцией = \ с Usd.SchemaRegistry.ParseSchemaFamilyAndVersionFromIdentifier( sdfPrim.path.name)
692 Если self.isApi and sdfPrim.path.name != "APISchemaBase" and \ not self.family.endswith('API')
694   Выбрасывает исключение — raise _GetSchemaDefException( 'API schemas must be named with an API suffix.', sdfPrim.path)
698 Если self.isTyped and self.family.endswith('API')
699   Выбрасывает исключение — raise _GetSchemaDefException( 'Typed schemas cannot be named with an API suffix.', sdfPrim.path)
703 Если self.isApi and sdfPrim.path.name != "APISchemaBase" and \ self.parentCppClassName != "UsdAPISchemaBase"
705   Если self.isAppliedAPISchema
706     Выбрасывает исключение — raise _GetSchemaDefException( "Applied API schemas must explicitly inherit directly " "from APISchemaBase.", sdfPrim.path)
710   Иначе, если parentCustomData.get(API_SCHEMA_TYPE) != NON_APPLIED
711     Выбрасывает исключение — raise _GetSchemaDefException( "Non-applied API schemas must inherit directly from " "APISchemaBase or another non-applied API schema.", sdfPrim.path)
716 Если not self.isApi and self.isAppliedAPISchema
717   Выбрасывает исключение — raise _GetSchemaDefException( 'Non API schemas cannot have non-empty apiSchemaType value.', sdfPrim.path)
721 Если self.fallbackPrimTypes and not self.isConcrete
722   Выбрасывает исключение — raise _GetSchemaDefException( "fallbackPrimTypes can only be used as a customData field on " "concrete typed schema classes", sdfPrim.path)
```

<a id="sym-2112163"></a>

## GetHeaderFile

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 726 · function

```
GetHeaderFile(self)
```

AST · строки 726–727

```
727 Возвращает self.baseFileName + '.h'
```

<a id="sym-2112164"></a>

## GetParentHeaderFile

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 729 · function

```
GetParentHeaderFile(self)
```

AST · строки 729–730

```
730 Возвращает self.parentBaseFileName + '.h'
```

<a id="sym-2112165"></a>

## GetCppFile

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 732 · function

```
GetCppFile(self)
```

AST · строки 732–733

```
733 Возвращает self.baseFileName + '.cpp'
```

<a id="sym-2112166"></a>

## GetWrapFile

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 735 · function

```
GetWrapFile(self)
```

AST · строки 735–736

```
736 Возвращает 'wrap' + self.className + '.cpp'
```

<a id="sym-2112167"></a>

## _ValidateFields

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 743 · function

```
_ValidateFields(spec)
```

AST · строки 743–763

```
746 Записывает в includeList значение ["inheritPaths", "customData", "specifier"]
748 Записывает в invalidFields значение [key for key in spec.ListInfoKeys() if Usd.SchemaRegistry.IsDisallowedField(key) and key not in includeList]
750 Если not invalidFields
751   Возвращает True
753 Цикл — for key in invalidFields
754   Если key == Sdf.RelationshipSpec.TargetsKey
755     Вызывает Print.Err("ERROR: Relationship targets on <%s> cannot be " "specified in a schema." % spec.path)
757   Иначе, если key == Sdf.AttributeSpec.ConnectionPathsKey
758     Вызывает Print.Err("ERROR: Attribute connections on <%s> cannot be " "specified in a schema." % spec.path)
760   Иначе
761     Вызывает Print.Err("ERROR: Fallback values for '%s' on <%s> cannot be " "specified in a schema." % (key, spec.path))
763 Возвращает False
```

<a id="sym-2112168"></a>

## GetClassInfo

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 765 · function

```
GetClassInfo(classes, cppClassName)
```

AST · строки 765–769

```
766 Цикл — for c in classes
767   Если c.cppClassName == cppClassName
768     Возвращает c
769 Возвращает None
```

<a id="sym-2112169"></a>

## _MakeMultipleApplySchemaNameTemplate

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 771 · function

```
_MakeMultipleApplySchemaNameTemplate(apiSchemaName)
```

AST · строки 771–796

```
793 Обновляет typeName, instanceName операцией = \ с Usd.SchemaRegistry.GetTypeNameAndInstance(apiSchemaName)
795 Возвращает Usd.SchemaRegistry.MakeMultipleApplyNameTemplate( typeName, instanceName)
```

<a id="sym-2112170"></a>

## _GetAPISchemaOverridePropertyNames

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 802 · function

```
_GetAPISchemaOverridePropertyNames(usdPrim, propertyNamespace)
```

AST · строки 802–859

```
803 Записывает в apiSchemaOverridePropertyNames значение []
805 Цикл — for usdProp in usdPrim.GetProperties(): # We grab the property stack which gives us the property spec for every # inherited schema class that defines this property.
808   Записывает в propStack значение usdProp.GetPropertyStack(Usd.TimeCode.Default())
812   Если not propStack[0].customData.get('apiSchemaOverride', False)
813     Переходит к следующей итерации — continue
833   Цикл — for prop in propStack[1:]: # Check that each property spec for this property has # 'apiSchemaOverride = true' in its customData
836     Если not prop.customData.get('apiSchemaOverride', False)
837       Выбрасывает исключение — raise _GetSchemaDefException( "Invalid schema property definition encountered while " "processing property %s.\n" "Property declarations in schema classes cannot set " "'apiSchemaOverride=true' on properties which exist in their " "inherited classes but are not already defined as API schemas " "overrides." % usdProp.GetPath(), prop.path)
847   Записывает в propName значение usdProp.GetName()
852   Если propertyNamespace
853     Записывает в propName значение Usd.SchemaRegistry.MakeMultipleApplyNameTemplate( propertyNamespace.prefix, propName)
857   Вызывает apiSchemaOverridePropertyNames.append(propName)
859 Возвращает apiSchemaOverridePropertyNames
```

<a id="sym-2112171"></a>

## _GenerateClassInfo

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 861 · function

```
_GenerateClassInfo(stage, sdfPrims, useLiteralIdentifier)
```

AST · строки 861–980

```
862 Записывает в classes значение []
863 Записывает в classInfos значение dict()
864 Записывает в hasInvalidFields значение False
867 Цикл — for sdfPrim in sdfPrims
868   Если sdfPrim.specifier != Sdf.SpecifierClass
869     Переходит к следующей итерации — continue
871   Если not _ValidateFields(sdfPrim)
872     Записывает в hasInvalidFields значение True
874   Записывает в usdPrim значение stage.GetPrimAtPath(sdfPrim.path)
875   Записывает в classInfo значение ClassInfo(usdPrim, sdfPrim, useLiteralIdentifier)
879   Если classInfo.apiSchemaType == MULTIPLE_APPLY
880     Если classInfo.propertyNamespace and \ len(sdfPrim.properties) == 0
882       Выбрасывает исключение — raise _GetSchemaDefException( "Multiple-apply schemas that have the " "propertyNamespacePrefix metadata fields must have at " "least one property", sdfPrim.path)
886     Если not classInfo.propertyNamespace and \ not len(sdfPrim.properties) == 0
888       Выбрасывает исключение — raise _GetSchemaDefException( "Multiple-apply schemas that do not" "have a propertyNamespacePrefix metadata field must " "have zero properties", sdfPrim.path)
896     Записывает в classInfo.allAppliedAPISchemas значение [ _MakeMultipleApplySchemaNameTemplate(s) for s in classInfo.allAppliedAPISchemas]
899     Записывает в classInfo.apiSchemasMetadata.prependedItems значение [ _MakeMultipleApplySchemaNameTemplate(s) for s in classInfo.apiSchemasMetadata.prependedItems]
903   Вызывает classes.append(classInfo)
904   Записывает в classInfos[classInfo.usdPrimTypeName] значение classInfo
907   Цикл — for propName in sdfPrim.propertyOrder
908     Записывает в name, _ значение _GetNameAndGeneratedSchemaPropNameForPropInfo( propName, classInfo)
910     Вызывает classInfo.propertyOrder.append(name)
917   Записывает в attrApiNames значение []
918   Записывает в relApiNames значение []
919   Цикл — for sdfProp in sdfPrim.properties
921     Если not _ValidateFields(sdfProp)
922       Записывает в hasInvalidFields значение True
925     Если isinstance(sdfProp, Sdf.AttributeSpec)
926       Записывает в attrInfo значение AttrInfo(sdfProp, classInfo)
929       Если (attrInfo.apiName != '')
930         Если attrInfo.name in classInfo.attrs
931           Выбрасывает исключение — raise Exception( 'Schema Attribute names must be unique, ' 'irrespective of namespacing. ' 'Duplicate name encountered: %s.%s' % (classInfo.usdPrimTypeName, attrInfo.name))
936         Иначе, если attrInfo.apiName in attrApiNames
937           Выбрасывает исключение — raise Exception( 'Schema Attribute API names must be unique. ' 'Duplicate apiName encountered: %s.%s' % (classInfo.usdPrimTypeName, attrInfo.apiName))
941         Иначе
942           Вызывает attrApiNames.append(attrInfo.apiName)
943       Записывает в classInfo.attrs[attrInfo.name] значение attrInfo
944       Вызывает classInfo.attrOrder.append(attrInfo.name)
947     Иначе
948       Записывает в relInfo значение RelInfo(sdfProp, classInfo)
951       Если (relInfo.apiName != '')
952         Если relInfo.name in classInfo.rels
953           Выбрасывает исключение — raise Exception( 'Schema Relationship names must be unique, ' 'irrespective of namespacing. ' 'Duplicate name encountered: %s.%s' % (classInfo.usdPrimTypeName, relInfo.name))
958         Иначе, если relInfo.apiName in relApiNames
959           Выбрасывает исключение — raise Exception( 'Schema Relationship API names must be unique. ' 'Duplicate apiName encountered: %s.%s' % (classInfo.usdPrimTypeName, relInfo.apiName))
963         Иначе
964           Вызывает relApiNames.append(relInfo.apiName)
965       Записывает в classInfo.rels[relInfo.name] значение relInfo
966       Вызывает classInfo.relOrder.append(relInfo.name)
973   Обновляет classInfo.apiSchemaOverridePropertyNames операцией = \ с _GetAPISchemaOverridePropertyNames( usdPrim, classInfo.propertyNamespace)
977   Если hasInvalidFields
978     Выбрасывает исключение — raise Exception('Invalid fields specified in schema.')
980 Возвращает classes, classInfos
```

<a id="sym-2112172"></a>

## ParseUsd

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 982 · function

```
ParseUsd(usdFilePath)
```

AST · строки 982–1057

```
983 Записывает в sdfLayer значение Sdf.Layer.FindOrOpen(usdFilePath)
984 Записывает в stage значение Usd.Stage.Open(sdfLayer)
985 Записывает в allSchemas значение []
991 Записывает в useLiteralIdentifier значение _UseLiteralIdentifierForLayer(sdfLayer)
992 Записывает в classes, classInfos значение _GenerateClassInfo(stage, sdfLayer.rootPrims, useLiteralIdentifier)
995 Записывает в reflectedSchemas значение []
996 Цикл — for sdfPrim in sdfLayer.rootPrims
997   Если 'reflectedAPISchemas' in sdfPrim.customData
998     Вызывает reflectedSchemas.extend(sdfPrim.customData['reflectedAPISchemas'])
1001 Цикл — for usdPrim in stage.TraverseAll()
1002   Если usdPrim.GetName() in reflectedSchemas
1003     Вызывает allSchemas.append(usdPrim.GetPrimStack()[0])
1005 Вызывает allSchemas.extend(sdfLayer.rootPrims)
1009 Записывает в _, reflectedClassInfos значение _GenerateClassInfo(stage, allSchemas, useLiteralIdentifier)
1010 Вызывает reflectedClassInfos.update(classInfos)
1012 Цикл — for classInfo in classes: # If this is an applied API schema that does not inherit from # UsdAPISchemaBase directly, ensure that the parent class is also # an applied API Schema.
1016   Если classInfo.isApi and classInfo.parentCppClassName!='UsdAPISchemaBase'
1017     Записывает в parentClassInfo значение GetClassInfo(classes, classInfo.parentCppClassName)
1018     Если parentClassInfo
1019       Если parentClassInfo.isAppliedAPISchema != \ classInfo.isAppliedAPISchema
1021         Выбрасывает исключение — raise Exception("API schema '%s' inherits from incompatible " "base API schema '%s'. Both must be either applied API " "schemas or non-applied API schemas." % (classInfo.cppClassName, parentClassInfo.cppClassName))
1025       Если parentClassInfo.isMultipleApply != \ classInfo.isMultipleApply
1027         Выбрасывает исключение — raise Exception("API schema '%s' inherits from incompatible " "base API schema '%s'. Both must be either single-apply " "or multiple-apply." % (classInfo.cppClassName, parentClassInfo.cppClassName))
1031     Иначе
1032       Записывает в parentClassTfType значение Tf.Type.FindByName( classInfo.parentCppClassName)
1034       Если parentClassTfType and parentClassTfType != Tf.Type.Unknown
1035         Если classInfo.isAppliedAPISchema != \ Usd.SchemaRegistry().IsAppliedAPISchema(parentClassTfType)
1037           Выбрасывает исключение — raise Exception("API schema '%s' inherits from " "incompatible base API schema '%s'. Both must be " "either applied API schemas or non-applied API " " schemas." % (classInfo.cppClassName, parentClassInfo.cppClassName))
1042         Если classInfo.isMultipleApply != \ Usd.SchemaRegistry().IsMultipleApplyAPISchema( parentClassTfType)
1045           Выбрасывает исключение — raise Exception("API schema '%s' inherits from " "incompatible base API schema '%s'. Both must be either" " single-apply or multiple-apply." % (classInfo.cppClassName, parentClassInfo.cppClassName))
1050 Возвращает (_GetLibName(sdfLayer), _GetLibPath(sdfLayer), _GetLibPrefix(sdfLayer), _GetTokensPrefix(sdfLayer), _GetUseExportAPI(sdfLayer), _GetLibTokens(sdfLayer), _SkipCodeGenForSchemaLib(stage), classes, reflectedClassInfos)
```

<a id="sym-2112173"></a>

## _WriteFile

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 1064 · function

```
_WriteFile(filePath, content, validate)
```

AST · строки 1064–1102

```
1065 Операция — import difflib
1068 Записывает в existingContent значение '\n'
1069 Записывает в content значение (content + '\n' if content and not content.endswith('\n') else content)
1071 Если os.path.exists(filePath)
1072   В контексте — with open(filePath, 'r') as fp
1073     Записывает в existingContent значение fp.read()
1074   Если existingContent == content
1075     Вызывает Print('\tunchanged %s' % filePath)
1076     Завершает вызов без значения
1081   Если validate
1082     Вызывает Print('Diff: ')
1083     Вызывает Print('\n'.join(difflib.unified_diff( existingContent.split('\n'), content.split('\n'))))
1086     Вызывает Print.Err('Error: validation failed, diffs found. ' 'Please rerun %s.' % PROGRAM_NAME)
1088     Вызывает sys.exit(1)
1089 Иначе
1090   Если validate
1091     Вызывает Print.Err('Error: validation failed, file %s does not exist. ' 'Please rerun %s.' % (os.path.basename(filePath), PROGRAM_NAME))
1094     Вызывает sys.exit(1)
1097 Защищённый блок — try
1098   В контексте — with open(filePath, 'w') as curfile
1099     Вызывает curfile.write(content)
1100     Вызывает Print('\t    wrote %s' % filePath)
1101   Обработчик исключения — except IOError as ioe
1102     Вызывает Print.Err('\t ', ioe)
```

<a id="sym-2112174"></a>

## _ExtractCustomCode

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 1104 · function

```
_ExtractCustomCode(filePath, default=None)
```

AST · строки 1104–1120

```
1105 Записывает в defaultTxt значение default if default else ''
1107 Если not os.path.exists(filePath)
1108   Возвращает defaultTxt
1110 Защищённый блок — try
1111   В контексте — with open(filePath, 'r') as src
1112     Записывает в existing значение src.read()
1113     Записывает в parts значение existing.split('// --(BEGIN CUSTOM CODE)--\n')
1114     Если len(parts) != 2 or not parts[1].strip()
1115       Возвращает defaultTxt
1116     Возвращает parts[1]
1118   Обработчик исключения — except Exception as e
1119     Вызывает Print.Err(e)
1120     Возвращает defaultTxt
```

<a id="sym-2112175"></a>

## _MakeValidToken

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 1122 · function

```
_MakeValidToken(tokenId, useLiteralIdentifier)
```

AST · строки 1122–1141

```
1123 Записывает в originalToken значение tokenId
1127 Если tokenId[0].isdigit()
1128   Записывает в tokenId значение '_' + tokenId
1129 Если not useLiteralIdentifier or ':' in tokenId
1130   Записывает в tokenId значение _CamelCase(tokenId)
1137 Если not Tf.IsValidIdentifier(tokenId)
1138   Записывает в tokenId значение Tf.MakeValidIdentifier(tokenId)
1139   Вызывает Print('Updated token {0} to a valid identifier {1}'.format( \ originalToken, tokenId))
1141 Возвращает tokenId
```

<a id="sym-2112176"></a>

## _AddToken

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 1144 · function

```
_AddToken(tokenDict, classTokenSet, tokenId, val, desc, useLiteralIdentifier=False)
```

AST · строки 1144–1204

```
1146 Операция — """tokenId must be an identifier"""
1148 Записывает в cppReservedKeywords значение [ "alignas", "alignof", "and", "and_eq", "asm", "atomic_cancel", "atomic_commit", "atomic_noexcept", "auto", "bitand", "bitor", "bool", "break", "case", "catch", "char", "char8_t", "char16_t", "char32_t", "class", "compl", "concept", "const", "consteval", "constexpr", "constinit", "const_cast", "continue", "co_await", "co_return", "co_yield", "decltype", "default", "delete", "do", "double", "dynamic_cast", "else", "enum", "explicit", "export", "extern", "false", "float", "for", "friend", "goto", "if", "inline", "int", "long", "mutable", "namespace", "new", "noexcept", "not", "not_eq", "nullptr", "operator", "or", "or_eq", "private", "protected", "public", "reflexpr", "register", "reinterpret_cast", "requires", "return", "short", "signed", "sizeof", "static", "static_assert", "static_cast", "struct", "switch", "synchronized", "template", "this", "thread_local", "throw", "true", "try", "typedef", "typeid", "typename", "union", "unsigned", "using", "virtual", "void", "volatile", "wchar_t", "while", "xor", "xor_eq", ]
1165 Записывает в pythonReservedKeywords значение keyword.kwlist
1170 Записывает в reserved значение set(cppReservedKeywords + keyword.kwlist + [ 'interface', 'None', ])
1175 Если not Tf.IsValidIdentifier(tokenId)
1176   Записывает в tokenId значение _MakeValidToken(tokenId, useLiteralIdentifier)
1177 Иначе, если not useLiteralIdentifier
1180   Записывает в tokenId значение _CamelCase(tokenId)
1183 Если tokenId in reserved
1184   Записывает в tokenId значение tokenId + '_'
1186 Если tokenId in tokenDict
1187   Записывает в token значение tokenDict[tokenId]
1190   Если token.value != val
1191     Выбрасывает исключение — raise Exception( 'Token identifiers must map to exactly one token value. ' 'One-to-Many mapping encountered: %s maps to \"%s\" and \"%s\"' % (token.id, token.value, val))
1197   Записывает в tokenDict[tokenId] значение token._replace( desc=token.desc + ', ' + desc)
1200 Иначе
1201   Записывает в tokenDict[tokenId] значение Token(tokenId, val, desc)
1203 Если classTokenSet is not None
1204   Вызывает classTokenSet.add(tokenId)
```

<a id="sym-2112177"></a>

## GatherTokens

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 1206 · function

```
GatherTokens(classes, libName, libTokens, includeSchemaIdentifierTokens = False)
```

AST · строки 1206–1338

```
1208 Записывает в tokenDict значение {}
1209 Записывает в schemaIdentifierTokensDict значение {}
1212 Цикл — for cls in classes
1214   Если includeSchemaIdentifierTokens
1218     Если cls.version == 0
1220       Вызывает _AddToken(schemaIdentifierTokensDict, None, cls.usdPrimTypeName, cls.usdPrimTypeName, 'Schema identifer and family for {}'.format(cls.cppClassName), useLiteralIdentifier=True)
1224     Иначе
1225       Вызывает _AddToken(schemaIdentifierTokensDict, None, cls.usdPrimTypeName, cls.usdPrimTypeName, 'Schema identifer for {}'.format(cls.cppClassName), useLiteralIdentifier=True)
1229       Вызывает _AddToken(schemaIdentifierTokensDict, None, cls.family, cls.family, 'Schema family for {}'.format(cls.cppClassName), useLiteralIdentifier=True)
1238   Цикл — for attr in sorted(cls.attrs.values(), key=lambda a: a.name.lower()): # Add Attribute Names to token set # For property names, camelCase all tokens irrespective of # useLiteralIdentifier, so that we are consistent in our attribute # naming when namespace prefix are provided and respect our coding # convention. (Example: namespacePrefix:attrName -> # namespacePrefixAttrName)
1246     Вызывает _AddToken(tokenDict, cls.tokens, attr.name, attr.generatedSchemaPropName, cls.cppClassName)
1250     Записывает в addTokenForFallback значение ( attr.typeName == Sdf.ValueTypeNames.Token and attr.fallback)
1252     Если addTokenForFallback
1253       Если attr.apiName != ''
1254         Записывает в desc значение 'Fallback value for %s::Get%sAttr()' % \ (cls.cppClassName, _ProperCase(attr.apiName))
1256       Иначе
1257         Записывает в desc значение 'Fallback value for %s schema attribute %s' % \ (cls.cppClassName, attr.generatedSchemaPropName)
1259       Вызывает _AddToken(tokenDict, cls.tokens, attr.fallback, attr.fallback, desc, cls.useLiteralIdentifier)
1263     Если attr.allowedTokens
1264       Цикл — for val in attr.allowedTokens: # Skip the fallback value if its in the allowed tokens as # we don't need to also say that fallback value is a # "possible value".
1268         Если addTokenForFallback and val == attr.fallback
1269           Переходит к следующей итерации — continue
1273         Если val != ''
1274           Если attr.apiName != ''
1275             Записывает в desc значение 'Possible value for %s::Get%sAttr()' % \ (cls.cppClassName, _ProperCase(attr.apiName))
1277           Иначе
1278             Записывает в desc значение 'Possible value for %s schema attribute %s' % \ (cls.cppClassName, attr.generatedSchemaPropName)
1280           Вызывает _AddToken(tokenDict, cls.tokens, val, val, desc, cls.useLiteralIdentifier)
1291   Цикл — for rel in cls.rels.values()
1292     Вызывает _AddToken(tokenDict, cls.tokens, rel.name, rel.generatedSchemaPropName, cls.cppClassName, True)
1296   Записывает в schemaTokens значение cls.customData.get("schemaTokens", {})
1297   Цикл — for token, tokenInfo in schemaTokens.items()
1298     Вызывает _AddToken(tokenDict, cls.tokens, token, tokenInfo.get("value", token), _SanitizeDoc(tokenInfo.get("doc", "Special token for the %s schema." % \ cls.cppClassName), ' '), True)
1305   Если cls.propertyNamespace
1306     Вызывает _AddToken(tokenDict, cls.tokens, cls.propertyNamespace.token, cls.propertyNamespace.prefix, "Property namespace prefix for the %s schema." \ % cls.cppClassName, True)
1312 Цикл — for token, tokenInfo in libTokens.items()
1313   Вызывает _AddToken(tokenDict, None, token, tokenInfo.get("value", token), _SanitizeDoc(tokenInfo.get("doc", "Special token for the %s library." % libName), ' '), True)
1323 Цикл — for token, tokenInfo in schemaIdentifierTokensDict.items()
1324   Записывает в poppedToken значение tokenDict.pop(token, None)
1325   Если poppedToken is not None
1326     Вызывает _AddToken(schemaIdentifierTokensDict, None, poppedToken.id, poppedToken.value, poppedToken.desc, True)
1332 Записывает в sortedTokens значение sorted( tokenDict.values(), key=lambda token: (token.id.lower(), token.id))
1334 Записывает в sortedSchemaIdentifierTokens значение sorted( schemaIdentifierTokensDict.values(), key=lambda token: (token.id.lower(), token.id))
1338 Возвращает sortedTokens + sortedSchemaIdentifierTokens
```

<a id="sym-2112178"></a>

## GenerateCode

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 1340 · function

```
GenerateCode(templatePath, codeGenPath, tokenData, classes, validate, namespaceOpen, namespaceClose, namespaceUsing, useExportAPI, env, headerTerminatorString, classInfos)
```

AST · строки 1340–1494

```
1346 Вызывает Print('Loading Templates from {0}'.format(templatePath))
1347 Защищённый блок — try
1348   Записывает в apiTemplate значение env.get_template('api.h')
1349   Записывает в headerTemplate значение env.get_template('schemaClass.h')
1350   Записывает в sourceTemplate значение env.get_template('schemaClass.cpp')
1351   Записывает в wrapTemplate значение env.get_template('wrapSchemaClass.cpp')
1352   Записывает в tokensHTemplate значение env.get_template('tokens.h')
1353   Записывает в tokensCppTemplate значение env.get_template('tokens.cpp')
1354   Записывает в tokensWrapTemplate значение env.get_template('wrapTokens.cpp')
1355   Обработчик исключения — except TemplateNotFound as tnf
1356     Выбрасывает исключение — raise RuntimeError("Template not found: {0}".format(str(tnf)))
1357   Обработчик исключения — except TemplateSyntaxError as tse
1358     Выбрасывает исключение — raise RuntimeError("Syntax error in template {0} at line {1}: {2}" .format(tse.filename, tse.lineno, tse))
1361 Если useExportAPI
1362   Вызывает Print('Writing API:')
1363   Вызывает _WriteFile(os.path.join(codeGenPath, 'api.h'), apiTemplate.render(), validate)
1367 Если tokenData
1368   Вызывает Print('Writing Schema Tokens:')
1370   Вызывает _WriteFile(os.path.join(codeGenPath, 'tokens.h'), tokensHTemplate.render(tokens=tokenData), validate)
1373   Вызывает _WriteFile(os.path.join(codeGenPath, 'tokens.cpp'), tokensCppTemplate.render(tokens=tokenData), validate)
1376   Вызывает _WriteFile(os.path.join(codeGenPath, 'wrapTokens.cpp'), tokensWrapTemplate.render(tokens=tokenData), validate)
1382 Вызывает Print('Generating Classes:')
1385 Цикл — for cls in classes: # Get whether there are any token valued attributes that will # be exposed in the C++ API.
1388   Записывает в hasTokenAttrs значение any( [(cls.attrs[attr].typeName == Sdf.ValueTypeNames.Token and cls.attrs[attr].apiName) for attr in cls.attrs])
1394   Записывает в clsHFilePath значение os.path.join(codeGenPath, cls.GetHeaderFile())
1397   Записывает в headerTerminatorString значение headerTerminatorString.strip()
1398   Если headerTerminatorString
1399     Записывает в headerTerminatorString значение '\n%s\n' % headerTerminatorString
1402   Записывает в reflectedSchemas значение []
1403   Если 'reflectedAPISchemas' in cls.customData
1405     Записывает в requestedReflectedSchemas значение cls.customData['reflectedAPISchemas']
1406     Записывает в reflectedAttrNames значение set()
1407     Записывает в reflectedRelNames значение set()
1410     Записывает в appliedSchemas значение cls.allAppliedAPISchemas
1411     Цикл — for schema in requestedReflectedSchemas
1412       Записывает в reflectedClsInfo значение classInfos[schema]
1416       Если reflectedClsInfo.schemaKind != "singleApplyAPI"
1417         Вызывает Print.Err("ERROR: reflectedAPISchemas can only be single-apply " "API schemas.", reflectedClsInfo.className, "is not single-apply.")
1420         Переходит к следующей итерации — continue
1423       Записывает в duplicates значение []
1424       Цикл — for attrName in reflectedClsInfo.attrs
1425         Если attrName in reflectedAttrNames
1426           Вызывает duplicates.append(attrName)
1427           Вызывает Print.Err("ERROR: Cannot reflect attribute ", attrName, "from built-in applied schema ", schema, " as it conflicts with an attribute of the " " same name in another reflected schema.")
1431         Иначе
1432           Вызывает reflectedAttrNames.add(attrName)
1434       Если len(duplicates) > 0
1435         Цикл — for duplicateAttr in duplicates
1436           Операция — del reflectedClsInfo.attrs[duplicateAttr]
1437           Вызывает reflectedClsInfo.attrOrder.remove(duplicateAttr)
1438         Записывает в classInfos[schema] значение reflectedClsInfo
1441       Записывает в duplicates значение []
1442       Цикл — for relName in reflectedClsInfo.rels
1443         Если relName in reflectedRelNames
1444           Вызывает duplicates.append(relName)
1445           Вызывает Print.Err("ERROR: Repeated relationship name ", relName, "present in ", schema, ".")
1447         Иначе
1448           Вызывает reflectedRelNames.add(relName)
1450       Если len(duplicates) > 0
1451         Цикл — for duplicateRel in duplicates
1452           Операция — del reflectedClsInfo.rels[duplicateRel]
1453           Вызывает reflectedClsInfo.relOrder.remove(duplicateRel)
1454         Записывает в classInfos[schema] значение reflectedClsInfo
1456       Если schema not in appliedSchemas
1457         Выбрасывает исключение — raise _GetSchemaDefException( "Schemas listed in reflectedAPISchemas must be applied " "schemas. This schema is not present in the apiSchemas metadata field.", schema)
1460       Если schema not in classInfos
1461         Вызывает Print.Err("ERROR: Unable to find definition of", schema, ".")
1462       Иначе
1463         Вызывает reflectedSchemas.append(schema)
1465   Записывает в customCode значение _ExtractCustomCode(clsHFilePath, default='};\n\n%s\n%s' % ( namespaceClose, headerTerminatorString))
1469   Вызывает _WriteFile(clsHFilePath, headerTemplate.render( cls=cls, hasTokenAttrs=hasTokenAttrs, appliedSchemas=reflectedSchemas, classes=classInfos) + customCode, validate)
1476   Записывает в clsCppFilePath значение os.path.join(codeGenPath, cls.GetCppFile())
1477   Записывает в customCode значение _ExtractCustomCode(clsCppFilePath)
1478   Вызывает _WriteFile(clsCppFilePath, sourceTemplate.render(cls=cls, appliedSchemas=reflectedSchemas, classes=classInfos) + customCode, validate)
1483   Записывает в clsWrapFilePath значение os.path.join(codeGenPath, cls.GetWrapFile())
1485   Если useExportAPI
1486     Записывает в customCode значение _ExtractCustomCode(clsWrapFilePath, default=( '\nnamespace {\n' '\nWRAP_CUSTOM {\n}\n' '\n}'))
1490   Иначе
1491     Записывает в customCode значение _ExtractCustomCode(clsWrapFilePath, default='\nWRAP_CUSTOM {\n}\n')
1493   Вызывает _WriteFile(clsWrapFilePath, wrapTemplate.render(cls=cls, appliedSchemas=reflectedSchemas, classes=classInfos) + customCode, validate)
```

<a id="sym-2112179"></a>

## _UpdatePlugInfoWithAPISchemaApplyInfo

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 1498 · function

```
_UpdatePlugInfoWithAPISchemaApplyInfo(clsDict, cls)
```

AST · строки 1498–1529

```
1500 Если not cls.isAppliedAPISchema
1501   Завершает вызов без значения
1504 Если cls.apiAutoApply
1505   Вызывает clsDict.update({API_AUTO_APPLY: list(cls.apiAutoApply)})
1508 Если cls.apiCanOnlyApply
1509   Вызывает clsDict.update({API_CAN_ONLY_APPLY: list(cls.apiCanOnlyApply)})
1512 Если cls.apiAllowedInstanceNames
1513   Вызывает clsDict.update( {API_ALLOWED_INSTANCE_NAMES: list(cls.apiAllowedInstanceNames)})
1518 Если cls.apiSchemaInstances
1519   Записывает в instancesDict значение {}
1520   Цикл — for k, v in cls.apiSchemaInstances.items()
1521     Записывает в instance значение {}
1523     Если v.get(API_CAN_ONLY_APPLY)
1524       Вызывает instance.update( {API_CAN_ONLY_APPLY: list(v.get(API_CAN_ONLY_APPLY))})
1526     Если instance
1527       Вызывает instancesDict.update({k : instance})
1528   Если instancesDict
1529     Вызывает clsDict.update({API_SCHEMA_INSTANCES: instancesDict})
```

<a id="sym-2112180"></a>

## GeneratePlugInfo

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 1531 · function

```
GeneratePlugInfo(templatePath, codeGenPath, classes, validate, env, skipCodeGen)
```

AST · строки 1531–1630

```
1537 Вызывает Print('Loading Templates from {0}'.format(templatePath))
1538 Защищённый блок — try
1539   Записывает в plugInfoTemplate значение env.get_template('plugInfo.json')
1540   Обработчик исключения — except TemplateNotFound as tnf
1541     Выбрасывает исключение — raise RuntimeError("Template not found: {0}".format(str(tnf)))
1542   Обработчик исключения — except TemplateSyntaxError as tse
1543     Выбрасывает исключение — raise RuntimeError("Syntax error in template {0} at line {1}: {2}" .format(tse.filename, tse.lineno, tse))
1549 Если classes
1550   Операция — import json
1552   Записывает в plugInfoFile значение os.path.join(codeGenPath, 'plugInfo.json')
1553   Если os.path.isfile(plugInfoFile)
1554     В контексте — with open(plugInfoFile, 'r') as fp
1555       Записывает в infoLines значение fp.readlines()
1556     Записывает в infoLines значение [l for l in infoLines if not l.strip().startswith('#')]
1559     Защищённый блок — try
1560       Записывает в info значение json.loads(''.join(infoLines))
1561       Обработчик исключения — except ValueError as ve
1562         Вызывает Print.Err('\t', 'reading', plugInfoFile)
1563   Иначе
1565     Защищённый блок — try
1566       Записывает в info значение json.loads(plugInfoTemplate.render())
1567       Обработчик исключения — except ValueError as ve
1568         Вызывает Print.Err('\t', ve, 'from template', plugInfoTemplate.filename)
1571   Если 'Plugins' in info
1572     Цикл — for pluginData in info.get('Plugins', {}): # Plugin 'Type' should default to a "resource" type instead of a # "library" if no code gen happens for this schema domain. # Note that if any explicit cpp code is included for this schema # domain, the plugin 'Type' needs to be manually updated in the # generated plugInfo.json to "library".
1578       Если skipCodeGen
1579         Записывает в pluginData["Type"] значение "resource"
1581       Если pluginData.get('Name') == env.globals['libraryName']
1582         Записывает в types значение (pluginData .setdefault('Info', {}) .setdefault('Types', {}))
1585         Выходит из ближайшего цикла или switch — break
1586     else
1587       Вызывает Print.Err('\t', 'Could not find plugin metadata section for', env.globals['libraryName'])
1589   Иначе
1590     Записывает в types значение info.setdefault('Types', {})
1593   Цикл — for tname in list(types.keys())
1594     Если types[tname].get('autoGenerated', False)
1595       Операция — del types[tname]
1597   Цикл — for cls in classes
1598     Записывает в clsDict значение dict()
1601     Если 'extraPlugInfo' in cls.customData
1602       Вызывает clsDict.update(cls.customData['extraPlugInfo'])
1603     Вызывает clsDict.update({'bases': [cls.parentCppClassName], 'autoGenerated': True })
1606     Вызывает clsDict.update({"schemaKind": cls.schemaKind})
1611     Вызывает _UpdatePlugInfoWithAPISchemaApplyInfo(clsDict, cls)
1615     Если cls.usdPrimTypeName != cls.cppClassName
1616       Записывает в clsDict['alias'] значение {'UsdSchemaBase': cls.usdPrimTypeName}
1619     Записывает в clsDict['schemaIdentifier'] значение cls.usdPrimTypeName
1621     Записывает в types[cls.cppClassName] значение clsDict
1623   Записывает в content значение (( "# Portions of this file auto-generated by %s.\n" "# Edits will survive regeneration except for comments and\n" "# changes to types with autoGenerated=true.\n" % os.path.basename(os.path.splitext(sys.argv[0])[0])) + json.dumps(info, indent=4, sort_keys=True, separators=(', ', ': ')))
1630   Вызывает _WriteFile(plugInfoFile, content, validate)
```

<a id="sym-2112181"></a>

## _MakeFlattenedRegistryLayer

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 1633 · function

```
_MakeFlattenedRegistryLayer(filePath)
```

AST · строки 1633–1677

```
1636 Записывает в stage значение Usd.Stage.Open(filePath)
1649 Вложенное определение — def mangle(typeName):
1651 Вложенное определение — def demangle(typeName):
1655 В контексте — with Usd.EditContext(stage, editTarget=stage.GetSessionLayer())
1656   Цикл — for cls in stage.GetPseudoRoot().GetAllChildren()
1657     Если cls.GetTypeName()
1658       Вызывает cls.SetTypeName(mangle(cls.GetTypeName()))
1660 Записывает в flatLayer значение stage.Flatten(addSourceFileComment=False)
1663 Цикл — for cls in flatLayer.rootPrims
1664   Если cls.typeName
1665     Записывает в cls.typeName значение demangle(cls.typeName)
1669 Цикл — for layer in stage.GetLayerStack()
1670   Цикл — for cls in layer.rootPrims
1671     Записывает в flatCls значение flatLayer.GetPrimAtPath(cls.path)
1672     Если cls.HasInfo('documentation')
1673       Вызывает flatCls.SetInfo('documentation', cls.documentation)
1674     Иначе
1675       Вызывает flatCls.ClearInfo('documentation')
1677 Возвращает flatLayer
```

<a id="sym-2112182"></a>

## _MakeFlattenedRegistryLayer::mangle

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 1649 · function

```
_MakeFlattenedRegistryLayer::mangle(typeName)
```

AST · строки 1649–1650

```
1650 Возвращает '__MANGLED_TO_AVOID_BUILTINS__' + typeName
```

<a id="sym-2112183"></a>

## _MakeFlattenedRegistryLayer::demangle

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 1651 · function

```
_MakeFlattenedRegistryLayer::demangle(typeName)
```

AST · строки 1651–1652

```
1652 Возвращает typeName.replace('__MANGLED_TO_AVOID_BUILTINS__', '')
```

<a id="sym-2112184"></a>

## _RenamePropertiesWithInstanceablePrefix

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 1679 · function

```
_RenamePropertiesWithInstanceablePrefix(usdPrim)
```

AST · строки 1679–1716

```
1687 Записывает в originalPropNames значение usdPrim.GetPropertyNames()
1688 Если not originalPropNames
1689   Завершает вызов без значения
1693 Записывает в namespacePrefix значение usdPrim.GetCustomDataByKey(PROPERTY_NAMESPACE_PREFIX)
1694 Если not namespacePrefix
1695   Выбрасывает исключение — raise _GetSchemaDefException("propertyNamespacePrefix " "must exist as a metadata field on multiple-apply " "API schemas with properties", usdPrim.GetPath())
1701 Цикл — for prop in usdPrim.GetProperties()
1702   Если prop.GetName() == INSTANCE_NAME_PLACEHOLDER
1703     Записывает в newPropName значение Usd.SchemaRegistry.MakeMultipleApplyNameTemplate( namespacePrefix, "")
1705   Иначе
1706     Записывает в newPropName значение Usd.SchemaRegistry.MakeMultipleApplyNameTemplate( namespacePrefix, prop.GetName())
1708   Если usdPrim.HasProperty(newPropName)
1709     Выбрасывает исключение — raise _GetSchemaDefException("Prefixed property name '%s' already " "exists as property base name in the schema." % newPropName, usdPrim.GetPath())
1712   Вызывает prop.FlattenTo(usdPrim, newPropName)
1715 Цикл — for name in originalPropNames
1716   Вызывает usdPrim.RemoveProperty(name)
```

<a id="sym-2112185"></a>

## _GetUserDocForSchemaObj

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 1718 · function

```
_GetUserDocForSchemaObj(obj, userDocSchemaObj)
```

AST · строки 1718–1748

```
1719 Операция — """
    Find brief user doc for a schema object, in either the specifically authored
    user doc info in userDocSchemaObj, or the schema obj itself.
    Returns brief user doc string (with leading and trailing whitespace 
    stripped) or None if no reasonable brief user doc found.
    """
1726 Если (userDocSchemaObj is not None and USERDOC_BRIEF in userDocSchemaObj.GetCustomData())
1728   Возвращает userDocSchemaObj.GetCustomData().get(USERDOC_BRIEF).strip()
1729 Иначе, если USERDOC_BRIEF in obj.customData
1731   Возвращает obj.customData.get(USERDOC_BRIEF).strip()
1732 Иначе, если obj.GetInfo('documentation')
1736   Записывает в sentenceExp значение r'\. |\.\n'
1737   Записывает в workDoc значение re.split(sentenceExp, obj.GetInfo('documentation'), maxsplit=1)[0].strip()
1740   Если len(workDoc) > MAX_LENGTH_FOR_USERDOCBRIEF
1741     Записывает в workDoc значение workDoc[:MAX_LENGTH_FOR_USERDOCBRIEF] + "..."
1742   Иначе
1744     Если len(workDoc) > 0 and not workDoc.endswith('.')
1745       Записывает в workDoc значение workDoc + '.'
1746   Возвращает workDoc
1747 Иначе
1748   Возвращает None
```

<a id="sym-2112186"></a>

## _UpdateUserDocForRegistry

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 1750 · function

```
_UpdateUserDocForRegistry(filePath, flatLayer)
```

AST · строки 1750–1786

```
1751 Операция — """
    Find the best source for "brief" user doc for the schema and apply it
    This is only done for the schema registry, and not for codegen
    """
1755 Записывает в briefDict значение {}
1757 Записывает в userDocSchemaFile значение os.path.join(os.path.dirname(os.path.abspath(filePath)), "userDoc", "schemaUserDoc.usda")
1759 Записывает в userDocStage значение None
1760 Если (os.path.isfile(userDocSchemaFile) and os.access(userDocSchemaFile, os.R_OK))
1761   Записывает в userDocStage значение Usd.Stage.Open(userDocSchemaFile)
1764 Цикл — for cls in flatLayer.rootPrims: # Ignore GLOBAL
1766   Если cls.name == "GLOBAL"
1767     Переходит к следующей итерации — continue
1768   Если userDocStage is not None
1769     Записывает в userDocCls значение userDocStage.GetPrimAtPath(cls.path)
1770     Если not userDocCls
1771       Записывает в userDocCls значение None
1772   Иначе
1773     Записывает в userDocCls значение None
1774   Записывает в briefUserDoc значение _GetUserDocForSchemaObj(cls, userDocCls)
1775   Если briefUserDoc is not None
1776     Записывает в briefDict[cls.path] значение briefUserDoc
1778   Цикл — for clsProp in cls.properties
1779     Если userDocCls is not None
1780       Записывает в userDocClsProp значение userDocCls.GetPropertyAtPath(clsProp.path)
1781     Иначе
1782       Записывает в userDocClsProp значение None
1783     Записывает в briefUserDoc значение _GetUserDocForSchemaObj(clsProp, userDocClsProp)
1784     Если briefUserDoc is not None
1785       Записывает в briefDict[clsProp.path] значение briefUserDoc
1786 Возвращает briefDict
```

<a id="sym-2112187"></a>

## GenerateRegistry

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 1788 · function

```
GenerateRegistry(codeGenPath, filePath, classes, validate, env)
```

AST · строки 1788–1941

```
1791 Записывает в flatLayer значение _MakeFlattenedRegistryLayer(filePath)
1797 Записывает в flatStage значение Usd.Stage.Open(flatLayer)
1801 Записывает в briefDict значение _UpdateUserDocForRegistry(filePath, flatLayer)
1807 Цикл — for cls in flatLayer.rootPrims
1808   Записывает в flatCls значение flatLayer.GetPrimAtPath(cls.path)
1809   Вызывает flatCls.ClearInfo('documentation')
1810   Цикл — for clsProp in cls.properties
1811     Записывает в flatClsProp значение flatCls.GetPropertyAtPath(clsProp.path)
1812     Вызывает flatClsProp.ClearInfo('documentation')
1814 Записывает в pathsToDelete значение []
1815 Записывает в primsToKeep значение {cls.usdPrimTypeName : cls for cls in classes}
1816 Если not flatStage.RemovePrim('/GLOBAL')
1817   Вызывает Print.Err("ERROR: Could not remove GLOBAL prim.")
1818 Записывает в allFallbackSchemaPrimTypes значение {}
1819 Цикл — for p in flatStage.GetPseudoRoot().GetAllChildren()
1820   Если p.GetName() not in primsToKeep
1821     Вызывает pathsToDelete.append(p.GetPath())
1822     Переходит к следующей итерации — continue
1826   Записывает в family, _ значение Usd.SchemaRegistry.ParseSchemaFamilyAndVersionFromIdentifier( p.GetName())
1828   Если family.endswith('API')
1829     Записывает в apiSchemaType значение p.GetCustomDataByKey(API_SCHEMA_TYPE) or SINGLE_APPLY
1830     Если apiSchemaType == MULTIPLE_APPLY
1831       Вызывает _RenamePropertiesWithInstanceablePrefix(p)
1839     Записывает в allowedAPIMetadata значение [ 'specifier', 'customData', 'documentation']
1844     Если apiSchemaType == SINGLE_APPLY or apiSchemaType == MULTIPLE_APPLY
1845       Вызывает allowedAPIMetadata.append('apiSchemas')
1848     Если apiSchemaType == SINGLE_APPLY
1849       Вызывает allowedAPIMetadata.append('propertyOrder')
1850       Вызывает allowedAPIMetadata.append('uiHints')
1852     Записывает в invalidMetadata значение [key for key in p.GetAllAuthoredMetadata().keys() if key not in allowedAPIMetadata]
1854     Если invalidMetadata
1855       Выбрасывает исключение — raise _GetSchemaDefException("Found invalid metadata fields " "%s in API schema definition. API schemas of type %s " "can only provide prim metadata fallbacks for %s" % ( str(invalidMetadata), apiSchemaType, str(allowedAPIMetadata) ), p.GetPath())
1862   Если p.HasAuthoredTypeName()
1863     Записывает в fallbackTypes значение p.GetCustomDataByKey(FALLBACK_TYPES)
1864     Если fallbackTypes
1865       Обновляет allFallbackSchemaPrimTypes[p.GetName()] операцией = \ с Vt.TokenArray(fallbackTypes)
1872   Записывает в appliedAPISchemas значение primsToKeep[p.GetName()].allAppliedAPISchemas
1873   Если appliedAPISchemas
1874     Вызывает p.SetMetadata('apiSchemas', Sdf.TokenListOp.CreateExplicit(appliedAPISchemas))
1877   Вызывает p.ClearCustomData()
1885   Цикл — for myproperty in p.GetAuthoredProperties()
1886     Вызывает myproperty.ClearCustomData()
1888   Записывает в apiSchemaOverridePropertyNames значение sorted( primsToKeep[p.GetName()].apiSchemaOverridePropertyNames)
1890   Если apiSchemaOverridePropertyNames
1891     Вызывает p.SetCustomDataByKey('apiSchemaOverridePropertyNames', Vt.TokenArray(apiSchemaOverridePropertyNames))
1898   Записывает в workPathStr значение p.GetPath()
1899   Если workPathStr in briefDict
1900     Вызывает p.SetCustomDataByKey(USERDOC_BRIEF, briefDict[workPathStr])
1901   Цикл — for myproperty in p.GetAuthoredProperties()
1902     Записывает в workPathStr значение myproperty.GetPath()
1903     Если Usd.SchemaRegistry.IsMultipleApplyNameTemplate( myproperty.GetName())
1910       Записывает в workPathStr значение myproperty.GetPrimPath().AppendProperty( myproperty.GetBaseName())
1912     Если workPathStr in briefDict
1913       Вызывает myproperty.SetCustomDataByKey(USERDOC_BRIEF, briefDict[workPathStr])
1916 Цикл — for p in pathsToDelete
1917   Вызывает flatStage.RemovePrim(p)
1920 Записывает в flatLayer.comment значение 'WARNING: THIS FILE IS GENERATED BY usdGenSchema. '\ ' DO NOT EDIT.'
1923 Если allFallbackSchemaPrimTypes
1924   Вызывает flatLayer.GetPrimAtPath('/').SetInfo(Usd.Tokens.fallbackPrimTypes, allFallbackSchemaPrimTypes)
1930 Вызывает Print('Generating Schematics:')
1931 Записывает в layerSource значение flatLayer.ExportToString()
1935 Записывает в layerSource значение layerSource.replace(r'\\em ', '')
1936 Записывает в layerSource значение layerSource.replace(r'\\li', '-')
1937 Записывает в layerSource значение re.sub(r'\\+ref [^\s]+ ', '', layerSource)
1938 Записывает в layerSource значение re.sub(r'\\+section [^\s]+ ', '', layerSource)
1940 Вызывает _WriteFile(os.path.join(codeGenPath, 'generatedSchema.usda'), layerSource, validate)
```

<a id="sym-2112188"></a>

## processChildren

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 1943 · function

```
processChildren(parent, parentToChildren, ret)
```

AST · строки 1943–1949

```
1945 Вызывает ret.append(parent)
1948 Цикл — for child in parentToChildren.get(parent.baseFileName, [])
1949   Вызывает processChildren(child, parentToChildren, ret)
```

<a id="sym-2112189"></a>

## getTopoSortedSchemas

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 1951 · function

```
getTopoSortedSchemas(classes)
```

AST · строки 1951–1971

```
1952 Записывает в classNames значение [x.baseFileName for x in classes]
1953 Записывает в parentToChildren значение dict()
1957 Записывает в roots значение []
1958 Цикл — for cls in classes
1959   Если cls.parentBaseFileName not in classNames
1960     Вызывает roots.append(cls)
1961   Иначе
1962     Записывает в children значение parentToChildren.get(cls.parentBaseFileName, [])
1963     Вызывает children.append(cls)
1964     Записывает в parentToChildren[cls.parentBaseFileName] значение children
1967 Записывает в ret значение []
1968 Цикл — for root in roots
1969   Вызывает processChildren(root, parentToChildren, ret)
1971 Возвращает ret
```

<a id="sym-2112190"></a>

## GenerateBuildHelpers

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 1973 · function

```
GenerateBuildHelpers(templatePath, codeGenPath, tokenData, classList, libName, validate, env)
```

AST · строки 1973–2016

```
1975 Вызывает Print('Generating Build Helper Files:')
1980 Вызывает Print('Loading Templates from {0}'.format(templatePath))
1981 Защищённый блок — try
1982   Записывает в moduleTemplate значение env.get_template('generatedSchema.module.h')
1983   Записывает в classesTemplate значение env.get_template('generatedSchema.classes.txt')
1984   Обработчик исключения — except TemplateNotFound as tnf
1985     Выбрасывает исключение — raise RuntimeError("Template not found: {0}".format(str(tnf)))
1986   Обработчик исключения — except TemplateSyntaxError as tse
1987     Выбрасывает исключение — raise RuntimeError("Syntax error in template {0} at line {1}: {2}" .format(tse.filename, tse.lineno, tse))
1990 Записывает в classes значение getTopoSortedSchemas(classList)
1993 Записывает в baseFileNames значение [classObj.baseFileName for classObj in classes]
1994 Записывает в wrapFileNames значение [classObj.GetWrapFile() for classObj in classes]
1995 Если tokenData
1996   Вызывает baseFileNames.append("tokens")
1997   Вызывает wrapFileNames.append("wrapTokens.cpp")
1998 Вызывает wrapFileNames.append("module.cpp")
2000 Записывает в classesFilePath значение os.path.join(codeGenPath, 'generatedSchema.classes.txt')
2001 Если not os.path.exists(classesFilePath)
2002   Вызывает open(classesFilePath, 'w+')
2003 Вызывает _WriteFile(classesFilePath, classesTemplate.render( publicClasses=sorted(baseFileNames), pythonModules=sorted(wrapFileNames), libName=libName), validate)
2009 Записывает в cppClassNames значение [classObj.cppClassName for classObj in classes]
2010 Вызывает cppClassNames.append(_ProperCase(libName + "Tokens"))
2012 Записывает в modulesFilePath значение os.path.join(codeGenPath, 'generatedSchema.module.h')
2013 Если not os.path.exists(modulesFilePath)
2014   Вызывает open(modulesFilePath, 'w+')
2015 Вызывает _WriteFile(modulesFilePath, moduleTemplate.render(pythonModules=cppClassNames), validate)
```

<a id="sym-2112191"></a>

## InitializeResolver

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdGenSchema.py, строка 2018 · function

```
InitializeResolver()
```

AST · строки 2018–2039

```
2019 Операция — """Initialize the resolver so that search paths pointing to schema.usda
    files are resolved to the directories where those files are installed"""
2022 Операция — from pxr import Ar, Plug
2026 Вызывает Ar.SetPreferredResolver('ArDefaultResolver')
2030 Записывает в resourcePaths значение set()
2031 Записывает в pr значение Plug.Registry()
2032 Цикл — for t in pr.GetAllDerivedTypes('UsdSchemaBase')
2033   Записывает в plugin значение pr.GetPluginForType(t)
2034   Если plugin
2035     Вызывает resourcePaths.add(plugin.resourcePath)
2039 Вызывает Ar.DefaultResolver.SetDefaultSearchPath(sorted(list(resourcePaths)))
```

<a id="sym-2112192"></a>

## _WriteFileIfNotPresent

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Usd/usdInitSchema.py, строка 33 · function

```
_WriteFileIfNotPresent(fileName, filePath, renderedTemplate, validate)
```

AST · строки 33–37

```
34 Если os.path.exists(filePath)
35   Вызывает Print("\t{0} is already present, skipping generation.".format(fileName))
36 Иначе
37   Вызывает _WriteFile(filePath, renderedTemplate, validate)
```

<a id="sym-2112193"></a>

## AddCmdlineArgs

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdAppUtils/cameraArgs.py, строка 8 · function

```
AddCmdlineArgs(argsParser, defaultValue=None, altHelpText='')
```

AST · строки 8–36

```
9 Операция — """
    Adds camera-related command line arguments to argsParser.

    The resulting 'camera' argument will be an Sdf.Path. If no value is given
    and defaultValue is not overridden, 'camera' will be a single-element path
    containing the primary camera name.
    """
16 Операция — from pxr import Sdf
18 Записывает в helpText значение altHelpText
19 Если not helpText
20   Записывает в helpText значение ( 'Which camera to use - may be given as either just the ' 'camera\'s prim name (i.e. just the last element in the prim ' 'path), or as a full prim path. Note that if only the prim name ' 'is used and more than one camera exists with that name, which ' 'one is used will effectively be random (default=%(default)s)')
30 Вложенное определение — def _ToSdfPath(inputArg):
35 Вызывает argsParser.add_argument('--camera', '-cam', action='store', type=_ToSdfPath, default=defaultValue, help=helpText)
```

<a id="sym-2112194"></a>

## AddCmdlineArgs::_ToSdfPath

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdAppUtils/cameraArgs.py, строка 30 · function

```
AddCmdlineArgs::_ToSdfPath(inputArg)
```

AST · строки 30–33

```
31 Если not inputArg
32   Возвращает Sdf.Path.emptyPath
33 Возвращает Sdf.Path(inputArg)
```

<a id="sym-2112195"></a>

## AddCmdlineArgs

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdAppUtils/colorArgs.py, строка 8 · function

```
AddCmdlineArgs(argsParser, defaultValue='sRGB', altHelpText='')
```

AST · строки 8–21

```
9 Операция — """
    Adds color-related command line arguments to argsParser.

    The resulting 'colorCorrectionMode' argument will be a Python string.
    """
14 Записывает в helpText значение altHelpText
15 Если not helpText
16   Записывает в helpText значение ( 'the color correction mode to use (default=%(default)s)')
19 Вызывает argsParser.add_argument('--colorCorrectionMode', '-color', action='store', type=str, default=defaultValue, choices=['disabled', 'sRGB', 'openColorIO'], help=helpText)
```

<a id="sym-2112196"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdAppUtils/complexityArgs.py, строка 20 · function

```
__init__(self, compId, name, value)
```

AST · строки 20–23

```
21 Записывает в self._id значение compId
22 Записывает в self._name значение name
23 Записывает в self._value значение value
```

<a id="sym-2112197"></a>

## __repr__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdAppUtils/complexityArgs.py, строка 25 · function

```
__repr__(self)
```

AST · строки 25–26

```
26 Возвращает self.id
```

<a id="sym-2112198"></a>

## id

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdAppUtils/complexityArgs.py, строка 29 · function

```
id(self)
```

AST · строки 29–30

```
30 Возвращает self._id
```

<a id="sym-2112199"></a>

## name

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdAppUtils/complexityArgs.py, строка 33 · function

```
name(self)
```

AST · строки 33–34

```
34 Возвращает self._name
```

<a id="sym-2112200"></a>

## value

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdAppUtils/complexityArgs.py, строка 37 · function

```
value(self)
```

AST · строки 37–38

```
38 Возвращает self._value
```

<a id="sym-2112201"></a>

## ordered

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdAppUtils/complexityArgs.py, строка 48 · function

```
ordered(cls)
```

AST · строки 48–52

```
49 Операция — """
    Get a tuple of all complexity levels in order.
    """
52 Возвращает cls._ordered
```

<a id="sym-2112202"></a>

## fromId

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdAppUtils/complexityArgs.py, строка 55 · function

```
fromId(cls, compId)
```

AST · строки 55–62

```
56 Операция — """
    Get a complexity from its identifier.
    """
59 Записывает в matches значение [comp for comp in cls._ordered if comp.id == compId]
60 Если len(matches) == 0
61   Выбрасывает исключение — raise ValueError("No complexity with id '{}'".format(compId))
62 Возвращает matches[0]
```

<a id="sym-2112203"></a>

## fromName

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdAppUtils/complexityArgs.py, строка 65 · function

```
fromName(cls, name)
```

AST · строки 65–72

```
66 Операция — """
    Get a complexity from its display name.
    """
69 Записывает в matches значение [comp for comp in cls._ordered if comp.name == name]
70 Если len(matches) == 0
71   Выбрасывает исключение — raise ValueError("No complexity with name '{}'".format(name))
72 Возвращает matches[0]
```

<a id="sym-2112204"></a>

## next

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdAppUtils/complexityArgs.py, строка 75 · function

```
next(cls, comp)
```

AST · строки 75–85

```
76 Операция — """
    Get the next highest level of complexity. If already at the highest
    level, return it.
    """
80 Если comp not in cls._ordered
81   Выбрасывает исключение — raise ValueError("Invalid complexity: {}".format(comp))
82 Записывает в nextIndex значение min( len(cls._ordered) - 1, cls._ordered.index(comp) + 1)
85 Возвращает cls._ordered[nextIndex]
```

<a id="sym-2112205"></a>

## prev

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdAppUtils/complexityArgs.py, строка 88 · function

```
prev(cls, comp)
```

AST · строки 88–96

```
89 Операция — """
    Get the next lowest level of complexity. If already at the lowest
    level, return it.
    """
93 Если comp not in cls._ordered
94   Выбрасывает исключение — raise ValueError("Invalid complexity: {}".format(comp))
95 Записывает в prevIndex значение max(0, cls._ordered.index(comp) - 1)
96 Возвращает cls._ordered[prevIndex]
```

<a id="sym-2112206"></a>

## AddCmdlineArgs

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdAppUtils/complexityArgs.py, строка 99 · function

```
AddCmdlineArgs(argsParser, defaultValue=RefinementComplexities.LOW, altHelpText='')
```

AST · строки 99–115

```
101 Операция — """
    Adds complexity-related command line arguments to argsParser.

    The resulting 'complexity' argument will be one of the standard
    RefinementComplexities.
    """
107 Записывает в helpText значение altHelpText
108 Если not helpText
109   Записывает в helpText значение ('level of refinement to use (default=%(default)s)')
111 Вызывает argsParser.add_argument('--complexity', '-c', action='store', type=RefinementComplexities.fromId, default=defaultValue, choices=[c for c in RefinementComplexities.ordered()], help=helpText)
```

<a id="sym-2112207"></a>

## _GetFloatStringPrecision

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdAppUtils/framesArgs.py, строка 8 · function

```
_GetFloatStringPrecision(floatString)
```

AST · строки 8–27

```
9 Операция — """
    Gets the floating point precision specified by floatString.

    floatString can either contain an actual float in string form, or it can be
    a frame placeholder. We simply split the string on the dot (.) and return
    the length of the part after the dot, if any.

    If there is no dot in the string, a precision of zero is assumed.
    """
18 Записывает в floatPrecision значение 0
20 Если not floatString
21   Возвращает floatPrecision
23 Записывает в floatStringParts значение floatString.split('.')
24 Если len(floatStringParts) > 1
25   Записывает в floatPrecision значение len(floatStringParts[1])
27 Возвращает floatPrecision
```

<a id="sym-2112208"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdAppUtils/framesArgs.py, строка 44 · function

```
__init__(self, frameSpec)
```

AST · строки 44–64

```
45 Операция — from pxr import UsdUtils
49 Записывает в self._minFloatPrecision значение 0
51 Записывает в self._timeCodeRanges значение []
52 Записывает в subFrameSpecs значение frameSpec.split(self.FRAMESPEC_SEPARATOR)
53 Цикл — for subFrameSpec in subFrameSpecs
54   Записывает в timeCodeRange значение UsdUtils.TimeCodeRange.CreateFromFrameSpec( subFrameSpec)
56   Вызывает self._timeCodeRanges.append(timeCodeRange)
58   Записывает в specParts значение subFrameSpec.split( UsdUtils.TimeCodeRange.Tokens.StrideSeparator)
60   Если len(specParts) == 2
61     Записывает в stride значение specParts[1]
62     Записывает в stridePrecision значение _GetFloatStringPrecision(stride)
63     Записывает в self._minFloatPrecision значение max(self._minFloatPrecision, stridePrecision)
```

<a id="sym-2112209"></a>

## __iter__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdAppUtils/framesArgs.py, строка 66 · function

```
__iter__(self)
```

AST · строки 66–69

```
67 Цикл — for timeCodeRange in self._timeCodeRanges
68   Цикл — for timeCode in timeCodeRange
69     Передаёт управление итератору — yield timeCode.GetValue()
```

<a id="sym-2112210"></a>

## minFloatPrecision

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdAppUtils/framesArgs.py, строка 72 · function

```
minFloatPrecision(self)
```

AST · строки 72–73

```
73 Возвращает self._minFloatPrecision
```

<a id="sym-2112211"></a>

## AddCmdlineArgs

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdAppUtils/framesArgs.py, строка 76 · function

```
AddCmdlineArgs(argsParser, altDefaultTimeHelpText='', altFramesHelpText='')
```

AST · строки 76–117

```
77 Операция — """
    Adds frame-related command line arguments to argsParser.

    The resulting 'frames' argument will be an iterable of UsdTimeCodes.

    If no command-line arguments are given, 'frames' will be a list containing
    the startTimeCode from the usdStage, using UsdStage::GetStartTimeCode(). 
    If '--defaultTime' is given, 'frames' will be a list containing only 
    Usd.TimeCode.Default(). Otherwise, '--frames' must be given a FrameSpec (or 
    a comma-separated list of multiple FrameSpecs), and 'frames' will be a 
    FrameSpecIterator which when iterated will yield the time codes specified 
    by the FrameSpec(s) as floats.
    """
90 Записывает в timeGroup значение argsParser.add_mutually_exclusive_group()
92 Записывает в helpText значение altDefaultTimeHelpText
93 Если not helpText
94   Записывает в helpText значение ( 'explicitly operate at the Default time code (the default ' 'behavior is to operate at the startTimeCode authored on the ' 'UsdStage which defaults to 0.0)')
98 Вызывает timeGroup.add_argument('--defaultTime', '-d', action='store_true', dest='defaultTime', help=helpText)
101 Записывает в helpText значение altFramesHelpText
102 Если not helpText
103   Записывает в helpText значение ( 'specify FrameSpec(s) of the time codes to operate on - A ' 'FrameSpec consists of up to three floating point values for the ' 'start time code, end time code, and stride of a time code range. ' 'A single time code can be specified, or a start and end time ' 'code can be specified separated by a colon (:). When a start ' 'and end time code are specified, the stride may optionally be ' 'specified as well, separating it from the start and end time ' 'codes with (x). Multiple FrameSpecs can be combined as a ' 'comma-separated list. The following are examples of valid ' 'FrameSpecs: 123 - 101:105 - 105:101 - 101:109x2 - 101:110x2 - ' '101:104x0.5')
115 Вызывает timeGroup.add_argument('--frames', '-f', action='store', type=str, dest='frames', metavar='FRAMESPEC[,FRAMESPEC...]', help=helpText)
```

<a id="sym-2112212"></a>

## GetFramePlaceholder

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdAppUtils/framesArgs.py, строка 119 · function

```
GetFramePlaceholder(frameFormat)
```

AST · строки 119–143

```
120 Операция — """
    Gets the frame placeholder in a frame format string.

    This function expects the input frameFormat string to contain exactly one
    frame placeholder. The placeholder must be composed of exactly one or two
    groups of one or more hashes ('#'), and if there are two, they must be
    separated by a dot ('.').

    If no such placeholder exists in the frame format string, None is returned.
    """
130 Если not frameFormat
131   Возвращает None
133 Операция — import re
135 Записывает в PLACEHOLDER_PATTERN значение r'^[^#]*(?P<placeholder>#+(\.#+)?)[^#]*$'
137 Записывает в matches значение re.search(PLACEHOLDER_PATTERN, frameFormat)
138 Если not matches
139   Возвращает None
141 Записывает в placeholder значение matches.group(1)
143 Возвращает placeholder
```

<a id="sym-2112213"></a>

## ConvertFramePlaceholderToFloatSpec

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdAppUtils/framesArgs.py, строка 145 · function

```
ConvertFramePlaceholderToFloatSpec(frameFormat)
```

AST · строки 145–191

```
146 Операция — """
    Converts the frame placeholder in a frame format string to a Python
    {}-style float specifier for use with string.format().

    This function expects the input frameFormat string to contain exactly one
    frame placeholder. The placeholder must be composed of exactly one or two
    groups of one or more hashes ('#'), and if there are two, they must be
    separated by a dot ('.').

    The hashes after the dot indicate the floating point precision to use in
    the frame numbers inserted into the frame format string. If there is only
    a single group of hashes, the precision is zero and the inserted frame
    numbers will be integer values.

    The overall width of the frame placeholder specifies the minimum width to
    use when inserting frame numbers into the frame format string. Formatted
    frame numbers smaller than the minimum width will be zero-padded on the
    left until they reach the minimum width.

    If the input frame format string does not contain exactly one frame
    placeholder, this function will return None, indicating that this frame
    format string cannot be used when operating with a frame range.
    """
169 Записывает в placeholder значение GetFramePlaceholder(frameFormat)
170 Если not placeholder
171   Возвращает None
174 Записывает в specFill значение 0
177 Записывает в specWidth значение len(placeholder)
181 Записывает в specPrecision значение 0
182 Записывает в parts значение placeholder.split('.')
183 Если len(parts) > 1
184   Записывает в specPrecision значение len(parts[1])
186 Записывает в floatSpec значение ('{frame:' + '{fill}{width}.{precision}f'.format(fill=specFill, width=specWidth, precision=specPrecision) + '}')
191 Возвращает frameFormat.replace(placeholder, floatSpec)
```

<a id="sym-2112214"></a>

## ValidateCmdlineArgs

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdAppUtils/framesArgs.py, строка 193 · function

```
ValidateCmdlineArgs(argsParser, args, usdStage, frameFormatArgName=None)
```

AST · строки 193–254

```
194 Операция — """
    Validates the frame-related arguments in args parsed by argsParser.

    This populates 'frames' with the appropriate iterable based on the
    command-line arguments given, so it should be called after parse_args() is
    called on argsParser.

    When working with frame ranges, particularly when writing out images for
    each frame, it is common to also have command-line arguments such as an
    output image path for specifying where those images should be written. The
    value given to this argument should include a frame placeholder so that it
    can have the appropriate time code inserted. If the application has such an
    argument, its name can be specified using frameFormatArgName. That arg will
    be checked to ensure that it has a frame placeholder and it will be given
    a value with that placeholder replaced with a Python format specifier so
    that the value is ready to use with the str.format(frame=<timeCode>)
    method. If a frame range is not provided as an argument, then it is an
    error to include a frame placeholder in the frame format string.
    """
213 Операция — from pxr import Usd
215 Записывает в framePlaceholder значение None
216 Записывает в frameFormat значение None
217 Если frameFormatArgName is not None
218   Записывает в frameFormat значение getattr(args, frameFormatArgName)
219   Записывает в framePlaceholder значение GetFramePlaceholder(frameFormat)
220   Записывает в frameFormat значение ConvertFramePlaceholderToFloatSpec(frameFormat)
222 Если args.frames
223   Записывает в args.frames значение FrameSpecIterator(args.frames)
225   Если frameFormatArgName is not None
226     Если not frameFormat
227       Вызывает argsParser.error('%s must contain exactly one frame number ' 'placeholder of the form "###"" or "###.###". Note that ' 'the number of hash marks is variable in each group.' % frameFormatArgName)
232     Записывает в placeholderPrecision значение _GetFloatStringPrecision(framePlaceholder)
234     Если placeholderPrecision < args.frames.minFloatPrecision
235       Вызывает argsParser.error('The given FrameSpecs require a minimum ' 'floating point precision of %d, but the frame ' 'placeholder in %s only specified a precision of %d (%s). ' 'The precision of the frame placeholder must be equal to ' 'or greater than %d.' % (args.frames.minFloatPrecision, frameFormatArgName, placeholderPrecision, framePlaceholder,args.frames.minFloatPrecision))
243     Вызывает setattr(args, frameFormatArgName, frameFormat)
244 Иначе
245   Если frameFormat
246     Вызывает argsParser.error('%s cannot contain a frame number placeholder ' 'when not operating on a frame range.' % frameFormatArgName)
249   Если args.defaultTime
250     Записывает в args.frames значение [Usd.TimeCode.Default().GetValue()]
251   Иначе
252     Записывает в args.frames значение [usdStage.GetStartTimeCode()]
254 Возвращает args
```

<a id="sym-2112215"></a>

## GetAllPluginArguments

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdAppUtils/rendererArgs.py, строка 10 · function

```
GetAllPluginArguments()
```

AST · строки 10–17

```
11 Операция — """
    Returns argument strings for all the renderer plugins available.
    """
15 Операция — from pxr import UsdImagingGL
16 Возвращает [ UsdImagingGL.Engine.GetRendererDisplayName(pluginId) for pluginId in UsdImagingGL.Engine.GetRendererPlugins() ]
```

<a id="sym-2112216"></a>

## GetPluginIdFromArgument

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdAppUtils/rendererArgs.py, строка 20 · function

```
GetPluginIdFromArgument(argumentString)
```

AST · строки 20–31

```
21 Операция — """
    Returns plugin id, if found, for the passed in argument string.

    Valid argument strings are returned by GetAllPluginArguments().
    """
27 Операция — from pxr import UsdImagingGL
28 Цикл — for p in UsdImagingGL.Engine.GetRendererPlugins()
29   Если argumentString == UsdImagingGL.Engine.GetRendererDisplayName(p) or argumentString == p
30     Возвращает p
31 Возвращает None
```

<a id="sym-2112217"></a>

## AddCmdlineArgs

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdAppUtils/rendererArgs.py, строка 34 · function

```
AddCmdlineArgs(argsParser, altHelpText='')
```

AST · строки 34–72

```
35 Операция — """
    Adds Hydra renderer-related command line arguments to argsParser.

    The resulting 'rendererPlugin' argument will be a _RendererPlugin instance
    representing one of the available Hydra renderer plugins.
    """
41 Операция — from pxr import UsdImagingGL
43 Записывает в helpText значение altHelpText
44 Если not helpText
45   Записывает в helpText значение ( 'Hydra renderer plugin to use when generating images. "GL" and ' '"Storm" currently alias to the same renderer, Storm.')
49 Вложенное определение — class RendererChoices(list):
53 Записывает в renderers значение RendererChoices(GetAllPluginArguments())
59 Вызывает renderers.append('GL')
61 Вложенное определение — class ResolveStormAlias(argparse.Action):
68 Вызывает argsParser.add_argument('--renderer', '-r', dest='rendererPlugin', choices=renderers, help=helpText, action=ResolveStormAlias)
```

<a id="sym-2112218"></a>

## __contains__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdAppUtils/rendererArgs.py, строка 50 · function

```
__contains__(self, other)
```

AST · строки 50–51

```
51 Возвращает super().__contains__(other) or UsdImagingGL.Engine.GetRendererPlugins().__contains__(other)
```

<a id="sym-2112219"></a>

## __call__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdAppUtils/rendererArgs.py, строка 62 · function

```
__call__(self, parser, namespace, value, option_string)
```

AST · строки 62–66

```
63 Если value == 'Storm'
64   Вызывает setattr(namespace, self.dest, 'GL')
65 Иначе
66   Вызывает setattr(namespace, self.dest, value)
```

<a id="sym-2112220"></a>

## _IsPackageOrPackagedLayer

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 30 · function

```
_IsPackageOrPackagedLayer(layer)
```

AST · строки 30–32

```
31 Возвращает layer.GetFileFormat().IsPackage() or \ Ar.IsPackageRelativePath(layer.identifier)
```

<a id="sym-2112221"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 36 · function

```
__init__(self, verbose, consumerLevelChecks, assetLevelChecks)
```

AST · строки 36–42

```
37 Записывает в self._verbose значение verbose
38 Записывает в self._consumerLevelChecks значение consumerLevelChecks
39 Записывает в self._assetLevelChecks значение assetLevelChecks
40 Записывает в self._failedChecks значение []
41 Записывает в self._errors значение []
42 Записывает в self._warnings значение []
```

<a id="sym-2112222"></a>

## _AddFailedCheck

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 44 · function

```
_AddFailedCheck(self, msg)
```

AST · строки 44–45

```
45 Вызывает self._failedChecks.append(msg)
```

<a id="sym-2112223"></a>

## _AddError

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 47 · function

```
_AddError(self, msg)
```

AST · строки 47–48

```
48 Вызывает self._errors.append(msg)
```

<a id="sym-2112224"></a>

## _AddWarning

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 50 · function

```
_AddWarning(self, msg)
```

AST · строки 50–51

```
51 Вызывает self._warnings.append(msg)
```

<a id="sym-2112225"></a>

## _Msg

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 53 · function

```
_Msg(self, msg)
```

AST · строки 53–55

```
54 Если self._verbose
55   Вызывает print(msg)
```

<a id="sym-2112226"></a>

## GetFailedChecks

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 57 · function

```
GetFailedChecks(self)
```

AST · строки 57–58

```
58 Возвращает self._failedChecks
```

<a id="sym-2112227"></a>

## GetErrors

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 60 · function

```
GetErrors(self)
```

AST · строки 60–61

```
61 Возвращает self._errors
```

<a id="sym-2112228"></a>

## GetWarnings

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 63 · function

```
GetWarnings(self)
```

AST · строки 63–64

```
64 Возвращает self._warnings
```

<a id="sym-2112229"></a>

## CheckStage

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 77 · function

```
CheckStage(self, usdStage)
```

AST · строки 77–79

```
78 Операция — """ Check the given usdStage. """
79 Операция — pass
```

<a id="sym-2112230"></a>

## CheckDiagnostics

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 81 · function

```
CheckDiagnostics(self, diagnostics)
```

AST · строки 81–86

```
82 Операция — """ Check the diagnostic messages that were generated when opening the 
        USD stage. The diagnostic messages are collected using a 
        UsdUtilsCoalescingDiagnosticDelegate.
    """
86 Операция — pass
```

<a id="sym-2112231"></a>

## CheckUnresolvedPaths

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 88 · function

```
CheckUnresolvedPaths(self, unresolvedPaths)
```

AST · строки 88–92

```
89 Операция — """ Check or process any unresolved asset paths that were found when 
        analysing the dependencies.
    """
92 Операция — pass
```

<a id="sym-2112232"></a>

## CheckDependencies

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 94 · function

```
CheckDependencies(self, usdStage, layerDeps, assetDeps)
```

AST · строки 94–98

```
95 Операция — """ Check usdStage's layer and asset dependencies that were gathered 
        using UsdUtils.ComputeAllDependencies().
    """
98 Операция — pass
```

<a id="sym-2112233"></a>

## CheckLayer

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 100 · function

```
CheckLayer(self, layer)
```

AST · строки 100–102

```
101 Операция — """ Check the given SdfLayer. """
102 Операция — pass
```

<a id="sym-2112234"></a>

## CheckZipFile

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 104 · function

```
CheckZipFile(self, zipFile, packagePath)
```

AST · строки 104–108

```
105 Операция — """ Check the zipFile object created by opening the package at path 
        packagePath.
    """
108 Операция — pass
```

<a id="sym-2112235"></a>

## CheckPrim

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 110 · function

```
CheckPrim(self, prim)
```

AST · строки 110–114

```
111 Операция — """ Check the given prim, which may only exist is a specific combination
        of variant selections on the UsdStage.
    """
114 Операция — pass
```

<a id="sym-2112236"></a>

## ResetCaches

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 116 · function

```
ResetCaches(self)
```

AST · строки 116–120

```
117 Операция — """ Reset any caches the rule owns.  Called whenever stage authoring
    occurs, such as when we iterate through VariantSet combinations.
    """
120 Операция — pass
```

<a id="sym-2112237"></a>

## GetDescription

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 126 · function

```
GetDescription()
```

AST · строки 126–128

```
127 Возвращает "Files within a usdz package must be laid out properly, "\ "i.e. they should be aligned to 64 bytes."
```

<a id="sym-2112238"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 130 · function

```
__init__(self, verbose, consumerLevelChecks, assetLevelChecks)
```

AST · строки 130–133

```
131 Вызывает super(ByteAlignmentChecker, self).__init__(verbose, consumerLevelChecks, assetLevelChecks)
```

<a id="sym-2112239"></a>

## CheckZipFile

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 135 · function

```
CheckZipFile(self, zipFile, packagePath)
```

AST · строки 135–144

```
136 Записывает в fileNames значение zipFile.GetFileNames()
137 Цикл — for fileName in fileNames
138   Записывает в fileExt значение Ar.GetResolver().GetExtension(fileName)
139   Записывает в fileInfo значение zipFile.GetFileInfo(fileName)
140   Записывает в offset значение fileInfo.dataOffset
141   Если offset % 64 != 0
142     Вызывает self._AddFailedCheck("File '%s' in package '%s' has an " "invalid offset %s." % (fileName, packagePath, offset))
```

<a id="sym-2112240"></a>

## GetDescription

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 148 · function

```
GetDescription()
```

AST · строки 148–150

```
149 Возвращает "Files within a usdz package should not be compressed or "\ "encrypted."
```

<a id="sym-2112241"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 152 · function

```
__init__(self, verbose, consumerLevelChecks, assetLevelChecks)
```

AST · строки 152–155

```
153 Вызывает super(CompressionChecker, self).__init__(verbose, consumerLevelChecks, assetLevelChecks)
```

<a id="sym-2112242"></a>

## CheckZipFile

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 157 · function

```
CheckZipFile(self, zipFile, packagePath)
```

AST · строки 157–167

```
158 Записывает в fileNames значение zipFile.GetFileNames()
159 Цикл — for fileName in fileNames
160   Записывает в fileExt значение Ar.GetResolver().GetExtension(fileName)
161   Записывает в fileInfo значение zipFile.GetFileInfo(fileName)
162   Если fileInfo.compressionMethod != 0
163     Вызывает self._AddFailedCheck("File '%s' in package '%s' has " "compression. Compression method is '%s', actual size " "is %s. Uncompressed size is %s." % ( fileName, packagePath, fileInfo.compressionMethod, fileInfo.size, fileInfo.uncompressedSize))
```

<a id="sym-2112243"></a>

## GetDescription

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 171 · function

```
GetDescription()
```

AST · строки 171–174

```
172 Возвращает "The composed USD stage should not contain any unresolvable"\ " asset dependencies (in every possible variation of the "\ "asset), when using the default asset resolver. "
```

<a id="sym-2112244"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 176 · function

```
__init__(self, verbose, consumerLevelChecks, assetLevelChecks)
```

AST · строки 176–179

```
177 Вызывает super(MissingReferenceChecker, self).__init__(verbose, consumerLevelChecks, assetLevelChecks)
```

<a id="sym-2112245"></a>

## CheckDiagnostics

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 181 · function

```
CheckDiagnostics(self, diagnostics)
```

AST · строки 181–188

```
182 Цикл — for diag in diagnostics: # "_ReportErrors" is the name of the function that issues # warnings about unresolved references, sublayers and other # composition arcs.
186   Если '_ReportErrors' in diag.sourceFunction and \ 'usd/stage.cpp' in diag.sourceFileName
188     Вызывает self._AddFailedCheck(diag.commentary)
```

<a id="sym-2112246"></a>

## CheckUnresolvedPaths

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 190 · function

```
CheckUnresolvedPaths(self, unresolvedPaths)
```

AST · строки 190–193

```
191 Цикл — for unresolvedPath in unresolvedPaths
192   Вызывает self._AddFailedCheck("Found unresolvable external dependency " "'%s'." % unresolvedPath)
```

<a id="sym-2112247"></a>

## GetDescription

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 197 · function

```
GetDescription()
```

AST · строки 197–201

```
198 Возвращает """All stages should declare their 'upAxis' and 'metersPerUnit'.  
Stages that can be consumed as referencable assets should furthermore have
a valid 'defaultPrim' declared, and stages meant for consumer-level packaging
should always have upAxis set to 'Y'"""
```

<a id="sym-2112248"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 203 · function

```
__init__(self, verbose, consumerLevelChecks, assetLevelChecks)
```

AST · строки 203–206

```
204 Вызывает super(StageMetadataChecker, self).__init__(verbose, consumerLevelChecks, assetLevelChecks)
```

<a id="sym-2112249"></a>

## CheckStage

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 208 · function

```
CheckStage(self, usdStage)
```

AST · строки 208–226

```
209 Операция — from pxr import UsdGeom
211 Если not usdStage.HasAuthoredMetadata(UsdGeom.Tokens.upAxis)
212   Вызывает self._AddFailedCheck("Stage does not specify an upAxis.")
213 Иначе, если self._consumerLevelChecks
214   Записывает в upAxis значение UsdGeom.GetStageUpAxis(usdStage)
215   Если upAxis != UsdGeom.Tokens.y
216     Вызывает self._AddFailedCheck("Stage specifies upAxis '%s'. upAxis should" " be '%s'." % (upAxis, UsdGeom.Tokens.y))
219 Если not usdStage.HasAuthoredMetadata(UsdGeom.Tokens.metersPerUnit)
220   Вызывает self._AddFailedCheck("Stage does not specify its linear scale " "in metersPerUnit.")
223 Если self._assetLevelChecks
224   Записывает в defaultPrim значение usdStage.GetDefaultPrim()
225   Если not defaultPrim
226     Вызывает self._AddFailedCheck("Stage has missing or invalid defaultPrim.")
```

<a id="sym-2112250"></a>

## GetDescription

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 240 · function

```
GetDescription()
```

AST · строки 240–242

```
241 Возвращает """Texture files should be readable by intended client 
(only .jpg, .jpeg or .png for consumer-level USDZ)."""
```

<a id="sym-2112251"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 244 · function

```
__init__(self, verbose, consumerLevelChecks, assetLevelChecks)
```

AST · строки 244–249

```
246 Вызывает super(TextureChecker, self).__init__(verbose, consumerLevelChecks, assetLevelChecks)
249 Записывает в self._allowedFormats значение None
```

<a id="sym-2112252"></a>

## CheckStage

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 251 · function

```
CheckStage(self, usdStage)
```

AST · строки 251–259

```
254 Записывает в rootLayer значение usdStage.GetRootLayer()
255 Если rootLayer.GetFileFormat().IsPackage() or self._consumerLevelChecks
256   Записывает в self._allowedFormats значение list(TextureChecker._basicUSDZImageFormats)
257 Иначе
258   Вызывает self._Msg("Not performing texture format checks for general " "USD asset")
```

<a id="sym-2112253"></a>

## _CheckTexture

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 262 · function

```
_CheckTexture(self, texAssetPath, inputPath)
```

AST · строки 262–271

```
263 Вызывает self._Msg("Checking texture <%s>." % texAssetPath)
264 Записывает в texFileExt значение Ar.GetResolver().GetExtension(texAssetPath).lower()
265 Если (self._consumerLevelChecks and texFileExt in TextureChecker._unsupportedImageFormats)
267   Вызывает self._AddFailedCheck("Texture <%s> with asset @%s@ has non-portable " "file format." % (inputPath, texAssetPath))
269 Иначе, если texFileExt not in self._allowedFormats
270   Вызывает self._AddFailedCheck("Texture <%s> with asset @%s@ has unknown " "file format." % (inputPath, texAssetPath))
```

<a id="sym-2112254"></a>

## CheckPrim

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 273 · function

```
CheckPrim(self, prim)
```

AST · строки 273–300

```
276 Операция — from pxr import Sdf, Usd, UsdShade
280 Если self._allowedFormats is None or not prim.GetTypeName()
281   Завершает вызов без значения
284 Записывает в connectable значение UsdShade.ConnectableAPI(prim)
285 Если not connectable
286   Завершает вызов без значения
288 Записывает в shaderInputs значение connectable.GetInputs()
289 Цикл — for ip in shaderInputs
290   Записывает в attrPath значение ip.GetAttr().GetPath()
291   Если ip.GetTypeName() == Sdf.ValueTypeNames.Asset
292     Записывает в texFilePath значение ip.Get(Usd.TimeCode.EarliestTime())
294     Если texFilePath
295       Вызывает self._CheckTexture(texFilePath.path, attrPath)
296   Иначе, если ip.GetTypeName() == Sdf.ValueTypeNames.AssetArray
297     Записывает в texPathArray значение ip.Get(Usd.TimeCode.EarliestTime())
298     Если texPathArray
299       Цикл — for texPath in texPathArray
300         Вызывает self._CheckTexture(texPath, attrPath)
```

<a id="sym-2112255"></a>

## GetDescription

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 304 · function

```
GetDescription()
```

AST · строки 304–309

```
305 Возвращает """Check for basic prim encapsulation rules:
- Boundables may not be nested under Gprims
- Connectable prims (e.g. Shader, Material, etc) can only be nested 
  inside other Container-like Connectable prims. Container-like prims
  include Material, NodeGraph, Light, LightFilter, and *exclude Shader*"""
```

<a id="sym-2112256"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 311 · function

```
__init__(self, verbose, consumerLevelChecks, assetLevelChecks)
```

AST · строки 311–315

```
312 Вызывает super(PrimEncapsulationChecker, self).__init__(verbose, consumerLevelChecks, assetLevelChecks)
315 Вызывает self.ResetCaches()
```

<a id="sym-2112257"></a>

## _HasGprimAncestor

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 317 · function

```
_HasGprimAncestor(self, prim)
```

AST · строки 317–329

```
318 Операция — from pxr import Sdf, UsdGeom
319 Записывает в path значение prim.GetPath()
320 Если path in self._hasGprimInPathMap
321   Возвращает self._hasGprimInPathMap[path]
322 Иначе, если path == Sdf.Path.absoluteRootPath
323   Записывает в self._hasGprimInPathMap[path] значение False
324   Возвращает False
325 Иначе
326   Записывает в val значение (self._HasGprimAncestor(prim.GetParent()) or prim.IsA(UsdGeom.Gprim))
328   Записывает в self._hasGprimInPathMap[path] значение val
329   Возвращает val
```

<a id="sym-2112258"></a>

## _FindConnectableAncestor

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 331 · function

```
_FindConnectableAncestor(self, prim)
```

AST · строки 331–348

```
332 Операция — from pxr import Sdf, UsdShade
333 Записывает в path значение prim.GetPath()
334 Если path in self._connectableAncestorMap
335   Возвращает self._connectableAncestorMap[path]
336 Иначе, если path == Sdf.Path.absoluteRootPath
337   Записывает в self._connectableAncestorMap[path] значение None
338   Возвращает None
339 Иначе
340   Записывает в val значение self._FindConnectableAncestor(prim.GetParent())
343   Если prim.GetTypeName() and not val
344     Записывает в conn значение UsdShade.ConnectableAPI(prim)
345     Если conn
346       Записывает в val значение prim
347   Записывает в self._connectableAncestorMap[path] значение val
348   Возвращает val
```

<a id="sym-2112259"></a>

## CheckPrim

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 351 · function

```
CheckPrim(self, prim)
```

AST · строки 351–403

```
352 Операция — from pxr import UsdGeom, UsdShade
354 Записывает в parent значение prim.GetParent()
362 Если prim.IsA(UsdGeom.Boundable)
363   Если parent
364     Если self._HasGprimAncestor(parent)
365       Вызывает self._AddFailedCheck("Gprim <%s> has an ancestor prim that " "is also a Gprim, which is not allowed." % prim.GetPath())
369 Записывает в connectable значение UsdShade.ConnectableAPI(prim)
372 Если prim.GetTypeName() and connectable
373   Если parent
374     Записывает в pConnectable значение UsdShade.ConnectableAPI(parent)
375     Если not parent.GetTypeName()
376       Записывает в pConnectable значение None
377     Если pConnectable and not pConnectable.IsContainer()
381       Вызывает self._AddFailedCheck("Connectable %s <%s> cannot reside " "under a non-Container Connectable %s" % (prim.GetTypeName(), prim.GetPath(), parent.GetTypeName()))
386     Иначе, если not pConnectable
392       Записывает в connAnstr значение self._FindConnectableAncestor(parent)
393       Если connAnstr is not None
394         Вызывает self._AddFailedCheck("Connectable %s <%s> can only have" " Connectable Container ancestors" " up to %s ancestor <%s>, but its" " parent %s is a %s." % (prim.GetTypeName(), prim.GetPath(), connAnstr.GetTypeName(), connAnstr.GetPath(), parent.GetName(), parent.GetTypeName()))
```

<a id="sym-2112260"></a>

## ResetCaches

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 406 · function

```
ResetCaches(self)
```

AST · строки 406–408

```
407 Записывает в self._connectableAncestorMap значение dict()
408 Записывает в self._hasGprimInPathMap значение dict()
```

<a id="sym-2112261"></a>

## GetDescription

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 414 · function

```
GetDescription()
```

AST · строки 414–426

```
415 Возвращает """UsdUVTexture nodes that feed the _inputs:normals_ of a
UsdPreviewSurface must ensure that the data is encoded and scaled properly.
Specifically:
   - Since normals are expected to be in the range [(-1,-1,-1), (1,1,1)],
     the Texture node must transform 8-bit textures from their [0..1] range by
     setting its _inputs:scale_ to (2, 2, 2, 1) and 
     _inputs:bias_ to (-1, -1, -1, 0)
   - Normal map data is commonly expected to be linearly encoded.  However, many
     image-writing tools automatically set the profile of three-channel, 8-bit
     images to SRGB.  To prevent an unwanted transformation, the UsdUVTexture's
     _inputs:sourceColorSpace_ must be set to "raw".
"""
```

<a id="sym-2112262"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 427 · function

```
__init__(self, verbose, consumerLevelChecks, assetLevelChecks)
```

AST · строки 427–430

```
428 Вызывает super(NormalMapTextureChecker, self).__init__(verbose, consumerLevelChecks, assetLevelChecks)
```

<a id="sym-2112263"></a>

## _GetShaderId

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 432 · function

```
_GetShaderId(self, shader)
```

AST · строки 432–434

```
434 Возвращает shader.GetShaderId()
```

<a id="sym-2112264"></a>

## _TextureIs8Bit

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 436 · function

```
_TextureIs8Bit(self, asset)
```

AST · строки 436–443

```
440 Операция — from pxr import Ar
441 Записывает в ext значение Ar.GetResolver().GetExtension(asset.resolvedPath)
443 Возвращает ext in ["bmp", "tga", "jpg", "jpeg", "png", "tif"]
```

<a id="sym-2112265"></a>

## _GetInputValue

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 445 · function

```
_GetInputValue(self, shader, inputName)
```

AST · строки 445–458

```
446 Операция — from pxr import Usd, UsdShade
447 Записывает в input значение shader.GetInput(inputName)
448 Если not input
449   Возвращает None
452 Записывает в valueProducingAttrs значение UsdShade.Utils.GetValueProducingAttributes(input)
453 Если not valueProducingAttrs or len(valueProducingAttrs) != 1
454   Возвращает None
456 Если not UsdShade.Input.IsInput(valueProducingAttrs[0])
457   Возвращает None
458 Возвращает valueProducingAttrs[0].Get(Usd.TimeCode.EarliestTime())
```

<a id="sym-2112266"></a>

## CheckPrim

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 460 · function

```
CheckPrim(self, prim)
```

AST · строки 460–584

```
461 Операция — from pxr import UsdShade, Gf
462 Операция — from pxr.UsdShade import Utils as ShadeUtils
464 Если not prim.IsA(UsdShade.Shader)
465   Завершает вызов без значения
467 Записывает в shader значение UsdShade.Shader(prim)
468 Если not shader
469   Вызывает self._AddError("Invalid shader prim <%s>." % prim.GetPath())
470   Завершает вызов без значения
472 Записывает в shaderId значение self._GetShaderId(shader)
477 Если not shaderId or shaderId != NodeTypes.UsdPreviewSurface
478   Завершает вызов без значения
480 Записывает в normalInput значение shader.GetInput(ShaderProps.Normal)
481 Если not normalInput
482   Завершает вызов без значения
483 Записывает в valueProducingAttrs значение ShadeUtils.GetValueProducingAttributes(normalInput)
484 Если not valueProducingAttrs or valueProducingAttrs[0].GetPrim() == prim
485   Завершает вызов без значения
487 Записывает в sourcePrim значение valueProducingAttrs[0].GetPrim()
489 Записывает в sourceShader значение UsdShade.Shader(sourcePrim)
490 Если not sourceShader
493   Если UsdShade.ConnectableAPI(sourcePrim)
494     Завершает вызов без значения
495   Вызывает self._AddFailedCheck("%s.%s on prim <%s> is connected to a" " non-Shader prim." % \ (NodeTypes.UsdPreviewSurface, ShaderProps.Normal))
499   Завершает вызов без значения
501 Записывает в sourceId значение self._GetShaderId(sourceShader)
506 Если not sourceId or sourceId != NodeTypes.UsdUVTexture
507   Завершает вызов без значения
509 Записывает в texAsset значение self._GetInputValue(sourceShader, ShaderProps.File)
511 Если not texAsset or not texAsset.resolvedPath
512   Вызывает self._AddFailedCheck("%s prim <%s> has invalid or unresolvable " "inputs:file of @%s@" % \ (NodeTypes.UsdUVTexture, sourcePrim.GetPath(), texAsset.path if texAsset else ""))
517   Завершает вызов без значения
519 Если not self._TextureIs8Bit(texAsset)
522   Завершает вызов без значения
525 Записывает в colorSpace значение self._GetInputValue(sourceShader, ShaderProps.SourceColorSpace)
527 Если not colorSpace or not colorSpace == 'raw'
528   Вызывает self._AddError("%s prim <%s> that reads Normal Map @%s@ should " "set inputs:sourceColorSpace to 'raw'." % \ (NodeTypes.UsdUVTexture, sourcePrim.GetPath(), texAsset.path))
534 Записывает в bias значение self._GetInputValue(sourceShader, ShaderProps.Bias)
536 Записывает в scale значение self._GetInputValue(sourceShader, ShaderProps.Scale)
538 Если not (bias and scale and isinstance(bias, Gf.Vec4f) and isinstance(scale, Gf.Vec4f))
540   Вызывает self._AddError("%s prim <%s> reads 8 bit Normal Map @%s@, " "which requires that inputs:scale be set to " "(2, 2, 2, 1) and inputs:bias be set to " "(-1, -1, -1, 0) for proper interpretation as per " "the UsdPreviewSurface and UsdUVTexture docs." %\ (NodeTypes.UsdUVTexture, sourcePrim.GetPath(), texAsset.path))
548   Завершает вызов без значения
554 Обновляет nonCompliantScaleValues операцией = \ с (scale[0] != 2 or scale[1] != 2 or scale[2] != 2)
556 Если nonCompliantScaleValues
557   Вызывает self._AddWarning("%s prim <%s> reads an 8 bit Normal Map, " "but has non-standard inputs:scale value of %s." "inputs:scale must be set to (2, 2, 2, 1) so as " "fulfill the requirements of the normals to be " "in tangent space of [(-1,-1,-1), (1,1,1)] as " "documented in the UsdPreviewSurface and " "UsdUVTexture docs." %\ (NodeTypes.UsdUVTexture, sourcePrim.GetPath(), str(scale)))
575 Если (not nonCompliantScaleValues and (bias[0] != -1 or bias[1] != -1 or bias[2] != -1))
577   Вызывает self._AddWarning("%s prim <%s> reads an 8 bit Normal Map, but has " "non-standard inputs:bias value of %s. inputs:bias" " must be set to [-1,-1,-1,0] so as to fulfill the" "requirements of the normals to be in tangent " "space of [(-1,-1,-1), (1,1,1)] as documented in " "the UsdPreviewSurface and UsdUVTexture docs." %\ (NodeTypes.UsdUVTexture, sourcePrim.GetPath(), str(bias)))
```

<a id="sym-2112267"></a>

## GetDescription

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 588 · function

```
GetDescription()
```

AST · строки 588–590

```
589 Возвращает "A prim providing a material binding, must have " \ "MaterialBindingAPI applied on the prim."
```

<a id="sym-2112268"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 592 · function

```
__init__(self, verbose, consumerLevelChecks, assetLevelChecks)
```

AST · строки 592–595

```
593 Вызывает super(MaterialBindingAPIAppliedChecker, self).__init__(verbose, consumerLevelChecks, assetLevelChecks)
```

<a id="sym-2112269"></a>

## CheckPrim

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 597 · function

```
CheckPrim(self, prim)
```

AST · строки 597–605

```
598 Операция — from pxr import UsdShade
599 Записывает в numMaterialBindings значение len([rel for rel in prim.GetRelationships() \ if rel.GetName().startswith(UsdShade.Tokens.materialBinding)])
601 Если ( (numMaterialBindings > 0) and not prim.HasAPI(UsdShade.MaterialBindingAPI))
603   Вызывает self._AddFailedCheck("Found material bindings but no " \ "MaterialBindingAPI applied on the prim <%s>." \ % prim.GetPath())
```

<a id="sym-2112270"></a>

## GetDescription

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 609 · function

```
GetDescription()
```

AST · строки 609–611

```
610 Возвращает "A prim providing skelBinding properties, must have " \ "SkelBindingAPI applied on the prim."
```

<a id="sym-2112271"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 613 · function

```
__init__(self, verbose, consumerLevelChecks, assetLevelChecks)
```

AST · строки 613–620

```
614 Операция — from pxr import Usd
615 Записывает в usdSchemaRegistry значение Usd.SchemaRegistry()
616 Записывает в primDef значение usdSchemaRegistry.BuildComposedPrimDefinition("", ["SkelBindingAPI"])
618 Записывает в self._skelBindingAPIProps значение primDef.GetPropertyNames()
619 Вызывает super(SkelBindingAPIAppliedChecker, self).__init__(verbose, consumerLevelChecks, assetLevelChecks)
```

<a id="sym-2112272"></a>

## CheckPrim

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 622 · function

```
CheckPrim(self, prim)
```

AST · строки 622–645

```
623 Операция — from pxr import UsdSkel
624 Если not prim.HasAPI(UsdSkel.BindingAPI)
625   Записывает в primProperties значение prim.GetPropertyNames()
626   Цикл — for skelProperty in self._skelBindingAPIProps
627     Если skelProperty in primProperties
628       Вызывает self._AddFailedCheck("Found a UsdSkelBinding property " \ "(%s) , but no SkelBindingAPI applied on the prim " \ "<%s>." %(skelProperty, prim.GetPath()))
631       Завершает вызов без значения
632 Иначе
636   Если prim.GetTypeName() == UsdSkel.Tokens.SkelRoot
637     Завершает вызов без значения
638   Записывает в parentPrim значение prim.GetParent()
639   Цикл с условием — while not parentPrim.IsPseudoRoot()
640     Если parentPrim.GetTypeName() == UsdSkel.Tokens.SkelRoot
641       Завершает вызов без значения
642     Записывает в parentPrim значение parentPrim.GetParent()
643   Вызывает self._AddFailedCheck("UsdSkelBindingAPI applied on a prim, which " \ "is not of type SkelRoot or is not rooted at a prim of " \ "type SkelRoot, as required by the UsdSkel schema.")
```

<a id="sym-2112273"></a>

## GetDescription

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 649 · function

```
GetDescription()
```

AST · строки 649–651

```
650 Возвращает "Shader prim's input types must be conforming to their " \ "appropriate Sdf types in the respective sdr shader."
```

<a id="sym-2112274"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 653 · function

```
__init__(self, verbose, consumerLevelChecks, assetLevelChecks)
```

AST · строки 653–656

```
654 Вызывает super(ShaderPropertyTypeConformanceChecker, self).__init__(verbose, consumerLevelChecks, assetLevelChecks)
```

<a id="sym-2112275"></a>

## _FillSdrNameToTypeMap

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 658 · function

```
_FillSdrNameToTypeMap(self, shadeNode, mapping)
```

AST · строки 658–662

```
659 Цикл — for inputName in shadeNode.GetShaderInputNames()
660   Записывает в prop значение shadeNode.GetShaderInput(inputName)
661   Записывает в propName значение prop.GetName()
662   Записывает в mapping[propName] значение prop.GetTypeAsSdfType().GetSdfType()
```

<a id="sym-2112276"></a>

## CheckPrim

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 666 · function

```
CheckPrim(self, prim)
```

AST · строки 666–728

```
667 Операция — from pxr import Sdr, UsdShade
669 Если not prim.IsA(UsdShade.Shader)
670   Завершает вызов без значения
672 Записывает в shader значение UsdShade.Shader(prim)
673 Если not shader
675   Завершает вызов без значения
677 Вызывает self._Msg("Checking shader <%s>." % prim.GetPath())
681 Записывает в sdrNameToTypeMapping значение {}
682 Записывает в sdrShaderNode значение None
683 Записывает в inputs значение []
684 Записывает в expectedImplSources значение [UsdShade.Tokens.id, UsdShade.Tokens.sourceAsset, UsdShade.Tokens.sourceCode]
687 Записывает в implSource значение shader.GetImplementationSource()
688 Если implSource in expectedImplSources
689   Записывает в sourceTypes значение shader.GetSourceTypes()
690   Записывает в hasNoSources значение not len(sourceTypes)
691   Если hasNoSources and implSource == UsdShade.Tokens.id
692     Записывает в shaderId значение shader.GetShaderId( )
693     Если not shaderId
694       Завершает вызов без значения
695     Обновляет sdrShaderNode операцией = \ с Sdr.Registry().GetShaderNodeByIdentifier(shaderId)
697   Иначе, если hasNoSources
698     Вызывает self._AddFailedCheck("Shader <%s> has no sourceType. " % (prim.GetPath()))
700     Завершает вызов без значения
701   Иначе
704     Обновляет sdrShaderNode операцией = \ с shader.GetShaderNodeForSourceType(sourceTypes[0])
706 Иначе
707   Вызывает self._AddFailedCheck("Shader <%s> has invalid implementation " "source '%s'." % (prim.GetPath(), implSource))
709   Завершает вызов без значения
711 Если not sdrShaderNode
712   Вызывает self._AddFailedCheck("Shader <%s> has invalid shader node. " % (prim.GetPath()))
714   Завершает вызов без значения
716 Вызывает self._FillSdrNameToTypeMap(sdrShaderNode, sdrNameToTypeMapping)
719 Записывает в inputs значение shader.GetInputs()
720 Цикл — for input in inputs
721   Записывает в inputName значение input.GetBaseName()
722   Записывает в schemaSdfType значение input.GetTypeName()
723   Если inputName in sdrNameToTypeMapping
724     Записывает в sdrSdfType значение sdrNameToTypeMapping[inputName]
725     Если not (sdrSdfType == schemaSdfType)
726       Вызывает self._AddFailedCheck("Incorrect type for %s. Expected '%s'" "; got '%s'." % (input.GetAttr().GetPath(), sdrSdfType, schemaSdfType))
```

<a id="sym-2112277"></a>

## GetDescription

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 732 · function

```
GetDescription()
```

AST · строки 732–735

```
733 Возвращает "If the root layer is a package, then the composed stage "\ "should not contain references to files outside the package. "\ "In other words, the package should be entirely self-contained."
```

<a id="sym-2112278"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 737 · function

```
__init__(self, verbose, consumerLevelChecks, assetLevelChecks)
```

AST · строки 737–739

```
738 Вызывает super(ARKitPackageEncapsulationChecker, self).\ __init__(verbose, consumerLevelChecks, assetLevelChecks)
```

<a id="sym-2112279"></a>

## CheckDependencies

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 741 · function

```
CheckDependencies(self, usdStage, layerDeps, assetDeps)
```

AST · строки 741–763

```
742 Записывает в rootLayer значение usdStage.GetRootLayer()
743 Если not _IsPackageOrPackagedLayer(rootLayer)
744   Завершает вызов без значения
746 Записывает в packagePath значение usdStage.GetRootLayer().realPath
747 Если packagePath
748   Если Ar.IsPackageRelativePath(packagePath)
749     Записывает в packagePath значение Ar.SplitPackageRelativePathOuter( packagePath)[0]
751   Цикл — for layer in layerDeps: # In-memory layers like session layers (which we must skip when # doing this check) won't have a real path.
754     Если layer.realPath
755       Если not layer.realPath.startswith(packagePath)
756         Вызывает self._AddFailedCheck("Found loaded layer '%s' that " "does not belong to the package '%s'." % (layer.identifier, packagePath))
759   Цикл — for asset in assetDeps
760     Если not asset.startswith(packagePath)
761       Вызывает self._AddFailedCheck("Found asset reference '%s' that " "does not belong to the package '%s'." % (asset, packagePath))
```

<a id="sym-2112280"></a>

## GetDescription

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 770 · function

```
GetDescription()
```

AST · строки 770–772

```
771 Возвращает "All included layers that participate in composition should"\ " have one of the core supported file formats."
```

<a id="sym-2112281"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 774 · function

```
__init__(self, verbose, consumerLevelChecks, assetLevelChecks)
```

AST · строки 774–778

```
776 Вызывает super(ARKitLayerChecker, self).__init__(verbose, consumerLevelChecks, assetLevelChecks)
```

<a id="sym-2112282"></a>

## CheckLayer

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 780 · function

```
CheckLayer(self, layer)
```

AST · строки 780–787

```
781 Вызывает self._Msg("Checking layer <%s>." % layer.identifier)
783 Записывает в formatId значение layer.GetFileFormat().formatId
784 Если not formatId in \ ARKitLayerChecker._allowedLayerFormatIds
786   Вызывает self._AddFailedCheck("Layer '%s' has unsupported formatId " "'%s'." % (layer.identifier, formatId))
```

<a id="sym-2112283"></a>

## GetDescription

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 802 · function

```
GetDescription()
```

AST · строки 802–804

```
803 Возвращает "UsdGeomPointInstancers and custom schemas not provided by "\ "core USD are not allowed."
```

<a id="sym-2112284"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 806 · function

```
__init__(self, verbose, consumerLevelChecks, assetLevelChecks)
```

AST · строки 806–810

```
808 Вызывает super(ARKitPrimTypeChecker, self).__init__(verbose, consumerLevelChecks, assetLevelChecks)
```

<a id="sym-2112285"></a>

## CheckPrim

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 812 · function

```
CheckPrim(self, prim)
```

AST · строки 812–819

```
813 Вызывает self._Msg("Checking prim <%s>." % prim.GetPath())
814 Если ( (prim.GetTypeName() not in ARKitPrimTypeChecker._allowedPrimTypeNames) and (not prim.GetTypeName().startswith("RealityKit")) )
818   Вызывает self._AddFailedCheck("Prim <%s> has unsupported type '%s'." % (prim.GetPath(), prim.GetTypeName()))
```

<a id="sym-2112286"></a>

## GetDescription

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 823 · function

```
GetDescription()
```

AST · строки 823–827

```
824 Возвращает "Shader nodes must have \"id\" as the implementationSource, " \ "with id values that begin with \"Usd*|ND_*\". Also, shader inputs "\ "with connections must each have a single, valid connection " \ "source."
```

<a id="sym-2112287"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 829 · function

```
__init__(self, verbose, consumerLevelChecks, assetLevelChecks)
```

AST · строки 829–831

```
830 Вызывает super(ARKitShaderChecker, self).__init__(verbose, consumerLevelChecks, assetLevelChecks)
```

<a id="sym-2112288"></a>

## CheckPrim

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 833 · function

```
CheckPrim(self, prim)
```

AST · строки 833–885

```
834 Операция — from pxr import UsdShade
836 Если not prim.IsA(UsdShade.Shader)
837   Завершает вызов без значения
839 Записывает в shader значение UsdShade.Shader(prim)
840 Если not shader
842   Завершает вызов без значения
844 Вызывает self._Msg("Checking shader <%s>." % prim.GetPath())
846 Записывает в implSource значение shader.GetImplementationSource()
847 Если implSource != UsdShade.Tokens.id
848   Вызывает self._AddFailedCheck("Shader <%s> has non-id implementation " "source '%s'." % (prim.GetPath(), implSource))
851 Записывает в shaderId значение shader.GetShaderId()
852 Если not shaderId or \ not (shaderId in [NodeTypes.UsdPreviewSurface, NodeTypes.UsdUVTexture, NodeTypes.UsdTransform2d] or shaderId.startswith(NodeTypes.UsdPrimvarReader) or shaderId.startswith("ND_"))
858   Вызывает self._AddFailedCheck("Shader <%s> has unsupported info:id '%s'." % (prim.GetPath(), shaderId))
862 Записывает в shaderInputs значение shader.GetInputs()
863 Цикл — for shdInput in shaderInputs
864   Записывает в connections значение shdInput.GetAttr().GetConnections()
867   Если len(connections) > 0
868     Если len(connections) > 1
869       Вызывает self._AddFailedCheck("Shader input <%s> has %s connection " "sources, but only one is allowed." % (shdInput.GetAttr.GetPath(), len(connections)))
872     Записывает в connectedSource значение shdInput.GetConnectedSource()
873     Если connectedSource is None
874       Вызывает self._AddFailedCheck("Connection source <%s> for shader " "input <%s> is missing." % (connections[0], shdInput.GetAttr().GetPath()))
877     Иначе
879       Записывает в source значение connectedSource[0]
880       Если not source.GetPrim().IsA(UsdShade.Shader) and \ not source.GetPrim().IsA(UsdShade.Material)
882         Вызывает self._AddFailedCheck("Shader input <%s> has an invalid " "connection source prim of type '%s'." % (shdInput.GetAttr().GetPath(), source.GetPrim().GetTypeName()))
```

<a id="sym-2112289"></a>

## GetDescription

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 889 · function

```
GetDescription()
```

AST · строки 889–890

```
890 Возвращает "All material binding relationships must have valid targets."
```

<a id="sym-2112290"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 892 · function

```
__init__(self, verbose, consumerLevelChecks, assetLevelChecks)
```

AST · строки 892–895

```
893 Вызывает super(ARKitMaterialBindingChecker, self).__init__(verbose, consumerLevelChecks, assetLevelChecks)
```

<a id="sym-2112291"></a>

## CheckPrim

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 897 · function

```
CheckPrim(self, prim)
```

AST · строки 897–922

```
898 Операция — from pxr import UsdShade
899 Записывает в relationships значение prim.GetRelationships()
900 Записывает в bindingRels значение [rel for rel in relationships if rel.GetName().startswith(UsdShade.Tokens.materialBinding)]
903 Цикл — for bindingRel in bindingRels
904   Записывает в targets значение bindingRel.GetTargets()
905   Если len(targets) == 1
906     Записывает в directBinding значение UsdShade.MaterialBindingAPI.DirectBinding( bindingRel)
908     Если not directBinding.GetMaterial()
909       Вызывает self._AddFailedCheck("Direct material binding <%s> targets " "an invalid material <%s>." % (bindingRel.GetPath(), directBinding.GetMaterialPath()))
912   Иначе, если len(targets) == 2
913     Записывает в collBinding значение UsdShade.MaterialBindingAPI.CollectionBinding( bindingRel)
915     Если not collBinding.GetMaterial()
916       Вызывает self._AddFailedCheck("Collection-based material binding " "<%s> targets an invalid material <%s>." % (bindingRel.GetPath(), collBinding.GetMaterialPath()))
919     Если not collBinding.GetCollection()
920       Вызывает self._AddFailedCheck("Collection-based material binding " "<%s> targets an invalid collection <%s>." % (bindingRel.GetPath(), collBinding.GetCollectionPath()))
```

<a id="sym-2112292"></a>

## GetDescription

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 930 · function

```
GetDescription()
```

AST · строки 930–931

```
931 Возвращает "Only layer files and textures are allowed in a package."
```

<a id="sym-2112293"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 933 · function

```
__init__(self, verbose, consumerLevelChecks, assetLevelChecks)
```

AST · строки 933–936

```
934 Вызывает super(ARKitFileExtensionChecker, self).__init__(verbose, consumerLevelChecks, assetLevelChecks)
```

<a id="sym-2112294"></a>

## CheckZipFile

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 938 · function

```
CheckZipFile(self, zipFile, packagePath)
```

AST · строки 938–945

```
939 Записывает в fileNames значение zipFile.GetFileNames()
940 Цикл — for fileName in fileNames
941   Записывает в fileExt значение Ar.GetResolver().GetExtension(fileName)
942   Если fileExt not in ARKitFileExtensionChecker._allowedFileExtensions
943     Вызывает self._AddFailedCheck("File '%s' in package '%s' has an " "unknown or unsupported extension '%s'." % (fileName, packagePath, fileExt))
```

<a id="sym-2112295"></a>

## GetBaseRules

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 970 · function

```
GetBaseRules()
```

AST · строки 970–974

```
971 Возвращает [ByteAlignmentChecker, CompressionChecker, ShaderPropertyTypeConformanceChecker, MissingReferenceChecker, StageMetadataChecker, TextureChecker, PrimEncapsulationChecker, NormalMapTextureChecker, MaterialBindingAPIAppliedChecker, SkelBindingAPIAppliedChecker]
```

<a id="sym-2112296"></a>

## GetARKitRules

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 977 · function

```
GetARKitRules(skipARKitRootLayerCheck=False)
```

AST · строки 977–986

```
978 Записывает в arkitRules значение [ARKitLayerChecker, ARKitPrimTypeChecker, ARKitShaderChecker, ARKitMaterialBindingChecker, ARKitFileExtensionChecker, ARKitPackageEncapsulationChecker]
983 Если skipARKitRootLayerCheck
984   Вызывает warnings.warn("skipARKitRootLayerCheck is no longer supported. It will be removed in a future version", PendingDeprecationWarning)
986 Возвращает arkitRules
```

<a id="sym-2112297"></a>

## GetRules

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 989 · function

```
GetRules(arkit=False, skipARKitRootLayerCheck=False)
```

AST · строки 989–995

```
990 Записывает в allRules значение ComplianceChecker.GetBaseRules()
991 Если arkit
992   Записывает в arkitRules значение ComplianceChecker.GetARKitRules( skipARKitRootLayerCheck=skipARKitRootLayerCheck)
994   Обновляет allRules операцией += с arkitRules
995 Возвращает allRules
```

<a id="sym-2112298"></a>

## DumpAllRules

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 998 · function

```
DumpAllRules()
```

AST · строки 998–1006

```
999 Вызывает print('Base rules:')
1000 Цикл — for ruleNum, rule in enumerate(GetBaseRules())
1001   Вызывает print('[%s] %s' % (ruleNum + 1, rule.GetDescription()))
1002 Вызывает print('-' * 30)
1003 Вызывает print('ARKit rules: ')
1004 Цикл — for ruleNum, rule in enumerate(GetBaseRules())
1005   Вызывает print('[%s] %s' % (ruleNum + 1, rule.GetDescription()))
1006 Вызывает print('-' * 30)
```

<a id="sym-2112299"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 1008 · function

```
__init__(self, arkit=False, skipARKitRootLayerCheck=False, rootPackageOnly=False, skipVariants=False, verbose=False, assetLevelChecks=True)
```

AST · строки 1008–1022

```
1011 Записывает в self._rootPackageOnly значение rootPackageOnly
1012 Записывает в self._doVariants значение not skipVariants
1013 Записывает в self._verbose значение verbose
1014 Записывает в self._errors значение []
1015 Записывает в self._warnings значение []
1018 Записывает в self._checkedPackages значение set()
1021 Записывает в self._rules значение [Rule(self._verbose, arkit, assetLevelChecks) for Rule in ComplianceChecker.GetRules(arkit, skipARKitRootLayerCheck)]
```

<a id="sym-2112300"></a>

## _Msg

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 1024 · function

```
_Msg(self, msg)
```

AST · строки 1024–1026

```
1025 Если self._verbose
1026   Вызывает print(msg)
```

<a id="sym-2112301"></a>

## _AddError

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 1028 · function

```
_AddError(self, errMsg)
```

AST · строки 1028–1029

```
1029 Вызывает self._errors.append(errMsg)
```

<a id="sym-2112302"></a>

## _AddWarning

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 1031 · function

```
_AddWarning(self, errMsg)
```

AST · строки 1031–1032

```
1032 Вызывает self._warnings.append(errMsg)
```

<a id="sym-2112303"></a>

## GetErrors

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 1034 · function

```
GetErrors(self)
```

AST · строки 1034–1041

```
1035 Записывает в errors значение self._errors
1036 Цикл — for rule in self._rules
1037   Записывает в errs значение rule.GetErrors()
1038   Цикл — for err in errs
1039     Вызывает errors.append("Error checking rule '%s': %s" % (type(rule).__name__, err))
1041 Возвращает errors
```

<a id="sym-2112304"></a>

## GetWarnings

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 1043 · function

```
GetWarnings(self)
```

AST · строки 1043–1050

```
1044 Записывает в warnings значение self._warnings
1045 Цикл — for rule in self._rules
1046   Записывает в advisories значение rule.GetWarnings()
1047   Цикл — for ad in advisories
1048     Вызывает warnings.append("%s (may violate '%s')" % (ad, type(rule).__name__))
1050 Возвращает warnings
```

<a id="sym-2112305"></a>

## DumpRules

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 1052 · function

```
DumpRules(self)
```

AST · строки 1052–1057

```
1053 Вызывает print('Checking rules: ')
1054 Цикл — for rule in self._rules
1055   Вызывает print('-' * 30)
1056   Вызывает print('[%s]:\n %s' % (type(rule).__name__, rule.GetDescription()))
1057 Вызывает print('-' * 30)
```

<a id="sym-2112306"></a>

## GetFailedChecks

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 1059 · function

```
GetFailedChecks(self)
```

AST · строки 1059–1066

```
1060 Записывает в failedChecks значение []
1061 Цикл — for rule in self._rules
1062   Записывает в fcs значение rule.GetFailedChecks()
1063   Цикл — for fc in fcs
1064     Вызывает failedChecks.append("%s (fails '%s')" % (fc, type(rule).__name__))
1066 Возвращает failedChecks
```

<a id="sym-2112307"></a>

## CheckCompliance

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 1068 · function

```
CheckCompliance(self, inputFile)
```

AST · строки 1068–1136

```
1069 Операция — from pxr import Sdf, Usd, UsdUtils
1070 Если not Usd.Stage.IsSupportedFile(inputFile)
1071   Вызывает self._AddError("Cannot open file '%s' on a USD stage." % inputFile)
1072   Завершает вызов без значения
1075 Записывает в delegate значение UsdUtils.CoalescingDiagnosticDelegate()
1076 Операция — from pxr import Tf
1077 Защищённый блок — try: # It is possible Usd.Stage.Open will raise a TF_RUNTIME_ERROR # (example via usdAbc plugin) which should be appropriately handled.
1080   Записывает в usdStage значение Usd.Stage.Open(inputFile)
1081   Обработчик исключения — except Tf.ErrorException as e
1082     Вызывает self._AddError("Failed to open USD stage from file '%s': %s" % (inputFile, str(e)))
1084     Завершает вызов без значения
1086 Записывает в stageOpenDiagnostics значение delegate.TakeUncoalescedDiagnostics()
1088 Цикл — for rule in self._rules
1089   Вызывает rule.CheckStage(usdStage)
1090   Вызывает rule.CheckDiagnostics(stageOpenDiagnostics)
1092 В контексте — with Ar.ResolverContextBinder(usdStage.GetPathResolverContext()): # This recursively computes all of inputFiles's external # dependencies.
1095   Операция — from pxr import Tf
1096   Защищённый блок — try
1097     Обновляет (allLayers, allAssets, unresolvedPaths) операцией = \ с UsdUtils.ComputeAllDependencies(Sdf.AssetPath(inputFile))
1099     Обработчик исключения — except Tf.ErrorException as e
1100       Вызывает self._AddError( "Failed to compute dependencies for file '%s': %s" % (inputFile, str(e)))
1103       Завершает вызов без значения
1104   Цикл — for rule in self._rules
1105     Вызывает rule.CheckUnresolvedPaths(unresolvedPaths)
1106     Вызывает rule.CheckDependencies(usdStage, allLayers, allAssets)
1108   Если self._rootPackageOnly
1109     Записывает в rootLayer значение usdStage.GetRootLayer()
1110     Если rootLayer.GetFileFormat().IsPackage()
1111       Записывает в packagePath значение Ar.SplitPackageRelativePathInner( rootLayer.identifier)[0]
1113       Вызывает self._CheckPackage(packagePath)
1114     Иначе
1115       Вызывает self._AddError("Root layer of the USD stage (%s) doesn't belong to " "a package, but 'rootPackageOnly' is True!" % Usd.Describe(usdStage))
1118   Иначе
1120     Записывает в packages значение set()
1121     Цикл — for layer in allLayers
1122       Если _IsPackageOrPackagedLayer(layer)
1123         Записывает в packagePath значение Ar.SplitPackageRelativePathInner( layer.identifier)[0]
1125         Вызывает packages.add(packagePath)
1126       Вызывает self._CheckLayer(layer)
1127     Цикл — for package in packages
1128       Вызывает self._CheckPackage(package)
1131     Операция — from pxr import Usd
1133     Вызывает usdStage.SetEditTarget(usdStage.GetSessionLayer())
1134     Записывает в allPrimsIt значение iter(Usd.PrimRange.Stage(usdStage, Usd.TraverseInstanceProxies()))
1136     Вызывает self._TraverseRange(allPrimsIt, isStageRoot=True)
```

<a id="sym-2112308"></a>

## _CheckPackage

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 1138 · function

```
_CheckPackage(self, packagePath)
```

AST · строки 1138–1172

```
1139 Вызывает self._Msg("Checking package <%s>." % packagePath)
1144 Операция — from pxr import Sdf
1145 Записывает в pkgExt значение Ar.GetResolver().GetExtension(packagePath)
1146 Если pkgExt != "usdz"
1147   Вызывает self._AddError("Package at path %s has an invalid extension." % packagePath)
1149   Завершает вызов без значения
1152 Если Ar.IsPackageRelativePath(packagePath)
1153   Записывает в parentPackagePath значение Ar.SplitPackageRelativePathInner(packagePath)[0]
1154   Вызывает self._CheckPackage(parentPackagePath)
1157 Если packagePath in self._checkedPackages
1158   Завершает вызов без значения
1159 Вызывает self._checkedPackages.add(packagePath)
1161 Записывает в resolvedPath значение Ar.GetResolver().Resolve(packagePath)
1162 Если not resolvedPath
1163   Вызывает self._AddError("Failed to resolve package path '%s'." % packagePath)
1164   Завершает вызов без значения
1166 Записывает в zipFile значение Sdf.ZipFile.Open(resolvedPath)
1167 Если not zipFile
1168   Вызывает self._AddError("Could not open package at path '%s'." % resolvedPath)
1170   Завершает вызов без значения
1171 Цикл — for rule in self._rules
1172   Вызывает rule.CheckZipFile(zipFile, packagePath)
```

<a id="sym-2112309"></a>

## _CheckLayer

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 1174 · function

```
_CheckLayer(self, layer)
```

AST · строки 1174–1176

```
1175 Цикл — for rule in self._rules
1176   Вызывает rule.CheckLayer(layer)
```

<a id="sym-2112310"></a>

## _CheckPrim

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 1178 · function

```
_CheckPrim(self, prim)
```

AST · строки 1178–1180

```
1179 Цикл — for rule in self._rules
1180   Вызывает rule.CheckPrim(prim)
```

<a id="sym-2112311"></a>

## _TraverseRange

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 1182 · function

```
_TraverseRange(self, primRangeIt, isStageRoot)
```

AST · строки 1182–1200

```
1183 Записывает в primsWithVariants значение []
1184 Записывает в rootPrim значение primRangeIt.GetCurrentPrim()
1185 Цикл — for prim in primRangeIt: # Skip variant set check on the root prim if it is the stage'.
1187   Если not self._doVariants or (not isStageRoot and prim == rootPrim)
1188     Вызывает self._CheckPrim(prim)
1189     Переходит к следующей итерации — continue
1191   Записывает в vSets значение prim.GetVariantSets()
1192   Записывает в vSetNames значение vSets.GetNames()
1193   Если len(vSetNames) == 0
1194     Вызывает self._CheckPrim(prim)
1195   Иначе
1196     Вызывает primsWithVariants.append(prim)
1197     Вызывает primRangeIt.PruneChildren()
1199 Цикл — for prim in primsWithVariants
1200   Вызывает self._TraverseVariants(prim)
```

<a id="sym-2112312"></a>

## _TraverseVariants

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/complianceChecker.py, строка 1202 · function

```
_TraverseVariants(self, prim)
```

AST · строки 1202–1227

```
1203 Операция — from pxr import Usd
1204 Если prim.IsInstanceProxy()
1205   Возвращает True
1207 Записывает в vSets значение prim.GetVariantSets()
1208 Записывает в vSetNames значение vSets.GetNames()
1209 Записывает в allVariantNames значение []
1210 Цикл — for vSetName in vSetNames
1211   Записывает в vSet значение vSets.GetVariantSet(vSetName)
1212   Записывает в vNames значение vSet.GetVariantNames()
1213   Вызывает allVariantNames.append(vNames)
1215 Операция — import itertools
1216 Записывает в allVariations значение itertools.product(*allVariantNames)
1218 Цикл — for variation in allVariations
1219   Вызывает self._Msg("Testing variation %s of prim <%s>" % (variation, prim.GetPath()))
1221   Цикл — for (idx, sel) in enumerate(variation)
1222     Вызывает vSets.SetSelection(vSetNames[idx], sel)
1223   Цикл — for rule in self._rules
1224     Вызывает rule.ResetCaches()
1225   Записывает в primRangeIt значение iter(Usd.PrimRange(prim, Usd.TraverseInstanceProxies()))
1227   Вызывает self._TraverseRange(primRangeIt, isStageRoot=False)
```

<a id="sym-2112313"></a>

## __new__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/constantsGroup.py, строка 18 · function

```
__new__(metacls, cls, bases, classdict)
```

AST · строки 18–48

```
19 Операция — """Discover constants and create a new ConstantsGroup class."""
23 Если cls == "ConstantsGroup"
24   Возвращает super(_MetaConstantsGroup, metacls).__new__(metacls, cls, bases, classdict)
28 Записывает в allConstants значение list()
29 Цикл — for key, value in classdict.items()
30   Если (key.startswith("_") or isinstance(value, classmethod) or isinstance(value, staticmethod))
34     Операция — pass
35   Иначе
37     Вызывает allConstants.append(value)
41     Если isinstance(value, types.FunctionType)
42       Записывает в classdict[key] значение staticmethod(value)
45 Записывает в classdict["_all"] значение tuple(allConstants)
48 Возвращает super(_MetaConstantsGroup, metacls).__new__(metacls, cls, bases, classdict)
```

<a id="sym-2112314"></a>

## __setattr__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/constantsGroup.py, строка 50 · function

```
__setattr__(cls, name, value)
```

AST · строки 50–52

```
51 Операция — """Prevent modification of properties after a group is created."""
52 Выбрасывает исключение — raise AttributeError("Constant groups cannot be modified.")
```

<a id="sym-2112315"></a>

## __delattr__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/constantsGroup.py, строка 54 · function

```
__delattr__(cls, name)
```

AST · строки 54–56

```
55 Операция — """Prevent deletion of properties after a group is created."""
56 Выбрасывает исключение — raise AttributeError("Constant groups cannot be modified.")
```

<a id="sym-2112316"></a>

## __len__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/constantsGroup.py, строка 58 · function

```
__len__(self)
```

AST · строки 58–60

```
59 Операция — """Get the number of constants in the group."""
60 Возвращает len(self._all)
```

<a id="sym-2112317"></a>

## __contains__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/constantsGroup.py, строка 62 · function

```
__contains__(self, value)
```

AST · строки 62–64

```
63 Операция — """Check if a constant exists in the group."""
64 Возвращает (value in self._all)
```

<a id="sym-2112318"></a>

## __iter__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/constantsGroup.py, строка 66 · function

```
__iter__(self)
```

AST · строки 66–68

```
67 Операция — """Iterate over each constant in the group."""
68 Возвращает iter(self._all)
```

<a id="sym-2112319"></a>

## __new__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/constantsGroup.py, строка 76 · function

```
__new__(cls, *args, **kwargs)
```

AST · строки 76–77

```
77 Выбрасывает исключение — raise TypeError("ConstantsGroup objects cannot be created.")
```

<a id="sym-2112320"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/fixBrokenPixarSchemas.py, строка 16 · function

```
__init__(self, usdLayer)
```

AST · строки 16–20

```
17 Записывает в self._usdLayer значение usdLayer
18 Записывает в self._skelBindingAPIProps значение None
20 Записывает в self._layerUpdated значение False
```

<a id="sym-2112321"></a>

## _ApplyAPI

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/fixBrokenPixarSchemas.py, строка 22 · function

```
_ApplyAPI(self, listOp, apiSchema)
```

AST · строки 22–31

```
23 Если listOp.isExplicit
24   Записывает в items значение listOp.explicitItems
25   Вызывает items.append(apiSchema)
26   Записывает в listOp.explicitItems значение items
27 Иначе
28   Записывает в items значение listOp.prependedItems
29   Вызывает items.append(apiSchema)
30   Записывает в listOp.prependedItems значение items
31 Возвращает listOp
```

<a id="sym-2112322"></a>

## IsLayerUpdated

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/fixBrokenPixarSchemas.py, строка 33 · function

```
IsLayerUpdated(self)
```

AST · строки 33–40

```
34 Операция — """
    Returns the update status of the usdLayer, an instance of 
    FixBrokenPixarSchemas is holding. Fixer methods will set 
    self._layerUpdated to True if any of the Fixer methods applies fixes to 
    the layer.
    """
40 Возвращает self._layerUpdated
```

<a id="sym-2112323"></a>

## FixupCoordSysAPI

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/fixBrokenPixarSchemas.py, строка 42 · function

```
FixupCoordSysAPI(self)
```

AST · строки 42–106

```
43 Операция — """
    Makes sure CoordSysAPI multiapply schema is applied and the instanced
    binding relationship is used, instead of old non-applied CoordSysAPI
    "coordSys:name" binding.
    """
48 Вложенное определение — def _PrimSpecProvidesCoordSysAPI(path):
106 Вызывает self._usdLayer.Traverse("/", _PrimSpecProvidesCoordSysAPI)
```

<a id="sym-2112324"></a>

## FixupCoordSysAPI::_PrimSpecProvidesCoordSysAPI

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/fixBrokenPixarSchemas.py, строка 48 · function

```
FixupCoordSysAPI::_PrimSpecProvidesCoordSysAPI(path)
```

AST · строки 48–104

```
49 Операция — from pxr import Sdf
50 Если not path.IsPrimPath()
51   Завершает вызов без значения
52 Записывает в primSpec значение self._usdLayer.GetPrimAtPath(path)
53 Записывает в apiSchemas значение primSpec.GetInfo("apiSchemas")
55 Записывает в relationshipToUpdate значение []
56 Записывает в missingApiSchema значение []
57 Цикл — for rel in primSpec.relationships
58   Записывает в relName значение rel.name
60   Если (relName.startswith("coordSys:") and \ (not relName.endswith(":binding") or \ relName.count(":") == 1))
63     Вызывает relationshipToUpdate.append(rel)
69   Если (relName.startswith("coordSys:") and \ relName.endswith(":binding") and \ relName.count(":") > 1)
72     Записывает в instanceName значение rel.name.split("coordSys:")[-1]. \ split(":binding")[0]
74     Записывает в coordSysAPIName значение "CoordSysAPI:%s" %instanceName
75     Если not apiSchemas.HasItem(coordSysAPIName)
76       Вызывает missingApiSchema.append(coordSysAPIName)
79 Если len(relationshipToUpdate) == 0 and len(missingApiSchema) == 0
80   Завершает вызов без значения
83 Записывает в self._layerUpdated значение True
87 В контексте — with Sdf.ChangeBlock()
88   Цикл — for rel in relationshipToUpdate
89     Записывает в instanceName значение rel.name.split("coordSys:")[-1]
91     Записывает в coordSysAPIName значение "CoordSysAPI:%s" %instanceName
92     Записывает в apiSchemas значение self._ApplyAPI(apiSchemas, coordSysAPIName)
94     Записывает в newRelPath значение rel.path.ReplaceName(rel.name+":binding")
96     Вызывает Sdf.CopySpec(self._usdLayer, rel.path, self._usdLayer, newRelPath)
99     Вызывает primSpec.RemoveProperty(rel)
101   Цикл — for missingAPI in missingApiSchema
102     Записывает в apiSchemas значение self._ApplyAPI(apiSchemas, missingAPI)
104   Вызывает primSpec.SetInfo("apiSchemas", apiSchemas)
```

<a id="sym-2112325"></a>

## FixupMaterialBindingAPI

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/fixBrokenPixarSchemas.py, строка 109 · function

```
FixupMaterialBindingAPI(self)
```

AST · строки 109–130

```
110 Операция — """
    Makes sure MaterialBindingAPI is applied on the prim, which defines a
    material:binding property spec. Marks the layer updated if fixes are
    applied.
    """
115 Вложенное определение — def _PrimSpecProvidesMaterialBinding(path):
130 Вызывает self._usdLayer.Traverse("/", _PrimSpecProvidesMaterialBinding)
```

<a id="sym-2112326"></a>

## FixupMaterialBindingAPI::_PrimSpecProvidesMaterialBinding

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/fixBrokenPixarSchemas.py, строка 115 · function

```
FixupMaterialBindingAPI::_PrimSpecProvidesMaterialBinding(path)
```

AST · строки 115–128

```
116 Если not path.IsPrimPath()
117   Завершает вызов без значения
118 Записывает в primSpec значение self._usdLayer.GetPrimAtPath(path)
119 Обновляет hasMaterialBindingRel операцией = \ с any(prop.name.startswith("material:binding") \ for prop in primSpec.properties)
122 Записывает в apiSchemas значение primSpec.GetInfo("apiSchemas")
123 Записывает в hasMaterialBindingAPI значение "MaterialBindingAPI" in \ apiSchemas.GetAddedOrExplicitItems()
125 Если hasMaterialBindingRel and not hasMaterialBindingAPI
126   Записывает в self._layerUpdated значение True
127   Записывает в newApiSchemas значение self._ApplyAPI(apiSchemas, "MaterialBindingAPI")
128   Вызывает primSpec.SetInfo("apiSchemas", newApiSchemas)
```

<a id="sym-2112327"></a>

## FixupSkelBindingAPI

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/fixBrokenPixarSchemas.py, строка 133 · function

```
FixupSkelBindingAPI(self)
```

AST · строки 133–164

```
134 Операция — """
    Makes sure SkelBindingAPI is applied on the prim, which defines
    appropriate UsdSkel properties which are imparted by SkelBindingAPI.
    Marks the layer as updated if fixes are applied.
    """
140 Вложенное определение — def _PrimSpecProvidesSkelBindingProperties(path):
164 Вызывает self._usdLayer.Traverse("/", _PrimSpecProvidesSkelBindingProperties)
```

<a id="sym-2112328"></a>

## FixupSkelBindingAPI::_PrimSpecProvidesSkelBindingProperties

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/fixBrokenPixarSchemas.py, строка 140 · function

```
FixupSkelBindingAPI::_PrimSpecProvidesSkelBindingProperties(path)
```

AST · строки 140–162

```
141 Если not path.IsPrimPath()
142   Завершает вызов без значения
145 Если not self._skelBindingAPIProps
146   Операция — from pxr import Usd, UsdSkel
147   Записывает в usdSchemaRegistry значение Usd.SchemaRegistry()
148   Записывает в primDef значение usdSchemaRegistry.BuildComposedPrimDefinition("", ["SkelBindingAPI"])
150   Записывает в self._skelBindingAPIProps значение primDef.GetPropertyNames()
152 Записывает в primSpec значение self._usdLayer.GetPrimAtPath(path)
153 Записывает в primSpecProps значение [prop.name for prop in primSpec.properties]
154 Записывает в apiSchemas значение primSpec.GetInfo("apiSchemas")
155 Записывает в hasSkelBindingAPI значение "SkelBindingAPI" in \ apiSchemas.GetAddedOrExplicitItems()
157 Цикл — for skelProperty in self._skelBindingAPIProps
158   Если (skelProperty in primSpecProps) and not hasSkelBindingAPI
159     Записывает в self._layerUpdated значение True
160     Записывает в newApiSchemas значение self._ApplyAPI(apiSchemas, "SkelBindingAPI")
161     Вызывает primSpec.SetInfo("apiSchemas", newApiSchemas)
162     Завершает вызов без значения
```

<a id="sym-2112329"></a>

## FixupUpAxis

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/fixBrokenPixarSchemas.py, строка 167 · function

```
FixupUpAxis(self)
```

AST · строки 167–178

```
168 Операция — """
    Makes sure the layer specifies a upAxis metadata, and if not upAxis
    metadata is set to the default provided by UsdGeom. Marks the layer as 
    updated if fixes are applied.
    """
173 Операция — from pxr import Usd, UsdGeom
174 Записывает в usdStage значение Usd.Stage.Open(self._usdLayer)
175 Если not usdStage.HasAuthoredMetadata(UsdGeom.Tokens.upAxis)
176   Записывает в self._layerUpdated значение True
177   Вызывает usdStage.SetMetadata(UsdGeom.Tokens.upAxis, UsdGeom.GetFallbackUpAxis())
```

<a id="sym-2112330"></a>

## FixupRenderSettingsTerminalsAPI

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/fixBrokenPixarSchemas.py, строка 181 · function

```
FixupRenderSettingsTerminalsAPI(self)
```

AST · строки 181–220

```
182 Операция — """
    Makes sure that RenderSettings terminals targeting display filters,
    integrators, and sample filters are relationships instead of output
    connections. Marks the layer as updated if fixes are applied.
    """
187 Записывает в replaceAttrs значение ["outputs:ri:displayFilters", "outputs:ri:sampleFilters", "outputs:ri:integrator"]
191 Вложенное определение — def _RenderSettingsTerminalAPIUsesRelationships(path):
220 Вызывает self._usdLayer.Traverse("/", _RenderSettingsTerminalAPIUsesRelationships)
```

<a id="sym-2112331"></a>

## FixupRenderSettingsTerminalsAPI::_RenderSettingsTerminalAPIUsesRelationships

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/fixBrokenPixarSchemas.py, строка 191 · function

```
FixupRenderSettingsTerminalsAPI::_RenderSettingsTerminalAPIUsesRelationships(path)
```

AST · строки 191–218

```
192 Если not path.IsPrimPath()
193   Завершает вызов без значения
195 Операция — from pxr import Usd, Sdf
196 Записывает в primSpec значение self._usdLayer.GetPrimAtPath(path)
197 Если primSpec.typeName != "RenderSettings"
198   Завершает вызов без значения
200 Записывает в registry значение Usd.SchemaRegistry()
201 Записывает в primDef значение registry.FindConcretePrimDefinition(primSpec.typeName)
202 Если "PxrRenderTerminalsAPI" not in primDef.GetAppliedAPISchemas()
203   Завершает вызов без значения
205 Цикл — for attr in primSpec.attributes
206   Записывает в attrName значение attr.name
207   Если attrName in replaceAttrs
208     Записывает в conns значение attr.connectionPathList.GetAppliedItems()
209     Если conns
210       Записывает в self._layerUpdated значение True
211       Записывает в relName значение attrName.replace("outputs:", "")
212       Записывает в relPath значение primSpec.path.AppendProperty(relName)
213       Записывает в rel значение Sdf.CreateRelationshipInLayer(self._usdLayer, relPath, Sdf.VariabilityUniform, attr.custom)
215       Вызывает rel.targetPathList.ClearEditsAndMakeExplicit()
216       Записывает в primPaths значение [p.GetPrimPath() for p in conns]
217       Записывает в rel.targetPathList.explicitItems значение primPaths
218       Вызывает primSpec.RemoveProperty(attr)
```

<a id="sym-2112332"></a>

## FixupCameraProjectionAPI

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/fixBrokenPixarSchemas.py, строка 223 · function

```
FixupCameraProjectionAPI(self)
```

AST · строки 223–263

```
224 Операция — """
    Makes sure that PxrCameraProjectionAPI supplies a relationship for
    the ri:projection to be used with a projection plugin target, instead of
    an output connection. Marks the layer as updated if fixes are applied.
    """
229 Записывает в replaceAttr значение "outputs:ri:projection"
231 Вложенное определение — def _CameraProjectionAPIUsesRelationship(path):
```

<a id="sym-2112333"></a>

## FixupCameraProjectionAPI::_CameraProjectionAPIUsesRelationship

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/fixBrokenPixarSchemas.py, строка 231 · function

```
FixupCameraProjectionAPI::_CameraProjectionAPIUsesRelationship(path)
```

AST · строки 231–263

```
232 Если not path.IsPrimPath()
233   Завершает вызов без значения
235 Операция — from pxr import Usd, Sdf
236 Записывает в primSpec значение self._usdLayer.GetPrimAtPath(path)
239 Если primSpec.typeName != "Camera"
240   Завершает вызов без значения
242 Записывает в registry значение Usd.SchemaRegistry()
243 Записывает в primDef значение registry.FindConcretePrimDefinition(primSpec.typeName)
244 Если "PxrCameraProjectionAPI" not in primDef.GetAppliedAPISchemas()
245   Завершает вызов без значения
247 Если replaceAttr not in [attr.name for attr in primSpec.attributes]
248   Завершает вызов без значения
250 Записывает в attr значение primSpec.GetAttribute(replaceAttr)
251 Записывает в conns значение attr.connectionPathList.GetAppliedItems()
252 Если not conns
253   Завершает вызов без значения
255 Записывает в self._layerUpdated значение True
256 Записывает в relName значение replaceAttr.replace("outputs:", "")
257 Записывает в relPath значение primSpec.path.AppendProperty(relName)
258 Записывает в rel значение Sdf.CreateRelationshipInLayer(self._usdLayer, relPath, Sdf.VariabilityUniform, attr.custom)
260 Вызывает rel.targetPathList.ClearEditsAndMakeExplicit()
261 Записывает в primPaths значение [p.GetPrimPath() for p in conns]
262 Записывает в rel.targetPathList.explicitItems значение primPaths
263 Вызывает primSpec.RemoveProperty(attr)
```

<a id="sym-2112334"></a>

## FindUsdBinary

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/toolPaths.py, строка 12 · function

```
FindUsdBinary(name)
```

AST · строки 12–44

```
13 Операция — """Returns the full path to the named executable if it can be found, or
    None if the executable cannot be located. This first searches in PATH, and
    if the executable is not found, it then searches in the parent directory
    of the current process, as identified by sys.argv[0].

    On Windows, this function searches for both name.EXE and name.CMD to
    ensure that CMD-wrapped executables are located if they exist.
    """
23 Записывает в binpath значение shutil.which(name)
24 Если binpath
25   Возвращает binpath
28 Записывает в binpath значение shutil.which(name, path=os.path.abspath(os.path.dirname(sys.argv[0])))
30 Если binpath
31   Возвращает binpath
33 Если platform.system() == 'Windows'
36   Записывает в path значение os.environ.get('PATH', '').split(os.pathsep)
37   Цикл — for base in [os.path.join(p, name) for p in path]: # We need to test for name.cmd first because on Windows, the USD # executables are wrapped due to lack of UNIX style shebang support.
40     Цикл — for binpath in [base + ext for ext in ('.cmd', '')]
41       Если os.access(binpath, os.X_OK)
42         Возвращает binpath
44 Возвращает None
```

<a id="sym-2112335"></a>

## _IsNSPrefixConnectableAPICompliant

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/updateSchemaWithSdrNode.py, строка 55 · function

```
_IsNSPrefixConnectableAPICompliant(nsPrefix)
```

AST · строки 55–57

```
56 Возвращает (nsPrefix == UsdShade.Tokens.inputs[:1] or \ nsPrefix == UsdShade.Tokens.outputs[:1])
```

<a id="sym-2112336"></a>

## _CreateAttrSpecFromNodeAttribute

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/updateSchemaWithSdrNode.py, строка 59 · function

```
_CreateAttrSpecFromNodeAttribute(primSpec, prop, stage, primDefForAttrPruning, schemaPropertyNSPrefixOverride, isSdrInput=True)
```

AST · строки 59–172

```
61 Записывает в propMetadata значение prop.GetMetadata()
64 Если ((PropertyDefiningKeys.USD_SUPPRESS_PROPERTY in propMetadata) and propMetadata[PropertyDefiningKeys.USD_SUPPRESS_PROPERTY] == "True")
66   Возвращает None
68 Записывает в propertyNSPrefixOverride значение schemaPropertyNSPrefixOverride
69 Если PropertyDefiningKeys.PROPERTY_NS_PREFIX_OVERRIDE in propMetadata
70   Обновляет propertyNSPrefixOverride операцией = \ с propMetadata[PropertyDefiningKeys.PROPERTY_NS_PREFIX_OVERRIDE]
73 Записывает в propName значение prop.GetName()
77 Если (not isSdrInput and propertyNSPrefixOverride is not None and \ propertyNSPrefixOverride != UsdShade.Tokens.outputs[:-1])
79   Вызывает Tf.RaiseRuntimeError("Presence of (%s) output parameter contradicts " \ "the presence of propertyNSPrefixOverride (\"%s\"), as it is " \ "illegal for non-shader nodes to contain output parameters, or " \ "shader nodes' outputs to not have the \"outputs\" namespace " \ "prefix." %(propName, propertyNSPrefixOverride))
85 Записывает в attrType значение prop.GetTypeAsSdfType().GetSdfType()
87 Если not Sdf.Path.IsValidNamespacedIdentifier(propName)
88   Вызывает Tf.RaiseRuntimeError("Property name (%s) for schema (%s) is an " \ "invalid namespace identifier." %(propName, primSpec.name))
95 Если propertyNSPrefixOverride is None
96   Записывает в propertyNSPrefixOverride значение UsdShade.Tokens.inputs[:-1] if isSdrInput \ else UsdShade.Tokens.outputs[:-1]
100 Записывает в propName значение Sdf.Path.JoinIdentifier([propertyNSPrefixOverride, propName])
104 Если primDefForAttrPruning
105   Записывает в primDefAttr значение primDefForAttrPruning.GetAttributeDefinition(propName)
106   Если primDefAttr
107     Записывает в usdAttrType значение primDefAttr.GetTypeName()
108     Если (usdAttrType != attrType)
109       Вызывает Tf.Warn("Generated schema's property type '%s', " "differs usd schema's property type '%s', for " "duplicated property '%s'" %(attrType, usdAttrType, propName))
113     Возвращает propName
116 Записывает в options значение prop.GetOptions()
117 Если options and attrType == Sdf.ValueTypeNames.String
118   Записывает в attrType значение Sdf.ValueTypeNames.Token
120 Записывает в attrVariability значение Sdf.VariabilityUniform \ if ((PropertyDefiningKeys.USD_VARIABILITY in propMetadata) and propMetadata[PropertyDefiningKeys.USD_VARIABILITY] == PropertyDefiningKeys.SDF_VARIABILITY_UNIFORM_STRING) \ else Sdf.VariabilityVarying
125 Записывает в attrSpec значение Sdf.AttributeSpec(primSpec, propName, attrType, attrVariability)
130 Записывает в attr значение stage.GetAttributeAtPath(attrSpec.path)
131 Если not attr
132   Вызывает Tf.RaiseCodingError( "Failed to find composed attribute (%s) on " \ "schema (%s)" % (propName, primSpec.name))
136 Записывает в attrHints значение UsdUI.AttributeHints(attr)
137 Если not attrHints
138   Вызывает Tf.RaiseCodingError( "Failed to populate UI hints for attribute (%s) on " \ "schema (%s)" % (propName, primSpec.name))
142 Если PropertyDefiningKeys.WIDGET in prop.GetMetadata().keys()
143   Если (prop.GetMetadata()[PropertyDefiningKeys.WIDGET] == \ PropertyDefiningKeys.NULL_VALUE)
145     Вызывает attrHints.SetHidden(True)
147 Если prop.GetHelp()
148   Вызывает _SetSchemaUserDocFields(attrSpec, prop.GetHelp())
149 Иначе, если prop.GetLabel()
150   Вызывает _SetSchemaUserDocFields(attrSpec, prop.GetLabel())
152 Если prop.GetPage()
153   Вызывает attrHints.SetDisplayGroup(prop.GetPage())
154 Если prop.GetLabel()
155   Вызывает attrHints.SetDisplayName(prop.GetLabel())
156 Если prop.GetShownIf()
157   Вызывает attrHints.SetShownIf(prop.GetShownIf())
159 Вызывает _PopulateArraySizeConstraint(attr, prop)
160 Вызывает _PopulateLimits(attr, prop)
161 Вызывает _PopulateOptions(attrHints, attrSpec, prop, propName, attrType)
163 Записывает в attrSpec.default значение prop.GetDefaultValueAsSdfType()
167 Если propertyNSPrefixOverride == UsdShade.Tokens.inputs[:-1] and \ not prop.IsConnectable()
169   Вызывает attrSpec.SetInfo(PropertyDefiningKeys.CONNECTABILITY, UsdShade.Tokens.interfaceOnly)
172 Возвращает propName
```

<a id="sym-2112337"></a>

## _SetSchemaUserDocFields

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/updateSchemaWithSdrNode.py, строка 174 · function

```
_SetSchemaUserDocFields(spec, doc)
```

AST · строки 174–184

```
175 Операция — """
    Sets the user doc custom metadata fields in the generated schema for prim 
    and attribute specs. 
    """
181 Записывает в spec.customData[UserDocConstants.USERDOC_BRIEF] значение doc
184 Записывает в spec.customData[UserDocConstants.USERDOC_FULL] значение doc
```

<a id="sym-2112338"></a>

## StringToBool

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/updateSchemaWithSdrNode.py, строка 187 · function

```
StringToBool(val)
```

AST · строки 187–201

```
188 Операция — """Convert a string representation of truth to True or False.

    True values are 'y', 'yes', 't', 'true', 'on', and '1';
    False values are 'n', 'no', 'f', 'false', 'off', and '0'.

    Raises ValueError if `val` is anything else.
    """
195 Записывает в val значение val.lower()
196 Если val in ('y', 'yes', 't', 'true', 'on', '1')
197   Возвращает True
198 Иначе, если val in ('n', 'no', 'f', 'false', 'off', '0')
199   Возвращает False
200 Иначе
201   Выбрасывает исключение — raise ValueError(f"Invalid truth value: {val}")
```

<a id="sym-2112339"></a>

## _PopulateArraySizeConstraint

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/updateSchemaWithSdrNode.py, строка 203 · function

```
_PopulateArraySizeConstraint(attr, sdrProp)
```

AST · строки 203–253

```
204 Если not sdrProp.IsArray()
205   Завершает вызов без значения
211 Записывает в staticSizeTypes значение [ Sdf.ValueTypeNames.Int2, Sdf.ValueTypeNames.Int3, Sdf.ValueTypeNames.Int4, Sdf.ValueTypeNames.Float2, Sdf.ValueTypeNames.Float3, Sdf.ValueTypeNames.Float4, ]
219 Если sdrProp.GetTypeAsSdfType().GetSdfType() in staticSizeTypes
220   Завершает вызов без значения
224 Записывает в arraySize значение sdrProp.GetArraySize()
225 Записывает в hasFixedArraySize значение arraySize > 0 and not sdrProp.IsDynamicArray()
227 Записывает в tupleSize значение sdrProp.GetTupleSize()
235 Если tupleSize > 0
236   Вызывает attr.SetArraySizeConstraint(-tupleSize)
245   Если hasFixedArraySize
246     Записывает в consistentStr значение 'inconsistent ' \ if arraySize % tupleSize != 0 else ''
248     Вызывает Tf.Warn("Ignoring %sarraySize (%d) specified with tupleSize (%d) " "for attribute (%s) on schema (%s)" % \ (consistentStr, arraySize, tupleSize, attr.GetName(), attr.GetPrim().GetName()))
252 Иначе, если hasFixedArraySize
253   Вызывает attr.SetArraySizeConstraint(arraySize)
```

<a id="sym-2112340"></a>

## _ParseLimitsValue

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/updateSchemaWithSdrNode.py, строка 255 · function

```
_ParseLimitsValue(key, attr, sdrProp)
```

AST · строки 255–266

```
258 Если v := sdrProp.GetMetadata().get(key)
259   Записывает в parsed, err значение Sdr.MetadataHelpers.ParseSdfValue(v, sdrProp)
260   Если not err
261     Возвращает parsed
262   Иначе
263     Вызывает Tf.Warn("Failed to parse %s value ('%s') for attribute %s " \ "on schema %s: %s" % \ (key, v, attr.GetName(), attr.GetPrim().GetName(), err))
266 Возвращает None
```

<a id="sym-2112341"></a>

## _SetLimits

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/updateSchemaWithSdrNode.py, строка 268 · function

```
_SetLimits(limits, minimum, maximum)
```

AST · строки 268–272

```
269 Если minimum is not None
270   Вызывает limits.SetMinimum(minimum)
271 Если maximum is not None
272   Вызывает limits.SetMaximum(maximum)
```

<a id="sym-2112342"></a>

## _PopulateLimits

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/updateSchemaWithSdrNode.py, строка 274 · function

```
_PopulateLimits(attr, sdrProp)
```

AST · строки 274–333

```
280 Записывает в minimum значение _ParseLimitsValue(PropertyDefiningKeys.MIN, attr, sdrProp)
281 Записывает в maximum значение _ParseLimitsValue(PropertyDefiningKeys.MAX, attr, sdrProp)
282 Записывает в sliderMin значение _ParseLimitsValue(PropertyDefiningKeys.SLIDER_MIN, attr, sdrProp)
283 Записывает в sliderMax значение _ParseLimitsValue(PropertyDefiningKeys.SLIDER_MAX, attr, sdrProp)
285 Записывает в strict значение None
286 Если v := sdrProp.GetMetadata().get(PropertyDefiningKeys.STRICT_LIMITS)
287   Защищённый блок — try
288     Записывает в strict значение StringToBool(v)
289     Обработчик исключения — except
290       Вызывает Tf.Warn("Failed to parse strictLimits value ('%s') for attribute " \ "%s on schema %s" % \ (v, attr.GetName(), attr.GetPrim().GetName()))
307 Записывает в sliderValsSpecified значение sliderMin is not None or sliderMax is not None
308 Записывает в regularValsSpecified значение minimum is not None or maximum is not None
310 Если sliderValsSpecified
311   Если regularValsSpecified
312     Если strict in (None, True)
314       Вызывает _SetLimits(attr.GetSoftLimits(), sliderMin, sliderMax)
315       Вызывает _SetLimits(attr.GetHardLimits(), minimum, maximum)
316     Иначе
319       Вызывает _SetLimits(attr.GetSoftLimits(), minimum, maximum)
320   Иначе, если strict in (None, False)
322     Вызывает _SetLimits(attr.GetSoftLimits(), sliderMin, sliderMax)
323   Иначе
326     Вызывает _SetLimits(attr.GetHardLimits(), sliderMin, sliderMax)
327 Иначе, если regularValsSpecified
328   Если strict in (None, True)
330     Вызывает _SetLimits(attr.GetHardLimits(), minimum, maximum)
331   Иначе
333     Вызывает _SetLimits(attr.GetSoftLimits(), minimum, maximum)
```

<a id="sym-2112343"></a>

## _ParseOptionValues

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/updateSchemaWithSdrNode.py, строка 335 · function

```
_ParseOptionValues(values, attrSpec, sdrProp, propName)
```

AST · строки 335–348

```
336 Записывает в result значение []
337 Цикл — for v in values
338   Записывает в parsedVal, err значение Sdr.MetadataHelpers.ParseSdfValue(v, sdrProp)
340   Если not err
341     Вызывает result.append(parsedVal)
342   Иначе
343     Вызывает Tf.Warn("Failed to parse option value ('%s') for attribute (%s) " \ "on schema (%s): %s" % \ (v, propName, attrSpec.owner.name, err))
346     Возвращает []
348 Возвращает result
```

<a id="sym-2112344"></a>

## _PopulateOptions

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/updateSchemaWithSdrNode.py, строка 350 · function

```
_PopulateOptions(attrHints, attrSpec, sdrProp, propName, attrType)
```

AST · строки 350–410

```
356 Записывает в options значение sdrProp.GetOptions()
357 Если not options or sdrProp.IsAssetIdentifier()
358   Завершает вызов без значения
368 Записывает в names, vals значение zip(*options)
369 Записывает в namesProvided значение not all(len(n) == 0 for n in names)
370 Записывает в valsProvided значение not all(len(v) == 0 for v in vals)
372 Записывает в isTokenValued значение attrType == Sdf.ValueTypeNames.Token
374 Записывает в populateLabels значение namesProvided and valsProvided
375 Записывает в populateTokens значение isTokenValued and \ (not populateLabels or Tf.GetEnvSetting('USD_POPULATE_LEGACY_ALLOWED_TOKENS'))
379 Если populateLabels
382   Записывает в parsedVals значение _ParseOptionValues(vals, attrSpec, sdrProp, propName)
383   Если parsedVals
384     Вызывает attrHints.SetValueLabels( dict(zip(names, parsedVals)))
386     Вызывает attrHints.SetValueLabelsOrder(names)
387   Иначе
388     Вызывает Tf.Warn("Could not set valueLabels for attribute (%s) on " \ "schema (%s)" % (propName, attrSpec.owner.name))
391 Если populateTokens
394   Если valsProvided
395     Записывает в attrSpec.allowedTokens значение vals
396   Иначе, если namesProvided
397     Записывает в attrSpec.allowedTokens значение names
399   Если populateLabels
403     Вызывает Tf.Warn("Wrote both valueLabels and allowedTokens for attribute " \ "(%s) on schema (%s). " % (propName, attrSpec.owner.name))
407 Если not isTokenValued and not populateLabels
408   Вызывает Tf.Warn("Ignoring allowedTokens provided for non-token (%s) " \ "valued attribute (%s) on schema (%s): %s" \ % (attrType, propName, attrSpec.owner.name, options))
```

<a id="sym-2112345"></a>

## UpdateSchemaWithSdrNode

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/updateSchemaWithSdrNode.py, строка 412 · function

```
UpdateSchemaWithSdrNode(schemaLayer, sdrNode, renderContext="", overrideIdentifier="")
```

AST · строки 412–854

```
414 Операция — """
    Updates the given schemaLayer with primSpec and propertySpecs from sdrNode
    metadata. 

    A renderContext can be provided which is used in determining the
    shaderId namespace, which follows the pattern: 
    "<renderContext>:<SdrShaderNodeContext>:shaderId". Note that we are using a
    node's context (SDR_NODE_CONTEXT_TOKENS) here to construct the shaderId
    namespace, so shader parsers should make sure to use appropriate
    SDR_NODE_CONTEXT_TOKENS in the node definitions.

    overrideIdentifier parameter is the identifier which should be used when 
    the identifier of the node being processed differs from the one Sdr will 
    discover at runtime, such as when this function is def a node constructed 
    from an explicit asset path. This should only be used when clients know the 
    identifier being passed is the true identifier which sdr Runtime will 
    provide when querying using GetShaderNodeByIdentifierAndType, etc.

    It consumes the following attributes (that manifest as Sdr 
    metadata) in addition to many of the standard Sdr metadata
    specified and parsed (via its parser plugin).

    Node Level Metadata:
        - "schemaName": Name of the new schema populated from the given sdrNode
          (Required)
        - "schemaKind": Specifies the UsdSchemaKind for the schema being
          populated from the sdrNode. (Note that this does not support
          multiple apply schema kinds).
        - "schemaBase": Base schema from which the new schema should inherit
          from. Note this defaults to "APISchemaBase" for an API schema or 
          "Typed" for a concrete scheme.
        - "apiSchemasForAttrPruning": A list of core API schemas which will be
          composed together and any shared shader property from this prim
          definition is pruned from the resultant schema. 
        - "typedSchemaForAttrPruning": A core typed schema which will be
          composed together with the apiSchemasForAttrPruning and any shared 
          shader property from this prim definition is pruned from the 
          resultant schema. If no typedSchemaForAttrPruning is provided then 
          only the apiSchemasForAttrPruning are composed to create a prim 
          definition. This will only be used when creating an APISchema.
        - "apiSchemaAutoApplyTo": The schemas to which the sdrNode populated 
          API schema will autoApply to.
        - "apiSchemaCanOnlyApplyTo": If specified, the API schema generated 
          from the sdrNode can only be validly applied to this set of schemas.
        - "providesUsdShadeConnectableAPIBehavior": Used to enable a 
          connectability behavior for an API schema.
        - "isUsdShadeContainer": Only used when
          providesUsdShadeConnectableAPIBehavior is set to true. Marks the
          connectable prim as a UsdShade container type.
        - "requiresUsdShadeEncapsulation": Only used when
          providesUsdShadeConnectableAPIBehavior is set to true. Configures the
          UsdShade encapsulation rules governing its connectableBehavior.
        - "tfTypeNameSuffix": Class name which will get registered with TfType 
          system. This gets appended to the domain name to register with TfType.
        - "schemaPropertyNSPrefixOverride": Node level metadata which can drive
          all node's properties namespace prefix. This can be useful for
          non connectable nodes which should not get UsdShade inputs and outputs
          namespace prefix.

    Property Level Metadata:
        - "usdVariability": Property level metadata which specifies a specific 
          sdrNodeProperty should have its USD variability set to Uniform or 
          Varying
        - "usdSuppressProperty": A property level metadata which determines if 
          the property should be suppressed from translation from args to 
          property spec.
        - "propertyNSPrefixOverride": Provides a way to override a property's
          namespace from the default (inputs:/outputs:) or from a node's
          schemaPropertyNSPrefixOverride metadata.

    Sdr Property Metadata to SdfPropertySpec Translations
        - A "null" value for Widget SdrShaderProperty metadata translates to
          'hidden' in the SdfPropertySpec's uiHints metadata dictionary.
        - SdrShaderProperty's Help metadata (Label metadata if Help metadata not
          provided) translates to the SdfPropertySpec's userDocBrief and userDoc
          custom metadata strings.  
        - SdrShaderProperty's Page metadata translates to 'displayGroup'
          in the SdfPropertySpec's uiHints metadata dictionary.
        - SdrShaderProperty's Label metadata translates to 'displayName'
          in the SdfPropertySpec's uiHints metadata dictionary.
        - SdrShaderProperty's Options translates to either 'allowedTokens'
          (when either labels or values are provided) or 'valueLabels' (when
          both labels and values are provided) in the SdfPropertySpec's uiHints
          metadata dictionary. For backwards compatibility, set
          USD_POPULATE_LEGACY_ALLOWED_TOKENS to write allowedTokens in addition
          to valueLabels for string- and token-valued attributes that provide
          both labels and values.
        - SdrShaderProperty's Default value translates to the SdfPropertySpec's
          Default value.
        - Connectable input properties translates to InterfaceOnly
          SdfPropertySpec's CONNECTABILITY.
    """
507 Операция — import os
510 Если not schemaLayer
511   Вызывает Tf.Warn("No Schema Layer provided")
512   Завершает вызов без значения
513 Если sdrNode is None
518   Вызывает Tf.Warn("No valid sdrNode provided")
519   Завершает вызов без значения
521 Записывает в sdrNodeMetadata значение sdrNode.GetMetadata()
523 Если SchemaDefiningKeys.SCHEMA_NAME not in sdrNodeMetadata
524   Вызывает Tf.Warn("Sdr Node (%s) does not define a schema name metadata." \ %(sdrNode.GetName()))
526   Завершает вызов без значения
527 Записывает в schemaName значение sdrNodeMetadata[SchemaDefiningKeys.SCHEMA_NAME]
528 Если not Tf.IsValidIdentifier(schemaName)
529   Вызывает Tf.RaiseRuntimeError("schemaName (%s) is an invalid identifier; " "Provide a valid USD identifer for schemaName, example (%s) " %(schemaName, Tf.MakeValidIdentifier(schemaName)))
533 Записывает в tfTypeNameSuffix значение None
534 Если SchemaDefiningKeys.TF_TYPENAME_SUFFIX in sdrNodeMetadata
535   Записывает в tfTypeNameSuffix значение sdrNodeMetadata[SchemaDefiningKeys.TF_TYPENAME_SUFFIX]
536   Если not Tf.IsValidIdentifier(tfTypeNameSuffix)
537     Вызывает Tf.RaiseRuntimeError("tfTypeNameSuffix (%s) is an invalid " \ "identifier" %(tfTypeNameSuffix))
540 Если SchemaDefiningKeys.SCHEMA_KIND not in sdrNodeMetadata
541   Записывает в schemaKind значение SchemaDefiningMiscConstants.TYPED_SCHEMA
542 Иначе
543   Записывает в schemaKind значение sdrNodeMetadata[SchemaDefiningKeys.SCHEMA_KIND]
546 Записывает в isAPI значение schemaKind == SchemaDefiningMiscConstants.SINGLE_APPLY_SCHEMA
547 Записывает в isTyped значение schemaKind == SchemaDefiningMiscConstants.TYPED_SCHEMA
550 Если isAPI and \ not schemaName.endswith(SchemaDefiningMiscConstants.API_STRING)
552   Вызывает Tf.Warn("node metadata implies the generated schema being created is " "an API schema, fixing schemaName to reflect that")
554   Записывает в schemaName значение schemaName + SchemaDefiningMiscConstants.API_STRING
556 Если isAPI and tfTypeNameSuffix and \ not tfTypeNameSuffix.endswith(SchemaDefiningMiscConstants.API_STRING)
558   Вызывает Tf.Warn("node metadata implies the generated schema being created " "is an API schema, fixing tfTypeNameSuffix to reflect that")
560   Записывает в tfTypeNameSuffix значение tfTypeNameSuffix + \ SchemaDefiningMiscConstants.API_STRING
563 Если SchemaDefiningKeys.SCHEMA_BASE not in sdrNodeMetadata
564   Вызывает Tf.Warn("No schemaBase specified in node metadata, defaulting to " "APISchemaBase for API schemas else Typed")
566   Записывает в schemaBase значение SchemaDefiningMiscConstants.API_SCHEMA_BASE if isAPI \ else SchemaDefiningMiscConstants.TYPED_SCHEMA
568 Иначе
569   Записывает в schemaBase значение sdrNodeMetadata[SchemaDefiningKeys.SCHEMA_BASE]
571 Записывает в apiSchemaAutoApplyTo значение None
572 Если SchemaDefiningKeys.API_SCHEMA_AUTO_APPLY_TO in sdrNodeMetadata
573   Обновляет apiSchemaAutoApplyTo операцией = \ с sdrNodeMetadata[SchemaDefiningKeys.API_SCHEMA_AUTO_APPLY_TO] \ .split('|')
577 Записывает в apiSchemaCanOnlyApplyTo значение None
578 Если SchemaDefiningKeys.API_SCHEMA_CAN_ONLY_APPLY_TO in sdrNodeMetadata
579   Обновляет apiSchemaCanOnlyApplyTo операцией = \ с sdrNodeMetadata[SchemaDefiningKeys.API_SCHEMA_CAN_ONLY_APPLY_TO] \ .split('|')
583 Записывает в providesUsdShadeConnectableAPIBehavior значение False
584 Если SchemaDefiningKeys.PROVIDES_USD_SHADE_CONNECTABLE_API_BEHAVIOR in \ sdrNodeMetadata
586   Обновляет providesUsdShadeConnectableAPIBehavior операцией = \ с StringToBool(sdrNodeMetadata[SchemaDefiningKeys. \ PROVIDES_USD_SHADE_CONNECTABLE_API_BEHAVIOR])
590 Записывает в apiSchemasForAttrPruning значение None
591 Если SchemaDefiningKeys.API_SCHEMAS_FOR_ATTR_PRUNING in sdrNodeMetadata
592   Обновляет apiSchemasForAttrPruning операцией = \ с sdrNodeMetadata[SchemaDefiningKeys.API_SCHEMAS_FOR_ATTR_PRUNING] \ .split('|')
596 Записывает в typedSchemaForAttrPruning значение ""
597 Если isAPI and \ SchemaDefiningKeys.TYPED_SCHEMA_FOR_ATTR_PRUNING in sdrNodeMetadata
599   Обновляет typedSchemaForAttrPruning операцией = \ с sdrNodeMetadata[SchemaDefiningKeys.TYPED_SCHEMA_FOR_ATTR_PRUNING]
602 Записывает в schemaPropertyNSPrefixOverride значение None
603 Если SchemaDefiningKeys.SCHEMA_PROPERTY_NS_PREFIX_OVERRIDE in sdrNodeMetadata
604   Обновляет schemaPropertyNSPrefixOverride операцией = \ с sdrNodeMetadata[ \ SchemaDefiningKeys.SCHEMA_PROPERTY_NS_PREFIX_OVERRIDE]
608 Записывает в usdSchemaReg значение Usd.SchemaRegistry()
621 Записывает в schemaBaseProvidesConnectability значение UsdShade.ConnectableAPI. \ HasConnectableAPI(usdSchemaReg.GetTypeFromName(schemaBase))
624 Записывает в emitSdrOutput значение True
625 Цикл — for outputName in sdrNode.GetShaderOutputNames()
626   Если PropertyDefiningKeys.USD_SUPPRESS_PROPERTY in \ sdrNode.GetShaderOutput(outputName).GetMetadata()
628     Записывает в emitSdrOutput значение False
629     Выходит из ближайшего цикла или switch — break
631 Если (emitSdrOutput and \ len(sdrNode.GetShaderOutputNames()) > 0 and \ schemaPropertyNSPrefixOverride is not None and \ not _IsNSPrefixConnectableAPICompliant( \ schemaPropertyNSPrefixOverride))
636   Вызывает Tf.RaiseRuntimeError("Presence of (%s) output parameters contradicts " \ "the presence of schemaPropertyNSPrefixOverride (\"%s\"), as it " \ "is illegal for non-connectable nodes to contain output " \ "parameters, or shader nodes' outputs to not have the \"outputs\"" \ "namespace prefix." %(len(sdrNode.GetShaderOutputNames()), \ schemaPropertyNSPrefixOverride))
643 Если (schemaBaseProvidesConnectability and \ schemaPropertyNSPrefixOverride is not None and \ not _IsNSPrefixConnectableAPICompliant( \ schemaPropertyNSPrefixOverride))
647   Вызывает Tf.Warn("Node %s provides UsdShade-Connectability as it derives from " \ "%s, schemaPropertyNSPrefixOverride \"%s\" will not be used." \ %(schemaName, schemaBase, schemaPropertyNSPrefixOverride))
652   Записывает в schemaPropertyNSPrefixOverride значение "inputs"
654 Записывает в primSpec значение schemaLayer.GetPrimAtPath(schemaName)
656 Если (primSpec)
659   Если primSpec.nameParent
660     Операция — del primSpec.nameParent.nameChildren[primSpec.name]
661   Иначе
662     Операция — del primSpec.nameRoot.nameChildren[primSpec.name]
664 Записывает в primSpec значение Sdf.PrimSpec(schemaLayer, schemaName, Sdf.SpecifierClass, "" if isAPI else schemaName)
667 Записывает в primSpec.inheritPathList.explicitItems значение ["/" + schemaBase]
669 Записывает в primSpecCustomData значение {}
670 Если isAPI
671   Записывает в primSpecCustomData["apiSchemaType"] значение schemaKind
672 Если tfTypeNameSuffix
677   Записывает в primSpecCustomData["className"] значение tfTypeNameSuffix
679 Если apiSchemaAutoApplyTo
680   Обновляет primSpecCustomData['apiSchemaAutoApplyTo'] операцией = \ с Vt.TokenArray(apiSchemaAutoApplyTo)
682 Если apiSchemaCanOnlyApplyTo
683   Обновляет primSpecCustomData['apiSchemaCanOnlyApplyTo'] операцией = \ с Vt.TokenArray(apiSchemaCanOnlyApplyTo)
686 Если providesUsdShadeConnectableAPIBehavior
687   Записывает в extraPlugInfo значение { SchemaDefiningKeys.PROVIDES_USD_SHADE_CONNECTABLE_API_BEHAVIOR \ : True }
691   Цикл — for propKey in [SchemaDefiningKeys.IS_USD_SHADE_CONTAINER, \ SchemaDefiningKeys.REQUIRES_USD_SHADE_ENCAPSULATION]
693     Если propKey in sdrNodeMetadata
697       Записывает в propValue значение StringToBool(sdrNodeMetadata[propKey])
698       Записывает в extraPlugInfo[propKey] значение bool(propValue)
700   Записывает в primSpecCustomData['extraPlugInfo'] значение extraPlugInfo
702 Записывает в primSpec.customData значение primSpecCustomData
704 Записывает в doc значение sdrNode.GetHelp()
705 Если doc != ""
706   Вызывает _SetSchemaUserDocFields(primSpec, doc)
713 Записывает в delegate значение UsdUtils.CoalescingDiagnosticDelegate()
714 Записывает в stage значение Usd.Stage.Open(schemaLayer)
715 Операция — del delegate
717 Если not stage
718   Вызывает Tf.RaiseCodingError( "Failed to open schema layer '%s' on a stage" \ % schemaLayer.identifier)
723 Записывает в nodePrim значение stage.GetPrimAtPath(primSpec.path)
724 Если not nodePrim
725   Вызывает Tf.RaiseCodingError( "Failed to find composed node prim '%s'" % primSpec.name)
728 Записывает в primHints значение UsdUI.PrimHints(nodePrim)
729 Цикл — for page in sdrNode.GetOpenPages()
730   Вызывает primHints.SetDisplayGroupExpanded(page, True)
734 Записывает в primDefForAttrPruning значение None
735 Если apiSchemasForAttrPruning
736   Записывает в primDefForAttrPruning значение usdSchemaReg.BuildComposedPrimDefinition( typedSchemaForAttrPruning, apiSchemasForAttrPruning)
738 Иначе
739   Обновляет primDefForAttrPruning операцией = \ с usdSchemaReg.FindConcretePrimDefinition(typedSchemaForAttrPruning)
745 Записывает в propOrder значение []
753 Записывает в attrsWithShownIf значение []
754 Записывает в attrRenames значение {}
756 Вложенное определение — def _recordAttrInfo(attrName, sdrProp):
768 Цикл — for propName in sdrNode.GetShaderInputNames()
769   Записывает в sdrProp значение sdrNode.GetShaderInput(propName)
770   Записывает в attrName значение _CreateAttrSpecFromNodeAttribute( primSpec, sdrProp, stage, primDefForAttrPruning, schemaPropertyNSPrefixOverride)
773   Если attrName
774     Вызывает _recordAttrInfo(attrName, sdrProp)
778 Цикл — for propName in sdrNode.GetShaderOutputNames()
779   Записывает в sdrProp значение sdrNode.GetShaderOutput(propName)
780   Записывает в attrName значение _CreateAttrSpecFromNodeAttribute( primSpec, sdrProp, stage, primDefForAttrPruning, UsdShade.Tokens.outputs[:-1], False)
783   Если attrName
784     Вызывает _recordAttrInfo(attrName, sdrProp)
788 Цикл — for attr in attrsWithShownIf
789   Записывает в attrHints значение UsdUI.AttributeHints(attr)
790   Если attrHints
793     Вызывает attrHints.SetShownIf( UsdUtils._BooleanExpressionRenameVariables( attrHints.GetShownIf(), attrRenames))
797 Записывает в pagesShownIf значение sdrNode.GetPagesShownIf()
798 Цикл — for page, expr in pagesShownIf.items(): # XXX: Ditto above
800   Обновляет pagesShownIf[page] операцией = \ с UsdUtils._BooleanExpressionRenameVariables(expr, attrRenames)
803 Если pagesShownIf
804   Вызывает primHints.SetDisplayGroupsShownIf(pagesShownIf)
808 Если (isTyped or isAPI) and propOrder
809   Записывает в primSpec.propertyOrder значение propOrder
812 Если (schemaBaseProvidesConnectability or \ schemaPropertyNSPrefixOverride is None or \ _IsNSPrefixConnectableAPICompliant(schemaPropertyNSPrefixOverride))
818   Записывает в sdrRegistry значение Sdr.Registry()
819   Записывает в shaderNodesForShaderIdAttrs значение [ node for node in sdrRegistry.GetShaderNodesByIdentifier( sdrNode.GetIdentifier())]
822   Записывает в shaderIdAttrNames значение set()
823   Цикл — for node in shaderNodesForShaderIdAttrs
825     Вызывает shaderIdAttrNames.add(Sdf.Path.JoinIdentifier( \ [renderContext, node.GetContext(), PropertyDefiningKeys.SHADER_ID]))
829   Цикл — for shaderIdAttrName in shaderIdAttrNames
830     Записывает в shaderIdAttrSpec значение Sdf.AttributeSpec(primSpec, shaderIdAttrName, Sdf.ValueTypeNames.Token, Sdf.VariabilityUniform)
835     Обновляет shaderIdAttrSpec.displayGroup операцией = \ с PropertyDefiningKeys.INTERNAL_DISPLAY_GROUP
841     Записывает в shaderIdAttrSpec.default значение sdrNode.GetIdentifier()
844 Обновляет schemaBasePrimDefinition операцией = \ с Usd.SchemaRegistry().FindConcretePrimDefinition(schemaBase)
846 Если schemaBasePrimDefinition and \ SchemaDefiningMiscConstants.NodeDefAPI in \ schemaBasePrimDefinition.GetAppliedAPISchemas()
849   Записывает в infoIdAttrSpec значение Sdf.AttributeSpec(primSpec, \ UsdShade.Tokens.infoId, Sdf.ValueTypeNames.Token, \ Sdf.VariabilityUniform)
852   Записывает в infoIdAttrSpec.default значение nodeIdentifier
854 Вызывает schemaLayer.Save()
```

<a id="sym-2112346"></a>

## UpdateSchemaWithSdrNode::_recordAttrInfo

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/updateSchemaWithSdrNode.py, строка 756 · function

```
UpdateSchemaWithSdrNode::_recordAttrInfo(attrName, sdrProp)
```

AST · строки 756–765

```
757 Вызывает propOrder.append(attrName)
758 Записывает в attrRenames[sdrProp.GetName()] значение attrName
760 Записывает в attr значение stage.GetAttributeAtPath( primSpec.path.AppendProperty(attrName))
762 Записывает в attrHints значение UsdUI.AttributeHints(attr)
764 Если attrHints and attrHints.GetShownIf()
765   Вызывает attrsWithShownIf.append(attr)
```

<a id="sym-2112347"></a>

## _Print

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/usdzUtils.py, строка 20 · function

```
_Print(msg)
```

AST · строки 20–21

```
21 Вызывает print(msg)
```

<a id="sym-2112348"></a>

## _Err

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/usdzUtils.py, строка 23 · function

```
_Err(msg)
```

AST · строки 23–24

```
24 Вызывает sys.stderr.write(msg + '\n')
```

<a id="sym-2112349"></a>

## _AllowedUsdzExtensions

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/usdzUtils.py, строка 26 · function

```
_AllowedUsdzExtensions()
```

AST · строки 26–27

```
27 Возвращает [".usdz"]
```

<a id="sym-2112350"></a>

## _AllowedUsdExtensions

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/usdzUtils.py, строка 29 · function

```
_AllowedUsdExtensions()
```

AST · строки 29–30

```
30 Возвращает [".usd", ".usda", ".usdc"]
```

<a id="sym-2112351"></a>

## ExtractUsdzPackage

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/usdzUtils.py, строка 32 · function

```
ExtractUsdzPackage(usdzFile, extractDir, recurse, verbose, force)
```

AST · строки 32–81

```
33 Операция — """
    Given a usdz package usdzFile, extracts the contents of the archive under
    the extractDir directory. Since usdz packages can contain other usdz
    packages, recurse flag can be used to extract the nested structure
    appropriately.
    """
39 Если (not usdzFile.endswith('.usdz'))
40   Вызывает _Print("\'%s\' does not have .usdz extension" % usdzFile)
41   Возвращает False
43 Если (not os.path.exists(usdzFile))
44   Вызывает _Print("usdz file \'%s\' does not exist." % usdzFile)
46 Если (not extractDir)
47   Вызывает _Print("No extract dir specified")
48   Возвращает False
50 Если force and os.path.isdir(os.path.abspath(extractDir))
51   Вызывает shutil.rmtree(os.path.abspath(extractDir))
53 Если os.path.isdir(extractDir)
54   Вызывает _Print("Extract Dir: \'%s\' already exists." % extractDir)
55   Возвращает False
57 Вложенное определение — def _ExtractZip(zipFile, extractedDir, recurse, verbose):
75 Записывает в tmpExtractPath значение tempfile.mkdtemp()
76 Защищённый блок — try
77   Вызывает _ExtractZip(usdzFile, tmpExtractPath, recurse, verbose)
78   Вызывает shutil.move(os.path.abspath(tmpExtractPath), os.path.abspath(extractDir))
79   Обработчик исключения — except
80     Вызывает shutil.rmtree(tmpExtractPath)
81 Возвращает True
```

<a id="sym-2112352"></a>

## ExtractUsdzPackage::_ExtractZip

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/usdzUtils.py, строка 57 · function

```
ExtractUsdzPackage::_ExtractZip(zipFile, extractedDir, recurse, verbose)
```

AST · строки 57–70

```
58 В контексте — with zipfile.ZipFile(zipFile) as usdzArchive
59   Если verbose
60     Вызывает _Print("Extracting usdz file \'%s\' to \'%s\'" \ %(zipFile, extractedDir))
62   Вызывает usdzArchive.extractall(extractedDir)
63   Если recurse
64     Цикл — for item in os.listdir(extractedDir)
65       Если item.endswith('.usdz')
66         Вызывает _Print("Extracting item \'%s\'." %item)
67         Записывает в itemPath значение os.path.join(extractedDir, item)
68         Вызывает _ExtractZip(itemPath, os.path.splitext(itemPath)[0], recurse, verbose)
70         Вызывает os.remove(os.path.abspath(itemPath))
```

<a id="sym-2112353"></a>

## __init__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/usdzUtils.py, строка 92 · function

```
__init__(self, usdzFile, verbose, parentDir=None)
```

AST · строки 92–107

```
96 Если parentDir
97   Записывает в self._tmpDir значение None
98 Иначе
99   Записывает в self._tmpDir значение tempfile.mkdtemp()
100 Записывает в usdzFileDir значение os.path.splitext(usdzFile)[0]
101 Записывает в self.extractDir значение os.path.join(parentDir, usdzFileDir) if parentDir \ else os.path.join(self._tmpDir, usdzFileDir)
103 Записывает в self.usdzFile значение os.path.abspath(usdzFile)
104 Записывает в self.verbose значение verbose
105 Если self.verbose
106   Вызывает _Print("Initializing UsdzAssetIterator for (%s) with (%s) temp " \ "extract dir" %(self.usdzFile, self.extractDir))
```

<a id="sym-2112354"></a>

## _ExtractedFiles

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/usdzUtils.py, строка 109 · function

```
_ExtractedFiles(self)
```

AST · строки 109–112

```
110 Возвращает [os.path.relpath(os.path.join(root, f), self.extractDir) \ for root, dirs, files in os.walk(self.extractDir) \ for f in files]
```

<a id="sym-2112355"></a>

## _CreateUsdzPackage

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/usdzUtils.py, строка 116 · function

```
_CreateUsdzPackage(usdzFile, filesToAdd, verbose)
```

AST · строки 116–134

```
117 Если (not usdzFile.endswith('.usdz'))
118   Возвращает False
120 Операция — from pxr import Sdf, Tf
121 В контексте — with Sdf.ZipFileWriter.CreateNew(usdzFile) as usdzWriter: # Note that any exception raised here will result in ZipFileWriter's # exit discarding the usdzFile.
124   Цикл — for f in filesToAdd
125     Если verbose
126       Вызывает print('.. adding: %s' % f)
127     Защищённый блок — try
128       Вызывает usdzWriter.AddFile(f)
129       Обработчик исключения — except Tf.ErrorException as e
130         Вызывает _Err('CreateUsdzPackage failed to add file \'%s\' to ' 'package. Discarding package.' % f)
133         Выбрасывает исключение — raise
134   Возвращает True
```

<a id="sym-2112356"></a>

## __enter__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/usdzUtils.py, строка 136 · function

```
__enter__(self)
```

AST · строки 136–140

```
138 Вызывает ExtractUsdzPackage(self.usdzFile, self.extractDir, False, self.verbose, True)
140 Возвращает self
```

<a id="sym-2112357"></a>

## __exit__

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/usdzUtils.py, строка 142 · function

```
__exit__(self, excType, excVal, excTB)
```

AST · строки 142–163

```
144 Операция — from pxr import Tf
146 Если not os.path.exists(self.extractDir)
147   Завершает вызов без значения
148 Записывает в restoreDir значение os.getcwd()
149 Вызывает os.chdir(self.extractDir)
150 Записывает в filesToAdd значение self._ExtractedFiles()
151 Если self.verbose
152   Вызывает _Print("Packing files [%s] in (%s) directory as (%s) usdz " \ "package." %(", ".join(filesToAdd), self.extractDir, self.usdzFile))
156 Защищённый блок — try
157   Если excType is None
158     Вызывает UsdzAssetIterator._CreateUsdzPackage( self.usdzFile, filesToAdd, self.verbose)
160 finally
162   Вызывает os.chdir(restoreDir)
163   Вызывает shutil.rmtree(self.extractDir)
```

<a id="sym-2112358"></a>

## UsdAssets

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/usdzUtils.py, строка 165 · function

```
UsdAssets(self)
```

AST · строки 165–190

```
166 Операция — """
    Generator for UsdAssets respecting nested usdz assets.
    """
169 Если not os.path.exists(self.extractDir)
170   Передаёт управление итератору — yield
171   Завершает вызов без значения
173 Записывает в allowedExtensions значение _AllowedUsdzExtensions() + _AllowedUsdExtensions()
174 Записывает в extractedFiles значение [f for f in self._ExtractedFiles() if \ os.path.splitext(f)[1] in allowedExtensions]
176 Записывает в restoreDir значение os.getcwd()
177 Вызывает os.chdir(self.extractDir)
178 Цикл — for extractedFile in extractedFiles
179   Если os.path.splitext(extractedFile)[1] in _AllowedUsdzExtensions()
180     Если self.verbose
181       Вызывает _Print("Iterating nested usdz asset: %s" %extractedFile)
183     В контексте — with UsdzAssetIterator(extractedFile, self.verbose, self.extractDir) as nestedUsdz
185       Передаёт управление итератору — yield from nestedUsdz.UsdAssets()
186   Иначе
187     Если self.verbose
188       Вызывает _Print("Iterating usd asset: %s" %extractedFile)
189     Передаёт управление итератору — yield extractedFile
190 Вызывает os.chdir(restoreDir)
```

<a id="sym-2112359"></a>

## AllAssets

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/UsdUtils/usdzUtils.py, строка 192 · function

```
AllAssets(self)
```

AST · строки 192–215

```
193 Операция — """
    Generator for all assets packed in the usdz package, respecting nested
    usdz assets.
    """
197 Если not os.path.exists(self.extractDir)
198   Передаёт управление итератору — yield
199   Завершает вызов без значения
201 Записывает в extractedFiles значение self._ExtractedFiles()
202 Записывает в restoreDir значение os.getcwd()
203 Вызывает os.chdir(self.extractDir)
204 Цикл — for extractedFile in extractedFiles
205   Если os.path.splitext(extractedFile)[1] in _AllowedUsdzExtensions()
206     Если self.verbose
207       Вызывает _Print("Iterating nested usdz asset: %s" %extractedFile)
208     В контексте — with UsdzAssetIterator(extractedFile, self.verbose, self.extractDir) as nestedUsdz
210       Передаёт управление итератору — yield from nestedUsdz.AllAssets()
211   Иначе
212     Если self.verbose
213       Вызывает _Print("Iterating usd asset: %s" %extractedFile)
214     Передаёт управление итератору — yield extractedFile
215 Вызывает os.chdir(restoreDir)
```

<a id="sym-2112360"></a>

## _CopyArrayFromBufferFuncs

Plugins/Runtime/USDCore/Content/Python/Lib/Win64/X64/site-packages/pxr/Vt/__init__.py, строка 20 · function

```
_CopyArrayFromBufferFuncs(moduleContents)
```

AST · строки 20–31

```
21 Записывает в funcs значение dict([(key, val) for (key, val) in moduleContents.items() if key.endswith('FromBuffer')])
23 Записывает в classes значение dict([(key, val) for (key, val) in moduleContents.items() if key.endswith('Array') and isinstance(val, type)])
26 Цикл — for funcName, func in funcs.items()
27   Записывает в className значение funcName[:-len('FromBuffer')]
28   Записывает в cls значение classes.get(className)
29   Если cls
30     Вызывает setattr(cls, 'FromBuffer', staticmethod(func))
31     Вызывает setattr(cls, 'FromNumpy', staticmethod(func))
```

<a id="sym-2112361"></a>

## replaceLibraryPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/modify_plugInfo_file.py, строка 6 · function

```
replaceLibraryPath(jsonFilePath, binariesPath)
```

AST · строки 6–48

```
7 Операция — '''
    Searches through the plugInfo.json file at the path given by jsonFilePath
    for a "LibraryPath" field and replaces its value with a path that has the
    directory portion of the path replaced by binariesPath.
    '''
12 Если not isinstance(jsonFilePath, pathlib.Path)
13   Записывает в jsonFilePath значение pathlib.Path(jsonFilePath)
14 Если not isinstance(binariesPath, pathlib.Path)
15   Записывает в binariesPath значение pathlib.Path(binariesPath)
17 Записывает в modified значение False
18 Записывает в outputLines значение []
20 Записывает в pattern значение re.compile('"LibraryPath": "([^"]+)"')
22 В контексте — with jsonFilePath.open(mode='r+') as jsonFile
23   Цикл — for jsonLine in jsonFile.readlines()
24     Записывает в match значение pattern.search(jsonLine)
25     Если not match
26       Вызывает outputLines.append(jsonLine)
27       Переходит к следующей итерации — continue
29     Записывает в matchedString значение match.group(1)
31     Если "@PLUG_INFO_LIBRARY_PATH@" in matchedString
33       Вызывает outputLines.append(jsonLine)
34       Переходит к следующей итерации — continue
36     Записывает в libPath значение pathlib.Path(matchedString)
37     Записывает в newLibPath значение binariesPath / libPath.name
38     Записывает в newJsonLine значение re.sub( matchedString, newLibPath.as_posix(), jsonLine)
40     Вызывает outputLines.append(newJsonLine)
41     Записывает в modified значение True
43   Если modified
44     Вызывает jsonFile.seek(0)
45     Вызывает jsonFile.writelines(outputLines)
46     Вызывает jsonFile.truncate()
48 Возвращает modified
```

<a id="sym-2112362"></a>

## main

Plugins/Runtime/USDCore/Source/ThirdParty/USD/modify_plugInfo_file.py, строка 51 · function

```
main()
```

AST · строки 51–71

```
52 Операция — import argparse
53 Операция — import os
55 Записывает в programName значение os.path.basename(sys.argv[0])
56 Записывает в parser значение argparse.ArgumentParser( prog=programName, description='Replaces "LibraryPath" in a plugInfo.json file')
60 Вызывает parser.add_argument( 'jsonFilePath', action='store', type=pathlib.Path, help='plugInfo.json file path')
63 Вызывает parser.add_argument( 'binariesPath', action='store', type=pathlib.Path, help='binaries directory path to replace in "LibraryPath"')
67 Записывает в args значение parser.parse_args()
69 Вызывает replaceLibraryPath(args.jsonFilePath, args.binariesPath)
71 Возвращает 0
```

<a id="sym-2112363"></a>

## __init__

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 26 · function

```
__init__(self)
```

AST · строки 26–31

```
27 Записывает в self.tests значение []
28 Записывает в self.before_each значение lambda: None
29 Записывает в self.before_all значение lambda: None
30 Записывает в self.after_each значение lambda: None
31 Записывает в self.after_all значение lambda: None
```

<a id="sym-2112364"></a>

## run

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 33 · function

```
run(self, *tests)
```

AST · строки 33–48

```
34 Операция — """
    Run the test functions provided as argument
    """
37 Записывает в tests значение self.filter_tests_by_platform(tests)
38 Вызывает self.set_expected_log_errors(tests)
39 Вызывает self.before_all()
41 Цикл — for test in tests
42   Если hasattr(test, '_registered')
43     Вызывает test()
45   Иначе
46     Вызывает self.run_one_test(test)
48 Вызывает self.after_all()
```

<a id="sym-2112365"></a>

## run_all

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 50 · function

```
run_all(self)
```

AST · строки 50–54

```
51 Операция — """
    Run all registered tests
    """
54 Вызывает self.run(*self.tests)
```

<a id="sym-2112366"></a>

## add_test

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 56 · function

```
add_test(self, function_under_test)
```

AST · строки 56–76

```
57 Операция — """
    Decorator. Register a test.
    It will wrap the test functions so that any raise exception will be output in the log,
    but will not stop script execution
    """
62 Операция — @wraps(function_under_test) def run_one_test(*args, **kwargs): self.run_one_test(function_under_test, *args, **kwargs)
66 Если hasattr(function_under_test, '_expected_log_error')
67   Записывает в run_one_test._expected_log_error значение function_under_test._expected_log_error
69 Если hasattr(function_under_test, '_platforms')
70   Записывает в run_one_test._platforms значение function_under_test._platforms
72 Записывает в run_one_test._registered значение 1
73 Записывает в run_one_test.__name__ значение function_under_test.__name__
75 Вызывает self.tests.append(run_one_test)
76 Возвращает run_one_test
```

<a id="sym-2112367"></a>

## add_test::run_one_test

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 63 · function

```
add_test::run_one_test(*args, **kwargs)
```

AST · строки 63–64

```
64 Вызывает self.run_one_test(function_under_test, *args, **kwargs)
```

<a id="sym-2112368"></a>

## skip_test

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 78 · function

```
skip_test(self, function_under_test)
```

AST · строки 78–83

```
79 Операция — """
    Decorator. Remove a register test function
    """
82 Вызывает self.tests.remove(function_under_test)
83 Возвращает function_under_test
```

<a id="sym-2112369"></a>

## set_before_all

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 85 · function

```
set_before_all(self, func)
```

AST · строки 85–90

```
86 Операция — """
    Decorator. Set a function to be executed before all test functions
    """
89 Записывает в self.before_all значение func
90 Возвращает func
```

<a id="sym-2112370"></a>

## set_before_each

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 92 · function

```
set_before_each(self, func)
```

AST · строки 92–97

```
93 Операция — """
    Decorator. Set a function to be executed before each test function
    """
96 Записывает в self.before_each значение func
97 Возвращает func
```

<a id="sym-2112371"></a>

## set_after_each

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 99 · function

```
set_after_each(self, func)
```

AST · строки 99–104

```
100 Операция — """
    Decorator. Set a function to be executed after each test function
    """
103 Записывает в self.after_each значение func
104 Возвращает func
```

<a id="sym-2112372"></a>

## set_after_all

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 106 · function

```
set_after_all(self, func)
```

AST · строки 106–111

```
107 Операция — """
    Decorator. Set a function to be executed after all test functions
    """
110 Записывает в self.after_all значение func
111 Возвращает func
```

<a id="sym-2112373"></a>

## run_one_test

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 113 · function

```
run_one_test(self, function_under_test, function_name=None)
```

AST · строки 113–134

```
114 Операция — """
    Execute test function so that any raised exception will be output in the log.
    It will call before_each and after_each functions
    """
118 Если function_name is None
119   Записывает в function_name значение function_under_test.__name__
121 Вызывает log('Testing %s' % function_name)
123 Вызывает self.before_each()
125 Защищённый блок — try
126   Вызывает function_under_test()
128   Обработчик исключения — except Exception as e
129     Вызывает log_error('%s - Exception: %r' % (function_name, e))
130     Цикл — for trace_line in traceback.format_exc().splitlines()
131       Вызывает log_error(trace_line)
133 finally
134   Вызывает self.after_each()
```

<a id="sym-2112374"></a>

## filter_tests_by_platform

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 137 · function

```
filter_tests_by_platform(tests)
```

AST · строки 137–148

```
138 Операция — """
    Filter out tests that are not supported on the current platform.
    """
141 Вложенное определение — def is_tested_platform(test):
148 Возвращает list(filter(is_tested_platform, tests))
```

<a id="sym-2112375"></a>

## filter_tests_by_platform::is_tested_platform

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 141 · function

```
filter_tests_by_platform::is_tested_platform(test)
```

AST · строки 141–146

```
142 Если hasattr(test, '_platforms') and Platform.editor not in test._platforms
143   Вызывает log('Skipping test %s, current platform not supported.' % test.__name__)
144   Возвращает False
146 Возвращает True
```

<a id="sym-2112376"></a>

## set_expected_log_errors

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 151 · function

```
set_expected_log_errors(tests)
```

AST · строки 151–169

```
152 Операция — """
    Set expected log errors based on the test functions list provided.
    The functions need to have been tag with @add_expected_log_error
    """
156 Записывает в expected значение {}
158 Цикл — for test in tests
159   Если not hasattr(test, '_expected_log_error')
160     Переходит к следующей итерации — continue
162   Цикл — for pattern, count in test._expected_log_error.items()
163     Если pattern not in expected
164       Записывает в expected[pattern] значение 0
166     Обновляет expected[pattern] операцией += с count
168 Цикл — for pattern, count in expected.items()
169   Вызывает unreal.AutomationLibrary.add_expected_log_error(pattern, count)
```

<a id="sym-2112377"></a>

## __init__

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 176 · function

```
__init__(self, function, args, blocking=True)
```

AST · строки 176–180

```
177 Записывает в self.function значение function
178 Записывает в self.args значение args
179 Записывает в self.function_name значение function.__name__
180 Записывает в self.blocking значение blocking
```

<a id="sym-2112378"></a>

## not_to_raise

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 183 · function

```
not_to_raise(self)
```

AST · строки 183–186

```
184 Записывает в self.blocking значение False
186 Возвращает self
```

<a id="sym-2112379"></a>

## to_return_internal

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 188 · function

```
to_return_internal(self, predicate, message)
```

AST · строки 188–202

```
189 Записывает в result значение self.function(*self.args)
191 Если not predicate(result)
192   Записывает в message значение 'Expected call to %s to return %s' % (str(self.function_name), message(result))
194   Если self.blocking
195     Выбрасывает исключение — raise TestFailedException(message)
197   Вызывает log_error('%s - Exception: %r' % (self.function_name, message))
198   Вызывает log_stack_as_error()
200   Вызывает log_error(message)
202 Возвращает result
```

<a id="sym-2112380"></a>

## not_to_return_internal

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 204 · function

```
not_to_return_internal(self, predicate, message)
```

AST · строки 204–218

```
205 Записывает в result значение self.function(*self.args)
207 Если not predicate(result)
208   Записывает в message значение 'Expected call to %s not to return %s' % (str(self.function_name), message(result))
210   Если self.blocking
211     Выбрасывает исключение — raise TestFailedException(message)
213   Вызывает log_error('%s - Exception: %r' % (self.function_name, message))
214   Вызывает log_stack_as_error()
216   Вызывает log_error(message)
218 Возвращает result
```

<a id="sym-2112381"></a>

## to_return

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 220 · function

```
to_return(self, expected_result)
```

AST · строки 220–224

```
221 Операция — """
    Test if self.function return ::expected_result::
    """
224 Возвращает self.to_return_internal(lambda result: result == expected_result, lambda result: '%s. (Actual: %s)' % (expected_result, result))
```

<a id="sym-2112382"></a>

## not_to_return

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 226 · function

```
not_to_return(self, expected_result)
```

AST · строки 226–230

```
227 Операция — """
    Test if self.function does not return ::expected_result::
    """
230 Возвращает self.not_to_return_internal(lambda result: result != expected_result, lambda result: '%s. (Actual: %s)' % (expected_result, result))
```

<a id="sym-2112383"></a>

## to_be

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 232 · function

```
to_be(self, expected_result)
```

AST · строки 232–236

```
233 Операция — """
    Alias for self.to_return
    """
236 Возвращает self.to_return(expected_result)
```

<a id="sym-2112384"></a>

## not_to_be

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 238 · function

```
not_to_be(self, expected_result)
```

AST · строки 238–242

```
239 Операция — """
    Alias for self.not_to_return
    """
242 Возвращает self.not_to_return(expected_result)
```

<a id="sym-2112385"></a>

## to_be_close_to

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 244 · function

```
to_be_close_to(self, expected_result, rel_tol=1e-9, abs_tol=1e-4)
```

AST · строки 244–252

```
245 Операция — """
    Test if self.function returned value is close to ::expected_result::
    """
248 Операция — import math
249 Возвращает self.to_return_internal( lambda result: math.isclose(result, expected_result, rel_tol=rel_tol, abs_tol=abs_tol), lambda result: 'close to %s. (Actual: %s)' % (expected_result, result) )
```

<a id="sym-2112386"></a>

## to_have_length

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 254 · function

```
to_have_length(self, expected_length)
```

AST · строки 254–258

```
255 Операция — """
    Test if self.function returned object has a length of ::expected_length::
    """
258 Возвращает self.to_return_internal(lambda result: len(result) == expected_length, lambda result: 'an array of length %s. (Actual: %s)' % (expected_length, len(result)))
```

<a id="sym-2112387"></a>

## not_to_have_length

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 260 · function

```
not_to_have_length(self, expected_length)
```

AST · строки 260–264

```
261 Операция — """
    Test if self.function returned object does not have a length of ::expected_length::
    """
264 Возвращает self.not_to_return_internal(lambda result: len(result) != expected_length, lambda result: 'an array of length %s. (Actual: %s)' % (expected_length, len(result)))
```

<a id="sym-2112388"></a>

## to_be_greater_than

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 266 · function

```
to_be_greater_than(self, expected_result)
```

AST · строки 266–270

```
267 Операция — """
    Test if self.function returned object is greater than ::expected_length::
    """
270 Возвращает self.to_return_internal(lambda result: result > expected_result, lambda result: 'greater than %s. (Actual: %s)' % (expected_result, result))
```

<a id="sym-2112389"></a>

## to_be_lower_than

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 272 · function

```
to_be_lower_than(self, expected_result)
```

AST · строки 272–276

```
273 Операция — """
    Test if self.function returned object is lower than ::expected_length::
    """
276 Возвращает self.to_return_internal(lambda result: result < expected_result, lambda result: 'lower than %s. (Actual: %s)' % (expected_result, result))
```

<a id="sym-2112390"></a>

## to_contain

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 278 · function

```
to_contain(self, object)
```

AST · строки 278–282

```
279 Операция — """
    Test if self.function returned object contains ::object::
    """
282 Возвращает self.to_return_internal(lambda resulting_list: object in resulting_list, lambda result: 'an array containing the object passed as parameter')
```

<a id="sym-2112391"></a>

## not_to_contain

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 284 · function

```
not_to_contain(self, object)
```

AST · строки 284–288

```
285 Операция — """
    Test if self.function returned object does not contain ::object::
    """
288 Возвращает self.not_to_return_internal(lambda resulting_list: object not in resulting_list, lambda result: 'an array not containing the object passed as parameter')
```

<a id="sym-2112392"></a>

## to_be_in

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 290 · function

```
to_be_in(self, array)
```

AST · строки 290–294

```
291 Операция — """
    Alias for self.to_contain
    """
294 Возвращает self.to_return_internal(lambda result: result in array, lambda result: 'an object contained in the array passed as an argument')
```

<a id="sym-2112393"></a>

## not_to_be_in

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 296 · function

```
not_to_be_in(self, array)
```

AST · строки 296–300

```
297 Операция — """
    Alias for self.not_to_contain
    """
300 Возвращает self.not_to_return_internal(lambda result: result not in array, lambda result: 'an object not contained in the array passed as an argument')
```

<a id="sym-2112394"></a>

## to_exist

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 302 · function

```
to_exist(self)
```

AST · строки 302–306

```
303 Операция — """
    Test if self.function returned object is not None
    """
306 Возвращает self.not_to_return(None)
```

<a id="sym-2112395"></a>

## not_to_exist

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 308 · function

```
not_to_exist(self)
```

AST · строки 308–312

```
309 Операция — """
    Test if self.function returned object is None
    """
312 Возвращает self.to_return(None)
```

<a id="sym-2112396"></a>

## __init__

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 319 · function

```
__init__(self, value, function_name, blocking=True)
```

AST · строки 319–322

```
320 Записывает в self.value значение value
321 Записывает в self.function_name значение function_name
322 Записывает в self.blocking значение blocking
```

<a id="sym-2112397"></a>

## to_return_internal

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 324 · function

```
to_return_internal(self, predicate, message)
```

AST · строки 324–336

```
325 Если not predicate(self.value)
326   Записывает в message значение 'Expected expression to be %s' % (message(self.value))
328   Если self.blocking
329     Выбрасывает исключение — raise TestFailedException(message)
331   Вызывает log_error('%s - Exception: %r' % (self.function_name, message))
332   Вызывает log_stack_as_error()
334   Вызывает log_error(message)
336 Возвращает self.value
```

<a id="sym-2112398"></a>

## not_to_return_internal

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 338 · function

```
not_to_return_internal(self, predicate, message)
```

AST · строки 338–350

```
339 Если not predicate(self.value)
340   Записывает в message значение 'Expected expression not to be %s' % (message(self.value))
342   Если self.blocking
343     Выбрасывает исключение — raise TestFailedException(message)
345   Вызывает log_error('%s - Exception: %r' % (self.function_name, message))
346   Вызывает log_stack_as_error()
348   Вызывает log_error(message)
350 Возвращает self.value
```

<a id="sym-2112399"></a>

## expect

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 360 · function

```
expect(expression, *args)
```

AST · строки 360–367

```
361 Операция — """
    Return an Expectation object if ::expression:: is a callable, otherwise a ValueExpectation object
    """
364 Если callable(expression)
365   Возвращает Expectation(expression, args)
366 Иначе
367   Возвращает ValueExpectation(expression, inspect.stack()[1][3])
```

<a id="sym-2112400"></a>

## expect_true

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 370 · function

```
expect_true(expression, *args)
```

AST · строки 370–377

```
371 Операция — """
    Raise a TestFailedException if ::expression:: does not return True
    """
374 Если callable(expression)
375   Возвращает Expectation(expression, args).to_return(True)
376 Иначе
377   Возвращает ValueExpectation(expression, inspect.stack()[1][3]).to_return(True)
```

<a id="sym-2112401"></a>

## expect_false

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 380 · function

```
expect_false(expression, *args)
```

AST · строки 380–387

```
381 Операция — """
    Raise a TestFailedException if ::expression:: does not return False
    """
384 Если callable(expression)
385   Возвращает Expectation(expression, args).to_return(False)
386 Иначе
387   Возвращает ValueExpectation(expression, inspect.stack()[1][3]).to_return(False)
```

<a id="sym-2112402"></a>

## unique_path

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 390 · function

```
unique_path(path)
```

AST · строки 390–397

```
391 Операция — """
    Generate a unique path by appending uuid.uuid4().hex to the path
    """
394 Цикл с условием — while path[-1] == '/' or path[-1] == '\\'
395   Записывает в path значение path[:-1]
397 Возвращает path + '_' + uuid.uuid4().hex
```

<a id="sym-2112403"></a>

## try_remove_file

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 400 · function

```
try_remove_file(file_path, tries=3)
```

AST · строки 400–418

```
401 Операция — """
    Try to remove file_path X amount of time before giving up.
    """
404 Цикл — for n in range(tries)
405   Защищённый блок — try
406     Вызывает os.remove(file_path)
408     Обработчик исключения — except
409       Записывает в attempt_num значение n + 1
410       Если attempt_num == tries
411         Выбрасывает исключение — raise
413       Иначе
414         Вызывает log("Failed to remove '%s' (attempt #%s)"%(file_path, attempt_num))
415         Вызывает time.sleep(2)
417   else
418     Выходит из ближайшего цикла или switch — break
```

<a id="sym-2112404"></a>

## remove_dir_sync

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 420 · function

```
remove_dir_sync(dir_path)
```

AST · строки 420–445

```
421 Операция — """
    Remove the content of a directory. It does not remove sub-folder. All error are ignored.
    """
424 Если not os.path.exists(dir_path)
425   Завершает вызов без значения
427 Записывает в all_list значение os.listdir(dir_path)
429 Записывает в folders значение [os.path.join(dir_path, f) for f in all_list if os.path.isdir(os.path.join(dir_path, f))]
430 Цикл — for folder in folders
431   Вызывает remove_dir_sync(folder)
433 Записывает в files значение [os.path.join(dir_path, f) for f in all_list if os.path.isfile(os.path.join(dir_path, f))]
434 Цикл — for file in files
435   Защищённый блок — try
436     Вызывает os.remove(file)
438     Обработчик исключения — except
439       Операция — pass
441 Защищённый блок — try
442   Вызывает os.rmdir(dir_path)
444   Обработчик исключения — except
445     Операция — pass
```

<a id="sym-2112405"></a>

## add_expected_log_error

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 447 · function

```
add_expected_log_error(pattern, count=1)
```

AST · строки 447–463

```
448 Операция — """
    Decorator factory. Returns a decorator that tags a test function with expected log error
    To be used in conjonction with @TestRunner.add_test
    """
452 Вложенное определение — def _tag(func):
463 Возвращает _tag
```

<a id="sym-2112406"></a>

## add_expected_log_error::_tag

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 452 · function

```
add_expected_log_error::_tag(func)
```

AST · строки 452–461

```
453 Если not hasattr(func, '_expected_log_error')
454   Записывает в func._expected_log_error значение {}
456 Если pattern not in func._expected_log_error
457   Записывает в func._expected_log_error[pattern] значение 0
459 Обновляет func._expected_log_error[pattern] операцией += с count
461 Возвращает func
```

<a id="sym-2112407"></a>

## log_stack_as_error

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 465 · function

```
log_stack_as_error()
```

AST · строки 465–470

```
466 Записывает в stack_list значение traceback.extract_stack()[5:-3]
467 Вызывает log_error('Traceback (most recent call last):')
468 Цикл — for frame in traceback.format_list(stack_list)
469   Цикл — for line in frame.splitlines()
470     Вызывает log_error('   '+line.rstrip())
```

<a id="sym-2112408"></a>

## test_on_platforms

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 484 · function

```
test_on_platforms(*platforms)
```

AST · строки 484–498

```
485 Операция — """
    Decorator factory. Returns a decorator that tags function with target platforms.
    To be used in conjonction with @TestRunner.add_test
    """
489 Вложенное определение — def _tag(func):
498 Возвращает _tag
```

<a id="sym-2112409"></a>

## test_on_platforms::_tag

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 489 · function

```
test_on_platforms::_tag(func)
```

AST · строки 489–496

```
490 Если hasattr(func, '_platforms')
491   Вызывает func._platforms.update(platforms)
493 Иначе
494   Записывает в func._platforms значение set(platforms)
496 Возвращает func
```

<a id="sym-2112410"></a>

## test_on_mac

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 500 · function

```
test_on_mac(func)
```

AST · строки 500–504

```
501 Операция — """
    Decorator. Tags test function with Mac platform.
    """
504 Возвращает test_on_platforms(Platform.MAC)(func)
```

<a id="sym-2112411"></a>

## test_on_win

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 506 · function

```
test_on_win(func)
```

AST · строки 506–510

```
507 Операция — """
    Decorator. Tags test function with Windows platform.
    """
510 Возвращает test_on_platforms(Platform.WIN)(func)
```

<a id="sym-2112412"></a>

## test_on_linux

Plugins/Tests/PythonAutomationTest/Content/Python/automation_test/unittest_utilities.py, строка 512 · function

```
test_on_linux(func)
```

AST · строки 512–516

```
513 Операция — """
    Decorator. Tags test function with Linux platform.
    """
516 Возвращает test_on_platforms(Platform.LINUX)(func)
```

<a id="sym-2112413"></a>

## __new__

Plugins/Tests/PythonAutomationTest/Content/Python/unreal_pythonautomationtest.py, строка 25 · function

```
__new__(cls)
```

AST · строки 25–35

```
27 Если cls._singleton_instance is None
28   Записывает в cls._singleton_instance значение super(AutomationScheduler, cls).__new__(cls)
29   Записывает в instance значение cls._singleton_instance
31   Записывает в instance.schedule значение _deque()
32   Записывает в instance._delegate_handle значение _unreal_slate.register_slate_post_tick_callback(instance._callback)
33   Вызывает PyAutomationTest.set_is_running_py_latent_command(True)
35 Возвращает cls._singleton_instance
```

<a id="sym-2112414"></a>

## _callback

Plugins/Tests/PythonAutomationTest/Content/Python/unreal_pythonautomationtest.py, строка 37 · function

```
_callback(self, _)
```

AST · строки 37–88

```
38 Операция — """Main loop"""
41 Если not self._lock.acquire(False)
42   Завершает вызов без значения
44 Если self._current is None
45   Если self.schedule
47     Записывает в self._current значение self.schedule.popleft()
49   Иначе
51     Вызывает _unreal_slate.unregister_slate_post_tick_callback(self._delegate_handle)
52     Если self._singleton_instance is self
53       Вызывает self._shutdown()
55     Вызывает self._lock.release()
56     Завершает вызов без значения
58 Защищённый блок — try
59   Записывает в is_callable значение isinstance(self._current, _Callable)
60   Если is_callable
62     Записывает в task значение self._current()
63     Записывает в self._current значение None
65   Иначе
67     Записывает в task значение next(self._current)
69   Если task is not None and (isinstance(task, _Iterable) or isinstance(task, _Callable))
72     Если not is_callable
74       Вызывает self.schedule.appendleft(self._current)
76     Записывает в self._current значение task
78   Обработчик исключения — except StopIteration: # Normal iteration closure
80     Записывает в self._current значение None
82   Обработчик исключения — except: # An error was raised, avoid re-executing it and go to next schedule if any
84     Записывает в self._current значение None
85     Выбрасывает исключение — raise
87 finally
88   Вызывает self._lock.release()
```

<a id="sym-2112415"></a>

## _shutdown

Plugins/Tests/PythonAutomationTest/Content/Python/unreal_pythonautomationtest.py, строка 91 · function

```
_shutdown(cls)
```

AST · строки 91–95

```
93 Записывает в cls._singleton_instance значение None
95 Вызывает PyAutomationTest.set_is_running_py_latent_command(False)
```

<a id="sym-2112416"></a>

## add_latent_command

Plugins/Tests/PythonAutomationTest/Content/Python/unreal_pythonautomationtest.py, строка 98 · function

```
add_latent_command(cls, task)
```

AST · строки 98–110

```
99 Операция — """
    Add a function or a generator to the AutomationScheduler schedule.
    Can be used as a decorator to add a function.
    Note that order sequence is important here. Registered first is run first.

    ie:
        @unreal.AutomationScheduler.add_latent_command
        def setup_level():
            pass
    """
109 Вызывает cls().schedule.append(task)
110 Возвращает task
```

<a id="sym-2112417"></a>

## set_latent_command_timeout

Plugins/Tests/PythonAutomationTest/Content/Python/unreal_pythonautomationtest.py, строка 113 · function

```
set_latent_command_timeout(cls, seconds)
```

AST · строки 113–115

```
114 Операция — """Set the Python Automation Test latent command timeout in second"""
115 Вызывает PyAutomationTest.set_py_latent_command_timeout(seconds)
```

<a id="sym-2112418"></a>

## cleanup

Plugins/Tests/PythonAutomationTest/Content/Python/unreal_pythonautomationtest.py, строка 118 · function

```
cleanup(cls)
```

AST · строки 118–124

```
119 Операция — """Force a shutdown of the singleton instance if any is running"""
120 Записывает в instance значение cls._singleton_instance
121 Если instance is not None
122   Вызывает instance.schedule.clear()
123   Записывает в instance._current значение None
124   Записывает в cls._singleton_instance значение None
```

<a id="sym-2112419"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/distributions/normal.py, строка 6 · function

```
__init__(self, *event_shape: int, device=None, dtype=None, validate_args=True)
```

AST · строки 6–14

```
7 Записывает в loc значение torch.tensor(0., device=device, dtype=dtype).repeat(event_shape)
8 Записывает в scale значение torch.tensor(1., device=device, dtype=dtype).repeat(event_shape)
10 Вызывает super().__init__( Normal(loc, scale, validate_args=validate_args), len(event_shape), validate_args=validate_args )
```

<a id="sym-2112420"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/distributions/transformed.py, строка 14 · function

```
__init__(self, base_distribution: Distribution, transform: InvertibleModule)
```

AST · строки 14–20

```
17 Записывает в event_shape значение output_dims_compatible(transform)
18 Вызывает super().__init__(torch.Size(), event_shape)
19 Записывает в self.base_distribution значение base_distribution
20 Записывает в self.transform значение transform
```

<a id="sym-2112421"></a>

## sample

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/distributions/transformed.py, строка 23 · function

```
torch.Tensor sample(self, sample_shape: torch.Size = torch.Size(), conditions: List[torch.Tensor] = None)
```

AST · строки 23–42

```
24 Записывает в base_samples значение self.base_distribution.sample(sample_shape)
28 Записывает в tuple_convert значение ( not hasattr(self.transform, "force_tuple_output") or self.transform.force_tuple_output )
32 Если tuple_convert
33   Записывает в base_samples значение (base_samples,)
35 Записывает в kwargs значение dict()
36 Если conditions is not None
37   Записывает в kwargs["c"] значение conditions
38 Записывает в samples, _ значение self.transform(base_samples, jac=False, **kwargs)
40 Если tuple_convert
41   Записывает в samples значение samples[0]
42 Возвращает samples
```

<a id="sym-2112422"></a>

## rsample

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/distributions/transformed.py, строка 44 · function

```
torch.Tensor rsample(self, sample_shape: torch.Size = torch.Size(), conditions: List[torch.Tensor] = None)
```

AST · строки 44–65

```
45 Защищённый блок — try
46   Записывает в base_samples значение self.base_distribution.rsample(sample_shape)
47   Обработчик исключения — except NotImplementedError
48     Записывает в base_samples значение self.base_distribution.sample(sample_shape)
51 Записывает в tuple_convert значение ( not hasattr(self.transform, "force_tuple_output") or self.transform.force_tuple_output )
55 Если tuple_convert
56   Записывает в base_samples значение (base_samples,)
58 Записывает в kwargs значение dict()
59 Если conditions is not None
60   Записывает в kwargs["c"] значение conditions
61 Записывает в samples, _ значение self.transform(base_samples, jac=False, **kwargs)
63 Если tuple_convert
64   Записывает в samples значение samples[0]
65 Возвращает samples
```

<a id="sym-2112423"></a>

## log_prob

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/distributions/transformed.py, строка 67 · function

```
log_prob(self, value: torch.Tensor, conditions: List[torch.Tensor] = None)
```

AST · строки 67–87

```
75 Записывает в tuple_convert значение ( not hasattr(self.transform, "force_tuple_output") or self.transform.force_tuple_output )
79 Если tuple_convert
80   Записывает в value значение (value,)
81 Записывает в kwargs значение dict()
82 Если conditions is not None
83   Записывает в kwargs["c"] значение conditions
84 Записывает в latent, log_abs_det значение self.transform(value, **kwargs, jac=False, rev=True)
85 Если tuple_convert
86   Записывает в latent значение latent[0]
87 Возвращает self.base_distribution.log_prob(latent) + log_abs_det
```

<a id="sym-2112424"></a>

## force_to

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/distributions/transformed.py, строка 89 · function

```
force_to(self, *args, **kwargs)
```

AST · строки 89–91

```
90 Вызывает force_to(self.base_distribution, *args, **kwargs)
91 Записывает в self.transform значение self.transform.to(*args, **kwargs)
```

<a id="sym-2112425"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/distributions/transformed.py, строка 95 · function

```
__init__(self, base_distribution: Distribution, transform: InvertibleModule)
```

AST · строки 95–97

```
97 Вызывает super().__init__(base_distribution, Inverse(transform))
```

<a id="sym-2112426"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/graph_inn.py, строка 25 · function

```
__init__(self, node_list: Iterable[AbstractNode], force_tuple_output=False, verbose=False)
```

AST · строки 25–73

```
27 Записывает в in_nodes значение [node for node in node_list if isinstance(node, InputNode)]
28 Записывает в out_nodes значение [node for node in node_list if isinstance(node, OutputNode)]
29 Записывает в condition_nodes значение [node for node in node_list if isinstance(node, ConditionNode)]
30 Записывает в ff_nodes значение [node for node in node_list if isinstance(node, FeedForwardNode)]
33 Цикл — for node in node_list
34   Цикл — for in_node, idx in node.inputs
35     Если in_node not in node_list
36       Выбрасывает исключение — raise ValueError(f"{node} gets input from {in_node}, " f"but the latter is not in the node_list " f"passed to GraphINN.")
39   Цикл — for out_node, idx in node.outputs
40     Если out_node not in node_list
41       Выбрасывает исключение — raise ValueError(f"{out_node} gets input from {node}, " f"but it's not in the node_list " f"passed to GraphINN.")
44   Цикл — for cond_node, idx in node.conditions
45     Если cond_node not in node_list
46       Выбрасывает исключение — raise ValueError(f"{node} is conditioned on {cond_node}, " f"but the latter not in the node_list " f"passed to GraphINN.")
51 Записывает в global_in_shapes значение [node.output_dims[0] for node in in_nodes]
52 Записывает в global_out_shapes значение [node.input_dims[0] for node in out_nodes]
53 Записывает в global_cond_shapes значение [node.output_dims[0] for node in condition_nodes]
56 Вызывает super().__init__(global_in_shapes, global_cond_shapes)
57 Записывает в self.node_list_fwd значение topological_order(node_list, in_nodes, out_nodes, rev=False)
58 Записывает в self.node_list_rev значение topological_order(node_list, in_nodes, out_nodes, rev=True)
62 Записывает в self.in_nodes значение in_nodes
63 Записывает в self.condition_nodes значение condition_nodes
64 Записывает в self.out_nodes значение out_nodes
65 Записывает в self.ff_nodes значение ff_nodes
67 Записывает в self.global_out_shapes значение global_out_shapes
68 Записывает в self.force_tuple_output значение force_tuple_output
69 Записывает в self.module_list значение nn.ModuleList([n.module for n in self.node_list_fwd if n.module is not None])
72 Если verbose
73   Вызывает print(self)
```

<a id="sym-2112427"></a>

## node_list

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/graph_inn.py, строка 76 · function

```
node_list(self)
```

AST · строки 76–77

```
77 Возвращает self.node_list_fwd
```

<a id="sym-2112428"></a>

## output_dims

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/graph_inn.py, строка 79 · function

```
List[Tuple[int]] output_dims(self, input_dims: List[Tuple[int]])
```

AST · строки 79–84

```
80 Если len(self.global_out_shapes) == 1 and not self.force_tuple_output
81   Выбрасывает исключение — raise ValueError("You can only call output_dims on a " "GraphINN with more than one output " "or when setting force_tuple_output=True.")
84 Возвращает self.global_out_shapes
```

<a id="sym-2112429"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/graph_inn.py, строка 86 · function

```
Tuple[Tuple[Tensor],Tensor] forward(self, x_or_z: Union[Tensor, Iterable[Tensor]], c: Iterable[Tensor] = None, rev: bool = False, jac: bool = True, intermediate_outputs: bool = False, x: None = None)
```

AST · строки 86–165

```
90 Операция — """
    Forward or backward computation of the whole net.
    """
93 Если x is not None
94   Записывает в x_or_z значение x
95   Вызывает warnings.warn("You called GraphINN(x=...). x is now called x_or_z, " "please pass input as positional argument.")
98 Если torch.is_tensor(x_or_z)
99   Записывает в x_or_z значение x_or_z,
100 Если torch.is_tensor(c)
101   Записывает в c значение c,
103 Записывает в jacobian значение torch.zeros(x_or_z[0].shape[0]).to(x_or_z[0])
104 Записывает в outs значение {}
105 Записывает в jacobian_dict значение {} if jac else None
108 Записывает в start_nodes значение self.out_nodes if rev else self.in_nodes
109 Если len(x_or_z) != len(start_nodes)
110   Выбрасывает исключение — raise ValueError(f"Got {len(x_or_z)} inputs, but expected " f"{len(start_nodes)}.")
112 Цикл — for tensor, start_node in zip(x_or_z, start_nodes)
113   Записывает в outs[start_node, 0] значение tensor
115 Если c is None
116   Записывает в c значение []
117 Если len(c) != len(self.condition_nodes)
118   Выбрасывает исключение — raise ValueError(f"Got {len(c)} conditions, but expected " f"{len(self.condition_nodes)}.")
120 Цикл — for tensor, condition_node in zip(c, self.condition_nodes)
121   Записывает в outs[condition_node, 0] значение tensor
124 Записывает в node_list значение self.node_list_rev if rev else self.node_list_fwd
125 Цикл — for node in node_list: # Skip input/condition/output nodes, they are handled above
127   Если node in self.in_nodes + self.out_nodes + self.condition_nodes
128     Переходит к следующей итерации — continue
131   Записывает в mod_in значение []
132   Записывает в mod_c значение []
133   Цикл — for prev_node, channel in (node.outputs if rev else node.inputs)
134     Вызывает mod_in.append(outs[prev_node, channel])
135   Цикл — for cond_node, channel in (node.rev_conditions() if rev else node.conditions)
136     Вызывает mod_c.append(outs[cond_node, channel])
137   Записывает в mod_in значение tuple(mod_in)
138   Записывает в mod_c значение tuple(mod_c)
140   Защищённый блок — try: # Execute node
142     Записывает в out, mod_jac значение node.forward(x_or_z=mod_in, c=mod_c, rev=rev, jac=jac)
143     Если jac and mod_jac is not None
144       Записывает в jacobian значение jacobian + mod_jac
145       Записывает в jacobian_dict[node] значение mod_jac
146     Обработчик исключения — except Exception as e
147       Выбрасывает исключение — raise RuntimeError(f"{node} encountered an error.") from e
149   Цикл — for out_idx, out_value in enumerate(out)
150     Записывает в outs[node, out_idx] значение out_value
152 Цикл — for out_node in (self.in_nodes if rev else self.out_nodes): # This copies the one input of the out node
154   Записывает в outs[out_node, 0] значение outs[(out_node.outputs if rev else out_node.inputs)[0]]
157 Если intermediate_outputs
158   Возвращает outs, jacobian_dict
159 Иначе
160   Записывает в out_list значение [outs[out_node, 0] for out_node in (self.in_nodes if rev else self.out_nodes)]
162   Если len(out_list) == 1 and not self.force_tuple_output
163     Возвращает out_list[0], jacobian
164   Иначе
165     Возвращает tuple(out_list), jacobian
```

<a id="sym-2112430"></a>

## log_jacobian_numerical

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/graph_inn.py, строка 167 · function

```
log_jacobian_numerical(self, x, c=None, rev=False, h=1e-04)
```

AST · строки 167–205

```
168 Операция — """
    Approximate log Jacobian determinant via finite differences.
    """
171 Если isinstance(x, (list, tuple))
172   Записывает в batch_size значение x[0].shape[0]
173   Записывает в ndim_x_separate значение [np.prod(x_i.shape[1:]) for x_i in x]
174   Записывает в ndim_x_total значение sum(ndim_x_separate)
175   Записывает в x_flat значение torch.cat([x_i.view(batch_size, -1) for x_i in x], dim=1)
176 Иначе
177   Записывает в batch_size значение x.shape[0]
178   Записывает в ndim_x_total значение np.prod(x.shape[1:])
179   Записывает в x_flat значение x.reshape(batch_size, -1)
181 Записывает в J_num значение torch.zeros(batch_size, ndim_x_total, ndim_x_total)
182 Цикл — for i in range(ndim_x_total)
183   Записывает в offset значение x[0].new_zeros(batch_size, ndim_x_total)
184   Записывает в offset[:, i] значение h
185   Если isinstance(x, (list, tuple))
186     Записывает в x_upper значение torch.split(x_flat + offset, ndim_x_separate, dim=1)
187     Записывает в x_upper значение [x_upper[i].view(*x[i].shape) for i in range(len(x))]
188     Записывает в x_lower значение torch.split(x_flat - offset, ndim_x_separate, dim=1)
189     Записывает в x_lower значение [x_lower[i].view(*x[i].shape) for i in range(len(x))]
190   Иначе
191     Записывает в x_upper значение (x_flat + offset).view(*x.shape)
192     Записывает в x_lower значение (x_flat - offset).view(*x.shape)
193   Записывает в y_upper, _ значение self.forward(x_upper, c=c, rev=rev, jac=False)
194   Записывает в y_lower, _ значение self.forward(x_lower, c=c, rev=rev, jac=False)
195   Если isinstance(y_upper, (list, tuple))
196     Записывает в y_upper значение torch.cat( [y_i.view(batch_size, -1) for y_i in y_upper], dim=1)
198     Записывает в y_lower значение torch.cat( [y_i.view(batch_size, -1) for y_i in y_lower], dim=1)
200   Записывает в J_num[:, :, i] значение (y_upper - y_lower).view(batch_size, -1) / (2 * h)
201 Записывает в logdet_num значение x[0].new_zeros(batch_size)
202 Цикл — for i in range(batch_size)
203   Записывает в logdet_num[i] значение torch.slogdet(J_num[i])[1]
205 Возвращает logdet_num
```

<a id="sym-2112431"></a>

## get_node_by_name

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/graph_inn.py, строка 207 · function

```
Optional[Node] get_node_by_name(self, name)
```

AST · строки 207–214

```
208 Операция — """
    Return the first node in the graph with the provided name.
    """
211 Цикл — for node in self.node_list
212   Если node.name == name
213     Возвращает node
214 Возвращает None
```

<a id="sym-2112432"></a>

## get_module_by_name

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/graph_inn.py, строка 216 · function

```
Optional[nn.Module] get_module_by_name(self, name)
```

AST · строки 216–224

```
217 Операция — """
    Return module of the first node in the graph with the provided name.
    """
220 Записывает в node значение self.get_node_by_name(name)
221 Защищённый блок — try
222   Возвращает node.module
223   Обработчик исключения — except AttributeError
224     Возвращает None
```

<a id="sym-2112433"></a>

## topological_order

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/graph_inn.py, строка 227 · function

```
List[AbstractNode] topological_order(all_nodes: List[AbstractNode], in_nodes: List[InputNode], out_nodes: List[OutputNode], rev: bool)
```

AST · строки 227–287

```
229 Операция — """
    Computes the topological order of nodes.

    Parameters:
        all_nodes: All nodes in the computation graph.
        in_nodes: Input nodes (must also be present in `all_nodes`)
        out_nodes: Output nodes (must also be present in `all_nodes`)
        rev: Forward or backward topological order (differs because of conditioning)

    Returns:
        A sorted list of nodes, where the inputs to some node in the list
        are available when all previous nodes in the list have been executed.
    """
243 Если not rev
244   Записывает в edges_out_to_in значение { node_b: {node_a for node_a, out_idx in node_b.inputs + node_b.conditions} for node_b in all_nodes }
248   Записывает в start_nodes значение in_nodes
249   Записывает в end_nodes значение out_nodes
250 Иначе
251   Записывает в edges_out_to_in значение { node_b: {node_a for node_a, out_idx in node_b.outputs + node_b.rev_conditions()} for node_b in all_nodes }
255   Записывает в start_nodes значение out_nodes
256   Записывает в end_nodes значение in_nodes
258 Записывает в edges_in_to_out значение defaultdict(set)
259 Цикл — for node_out, node_ins in edges_out_to_in.items()
260   Цикл — for node_in in node_ins
261     Вызывает edges_in_to_out[node_in].add(node_out)
264 Записывает в sorted_nodes значение []
265 Записывает в no_pending_edges значение deque(end_nodes)
267 Цикл с условием — while len(no_pending_edges) > 0
268   Записывает в node значение no_pending_edges.popleft()
269   Вызывает sorted_nodes.append(node)
270   Цикл — for in_node in list(edges_out_to_in[node]): # Mark edge as handled
272     Вызывает edges_out_to_in[node].remove(in_node)
273     Вызывает edges_in_to_out[in_node].remove(node)
276     Если len(edges_in_to_out[in_node]) == 0
277       Вызывает no_pending_edges.append(in_node)
279 Цикл — for in_node in start_nodes
280   Если in_node not in sorted_nodes
281     Выбрасывает исключение — raise ValueError(f"Error in graph: {in_node} is not connected " f"to any {'out' if not rev else 'in'}put.")
284 Если sum(map(len, edges_in_to_out.values())) == 0
285   Возвращает sorted_nodes[::-1]
286 Иначе
287   Выбрасывает исключение — raise ValueError("Graph is cyclic.")
```

<a id="sym-2112434"></a>

## parse_flexible_inputs

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/nodes.py, строка 19 · function

```
ConnectionList parse_flexible_inputs(inputs: FlexibleInputs)
```

AST · строки 19–47

```
20 Операция — """
    Converts specified inputs to a node to a canonical format.
    Inputs can be specified in three forms:

    - a single node, then this nodes first output is taken as input
    - a single tuple (node, idx), specifying output idx of node
    - a list of tuples [(node, idx)], each specifying output idx of node

    All such formats are converted to the last format.
    """
30 Если isinstance(inputs, (list, tuple))
31   Если len(inputs) == 0
32     Возвращает inputs
33   Если len(inputs) == 2 and isinstance(inputs[1], int)
34     Возвращает [inputs]
35   Записывает в parsed_inputs значение []
36   Цикл — for inp in inputs
37     Если isinstance(inp, AbstractNode)
38       Записывает в inp значение inp.out0
39     Иначе, если not (isinstance(inp[0], AbstractNode) and isinstance(inp[1], int))
40       Выбрасывает исключение — raise ValueError(f"Cannot parse {inp}")
41     Вызывает parsed_inputs.append(inp)
42   Возвращает parsed_inputs
43 Иначе
44   Если not isinstance(inputs, AbstractNode)
45     Выбрасывает исключение — raise TypeError(f"Received object of invalid type " f"{type(inputs)} as input.")
47   Возвращает [(inputs, 0), ]
```

<a id="sym-2112435"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/nodes.py, строка 51 · function

```
__init__(self, inputs: FlexibleInputs, module_type: InvertibleModuleType, module_args: Optional[dict] = None, conditions=None, name=None)
```

AST · строки 51–85

```
53 Если conditions is None
54   Записывает в conditions значение []
56 Если name
57   Записывает в self.name значение name
58 Иначе
59   Записывает в self.name значение hex(id(self))[-6:]
60 Записывает в self.inputs значение parse_flexible_inputs(inputs)
61 Если conditions is not None
62   Записывает в self.conditions значение parse_flexible_inputs(conditions)
64 Записывает в self.module_type значение module_type
65 Записывает в self.module_args значение module_args
67 Записывает в input_shapes значение [input_node.output_dims[node_out_idx] for input_node, node_out_idx in self.inputs]
69 Записывает в condition_shapes значение [cond_node.output_dims[cond_node_out_idx] for cond_node, cond_node_out_idx in self.conditions]
72 Записывает в self.input_dims значение input_shapes
73 Записывает в self.condition_dims значение condition_shapes
74 Записывает в self.module, self.output_dims значение self.build_module(condition_shapes, input_shapes)
75 Обновляет self.outputs операцией : List[Optional[Connection]] = с [None] * len(self.output_dims)
80 Цикл — for in_idx, (in_node, out_idx) in enumerate(self.inputs)
81   Вызывает in_node.consume_output(out_idx, self, in_idx)
84 Цикл — for i in range(len(self.output_dims))
85   Записывает в self.__dict__[f"out{i}"] значение self, i
```

<a id="sym-2112436"></a>

## rev_input

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/nodes.py, строка 87 · function

```
rev_input(self, out_idx)
```

AST · строки 87–91

```
88 Операция — """
    Compute which value should be read in reverse mode.
    """
91 Выбрасывает исключение — raise NotImplementedError
```

<a id="sym-2112437"></a>

## rev_conditions

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/nodes.py, строка 93 · function

```
rev_conditions(self)
```

AST · строки 93–103

```
94 Операция — """
    Compute the conditioning for reverse mode -- they move from the
    forward output node of the conditioning node to the reverse output
    this output is fed to.
    """
99 Возвращает [ cond_node.rev_input(out_idx) for cond_node, out_idx in self.conditions ]
```

<a id="sym-2112438"></a>

## build_module

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/nodes.py, строка 105 · function

```
build_module(self, condition_shapes: List[Tuple[int]], input_shapes: List[Tuple[int]])
```

AST · строки 105–109

```
106 Операция — """
    Instantiates the module and determines the output dimension.
    """
109 Выбрасывает исключение — raise NotImplementedError
```

<a id="sym-2112439"></a>

## consume_output

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/nodes.py, строка 111 · function

```
consume_output(self, out_idx: int, by_node: "AbstractNode", in_idx: int)
```

AST · строки 111–114

```
112 Если self.outputs[out_idx] is not None
113   Выбрасывает исключение — raise ValueError(f"Output {out_idx} of node {self} is already consumed.")
114 Записывает в self.outputs[out_idx] значение by_node, in_idx
```

<a id="sym-2112440"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/nodes.py, строка 116 · function

```
Tuple[Tuple[Tensor],Union[Tensor,None]] forward(self, x_or_z: Iterable[Tensor], c: Iterable[Tensor] = None, rev: bool = False, jac: bool = True)
```

AST · строки 116–119

```
119 Выбрасывает исключение — raise NotImplementedError
```

<a id="sym-2112441"></a>

## __str__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/nodes.py, строка 121 · function

```
__str__(self)
```

AST · строки 121–126

```
122 Записывает в module_hint значение (self.module_type.__name__ if self.module_type is not None else "")
124 Записывает в name_hint значение f" {self.name!r}" if self.name is not None else ""
125 Возвращает f"{self.__class__.__name__}{name_hint}: {self.input_dims} -> " \ f"{module_hint} -> {self.output_dims}"
```

<a id="sym-2112442"></a>

## __repr__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/nodes.py, строка 128 · function

```
__repr__(self)
```

AST · строки 128–130

```
129 Записывает в name_hint значение f" {self.name!r}" if self.name is not None else ""
130 Возвращает f"{self.__class__.__name__}{name_hint}"
```

<a id="sym-2112443"></a>

## rev_input

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/nodes.py, строка 142 · function

```
rev_input(self, out_idx)
```

AST · строки 142–144

```
144 Возвращает self.outputs[out_idx]
```

<a id="sym-2112444"></a>

## build_module

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/nodes.py, строка 146 · function

```
Tuple[InvertibleModule,List[Tuple[int]]] build_module(self, condition_shapes: List[Tuple[int]], input_shapes: List[Tuple[int]])
```

AST · строки 146–175

```
148 Операция — """
    Instantiates the module and determines the output dimension by
    calling InvertibleModule#output_dims.
    """
152 Если isinstance(self.module_type, InvertibleModule)
153   Если self.module_args is not None
154     Выбрасывает исключение — raise ValueError( f"You passed an instance of {self.module_type.__class__.__name__}, " f"but also provided argument to its constructor (module_args != None)." )
158   Записывает в module значение self.module_type
159   Записывает в self.module_type значение type(module)
160   Если module.dims_in != input_shapes
161     Выбрасывает исключение — raise ValueError( f"You passed an instance of {self.module_type.__class__.__name__} " f"which expects {self.module.dims_in} input shape, " f"but the input shape to the Node is {input_shapes}." )
166 Иначе
167   Записывает в module_args значение self.module_args
168   Если module_args is None
169     Записывает в module_args значение {}
170   Если len(self.conditions) > 0
171     Записывает в module значение self.module_type(input_shapes, dims_c=condition_shapes, **module_args)
173   Иначе
174     Записывает в module значение self.module_type(input_shapes, **module_args)
175 Возвращает module, module.output_dims(input_shapes)
```

<a id="sym-2112445"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/nodes.py, строка 177 · function

```
Tuple[Tuple[Tensor],Tensor] forward(self, x_or_z: Iterable[Tensor], c: Iterable[Tensor] = None, rev: bool = False, jac: bool = True)
```

AST · строки 177–222

```
180 Если len(self.conditions) > 0
181   Записывает в mod_out значение self.module(x_or_z, c=c, rev=rev, jac=jac)
182 Иначе
183   Записывает в mod_out значение self.module(x_or_z, rev=rev, jac=jac)
185 Если torch.is_tensor(mod_out)
186   Выбрасывает исключение — raise ValueError( f"The node {self}'s module returned a tensor only. This " f"is deprecated without fallback. Please follow the " f"signature of InvertibleOperator#forward in your module " f"if you want to use it in a GraphINN.")
192 Если len(mod_out) != 2
193   Выбрасывает исключение — raise ValueError( f"The node {self}'s module returned a tuple of length " f"{len(mod_out)}, but should return a tuple `z_or_x, jac`.")
197 Записывает в out, mod_jac значение mod_out
199 Если torch.is_tensor(out)
200   Выбрасывает исключение — raise ValueError(f"The node {self}'s module returns a tensor. " f"This is deprecated.")
203 Если len(out) != len(self.inputs if rev else self.outputs)
204   Выбрасывает исключение — raise ValueError( f"The node {self}'s module returned {len(out)} output " f"variables, but should return " f"{len(self.inputs if rev else self.outputs)}.")
209 Если not torch.is_tensor(mod_jac) or mod_jac.shape[0] != out[0].shape[0]
210   Если isinstance(mod_jac, (float, int, torch.Tensor))
211     Записывает в mod_jac значение torch.zeros(out[0].shape[0]).to(out[0].device) \ + mod_jac
213   Иначе, если jac
214     Выбрасывает исключение — raise ValueError( f"The node {self}'s module returned a non-tensor as " f"Jacobian: {mod_jac}")
217   Иначе, если not jac and mod_jac is not None
218     Выбрасывает исключение — raise ValueError( f"The node {self}'s module returned neither None nor a " f"Jacobian: {mod_jac}")
222 Возвращает out, mod_jac
```

<a id="sym-2112446"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/nodes.py, строка 231 · function

```
__init__(self, *dims: int, name=None)
```

AST · строки 231–236

```
232 Если len(dims) == 0
233   Выбрасывает исключение — raise ValueError(f"Input node got empty shape as input.")
235 Записывает в self.dims значение dims
236 Вызывает super().__init__([], None, {}, name=name)
```

<a id="sym-2112447"></a>

## rev_input

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/nodes.py, строка 238 · function

```
rev_input(self, out_idx)
```

AST · строки 238–240

```
240 Возвращает self.outputs[out_idx]
```

<a id="sym-2112448"></a>

## build_module

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/nodes.py, строка 242 · function

```
Tuple[None,List[Tuple[int]]] build_module(self, condition_shapes: List[Tuple[int]], input_shapes: List[Tuple[int]])
```

AST · строки 242–247

```
244 Если len(condition_shapes) > 0
245   Выбрасывает исключение — raise ValueError(f"{self.__class__.__name__} does not accept conditions")
246 Операция — assert len(input_shapes) == 0, "Forbidden by constructor"
247 Возвращает None, [self.dims]
```

<a id="sym-2112449"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/nodes.py, строка 249 · function

```
None forward(self, x_or_z: Iterable[Tensor], c: Iterable[Tensor] = None, rev: bool = False, jac: bool = True)
```

AST · строки 249–251

```
251 Выбрасывает исключение — raise AssertionError(f"{self.__class__.__name__} should never be executed.")
```

<a id="sym-2112450"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/nodes.py, строка 260 · function

```
__init__(self, *dims: int, name=None)
```

AST · строки 260–267

```
261 Если len(dims) == 0
262   Выбрасывает исключение — raise ValueError(f"Input node got empty shape as input.")
264 Записывает в self.dims значение dims
265 Вызывает super().__init__([], None, {}, name=name)
267 Записывает в self.outputs значение []
```

<a id="sym-2112451"></a>

## rev_input

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/nodes.py, строка 269 · function

```
rev_input(self, out_idx)
```

AST · строки 269–271

```
271 Возвращает self, out_idx
```

<a id="sym-2112452"></a>

## consume_output

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/nodes.py, строка 273 · function

```
consume_output(self, out_idx: int, by_node: AbstractNode, in_idx: int)
```

AST · строки 273–275

```
274 Выбрасывает исключение — raise TypeError(f"{self.__class__.__name__}'s outputs cannot be consumed as " f"inputs to another node, only as conditions.")
```

<a id="sym-2112453"></a>

## build_module

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/nodes.py, строка 277 · function

```
Tuple[None,List[Tuple[int]]] build_module(self, condition_shapes: List[Tuple[int]], input_shapes: List[Tuple[int]])
```

AST · строки 277–282

```
279 Если len(condition_shapes) > 0
280   Выбрасывает исключение — raise ValueError(f"{self.__class__.__name__} does not accept conditions")
281 Операция — assert len(input_shapes) == 0, "Forbidden by constructor"
282 Возвращает None, [self.dims]
```

<a id="sym-2112454"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/nodes.py, строка 284 · function

```
None forward(self, x_or_z: Iterable[Tensor], c: Iterable[Tensor] = None, rev: bool = False, jac: bool = True)
```

AST · строки 284–286

```
286 Выбрасывает исключение — raise AssertionError(f"{self.__class__.__name__} should never be executed.")
```

<a id="sym-2112455"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/nodes.py, строка 295 · function

```
__init__(self, in_node: FlexibleInput, name=None)
```

AST · строки 295–296

```
296 Вызывает super().__init__(in_node, None, {}, name=name)
```

<a id="sym-2112456"></a>

## rev_input

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/nodes.py, строка 298 · function

```
rev_input(self, out_idx)
```

AST · строки 298–299

```
299 Выбрасывает исключение — raise ValueError("The output of an output node cannot be accessed. (probably FrEIA bug)")
```

<a id="sym-2112457"></a>

## consume_output

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/nodes.py, строка 301 · function

```
consume_output(self, out_idx: int, by_node: AbstractNode, in_idx: int)
```

AST · строки 301–303

```
302 Выбрасывает исключение — raise TypeError(f"{self.__class__.__name__}'s outputs cannot be consumed as " f"inputs to another node.")
```

<a id="sym-2112458"></a>

## build_module

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/nodes.py, строка 305 · function

```
Tuple[None,List[Tuple[int]]] build_module(self, condition_shapes, input_shapes)
```

AST · строки 305–311

```
306 Если len(condition_shapes) > 0
307   Выбрасывает исключение — raise ValueError(f"{self.__class__.__name__} does not accept conditions")
308 Если len(input_shapes) != 1
309   Выбрасывает исключение — raise ValueError(f"Output node received {len(input_shapes)} inputs," f"but only single input is allowed.")
311 Возвращает None, []
```

<a id="sym-2112459"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/nodes.py, строка 313 · function

```
None forward(self, x_or_z: Iterable[Tensor], c: Iterable[Tensor] = None, rev: bool = False, jac: bool = True)
```

AST · строки 313–315

```
315 Выбрасывает исключение — raise AssertionError(f"{self.__class__.__name__} should never be executed.")
```

<a id="sym-2112460"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/nodes.py, строка 323 · function

```
__init__(self, conditions: FlexibleInputs, output_dims: Tuple[int], module_type: ModuleType, module_args: Optional[dict] = None, name=None)
```

AST · строки 323–328

```
325 Записывает в self.module_output_dims значение output_dims
326 Вызывает super().__init__([], module_type, module_args, conditions=conditions, name=name)
328 Записывает в self.outputs значение []
```

<a id="sym-2112461"></a>

## rev_input

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/nodes.py, строка 330 · function

```
rev_input(self, out_idx)
```

AST · строки 330–332

```
332 Возвращает self, out_idx
```

<a id="sym-2112462"></a>

## build_module

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/nodes.py, строка 334 · function

```
Tuple[Module,List[Tuple[int]]] build_module(self, condition_shapes: List[Tuple[int]], input_shapes: List[Tuple[int]])
```

AST · строки 334–353

```
336 Операция — """
    Instantiates the module and determines the output dimension by
    calling InvertibleModule#output_dims.
    """
340 Если isinstance(self.module_type, Module)
341   Если self.module_args is not None
342     Выбрасывает исключение — raise ValueError( f"You passed an instance of {self.module_type.__class__.__name__}, " f"but also provided argument to its constructor (module_args != None)." )
346   Записывает в module значение self.module_type
347   Записывает в self.module_type значение type(module)
348 Иначе
349   Записывает в module_args значение self.module_args
350   Если module_args is None
351     Записывает в module_args значение {}
352   Записывает в module значение self.module_type(**module_args)
353 Возвращает module, [self.module_output_dims]
```

<a id="sym-2112463"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/nodes.py, строка 355 · function

```
Tuple[Tuple[Tensor],None] forward(self, x_or_z: Iterable[Tensor], c: Iterable[Tensor] = None, rev: bool = False, jac: bool = True)
```

AST · строки 355–359

```
357 Если isinstance(self.module, InvertibleModule)
358   Возвращает self.module(c)
359 Возвращает (self.module(*c),), None
```

<a id="sym-2112464"></a>

## collect_nodes

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/graph_inn/nodes.py, строка 362 · function

```
collect_nodes(*input_nodes: AbstractNode)
```

AST · строки 362–373

```
363 Записывает в nodes значение []
364 Записывает в pending_nodes значение deque(input_nodes)
366 Цикл с условием — while len(pending_nodes) > 0
367   Записывает в start_node значение pending_nodes.popleft()
368   Вызывает nodes.append(start_node)
369   Цикл — for node, _ in start_node.outputs + start_node.conditions
370     Если node not in nodes and node not in pending_nodes
371       Вызывает pending_nodes.append(node)
373 Возвращает nodes
```

<a id="sym-2112465"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/reversible_graph_net.py, строка 10 · function

```
__init__(self, node_list, ind_in=None, ind_out=None, verbose=True, force_tuple_output=False)
```

AST · строки 10–26

```
12 Вызывает warnings.warn("ReversibleGraphNet is deprecated in favour of GraphINN. " "It will be removed in the next version of FrEIA.", DeprecationWarning)
15 Если ind_in is not None
16   Выбрасывает исключение — raise ValueError( "ReversibleGraphNet's ind_in was removed in FrEIA v0.3.0. " "Please use InputNodes and switch to GraphINN." )
20 Если ind_out is not None
21   Выбрасывает исключение — raise ValueError( "ReversibleGraphNet's ind_out was removed in FrEIA v0.3.0. " "Please use OutputNodes and switch to GraphINN." )
25 Вызывает super().__init__(node_list, verbose=verbose, force_tuple_output=force_tuple_output)
```

<a id="sym-2112466"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/reversible_graph_net.py, строка 28 · function

```
Tuple[Tuple[Tensor],Tensor] forward(self, x_or_z: Union[Tensor, Iterable[Tensor]], c: Iterable[Tensor] = None, rev: bool = False, jac: bool = True, intermediate_outputs: bool = False)
```

AST · строки 28–36

```
32 Вызывает warnings.warn("ReversibleGraphNet's forward() now " "returns a tuple (output, jacobian). " "It will be removed in the next version of FrEIA.", DeprecationWarning)
36 Возвращает super().forward(x_or_z, c, rev, jac, intermediate_outputs)
```

<a id="sym-2112467"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/reversible_sequential_net.py, строка 7 · function

```
__init__(self, *dims: int)
```

AST · строки 7–12

```
8 Вызывает warnings.warn("ReversibleSequential is deprecated in favour of " "SequenceINN. It will be removed in a future version " "of FrEIA.", DeprecationWarning)
12 Вызывает super().__init__(*dims)
```

<a id="sym-2112468"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/sequence_inn.py, строка 29 · function

```
__init__(self, *dims: int, force_tuple_output=False)
```

AST · строки 29–36

```
30 Вызывает super().__init__([dims])
32 Записывает в self.shapes значение [tuple(dims)]
33 Записывает в self.conditions значение []
34 Записывает в self.module_list значение nn.ModuleList()
36 Записывает в self.force_tuple_output значение force_tuple_output
```

<a id="sym-2112469"></a>

## append

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/sequence_inn.py, строка 38 · function

```
append(self, module_class, cond=None, cond_shape=None, **kwargs)
```

AST · строки 38–79

```
39 Операция — """
    Append a reversible block from FrEIA.modules to the network.

    Args:
      module_class: Class from FrEIA.modules.
      cond (int): index of which condition to use (conditions will be passed as list to forward()).
        Conditioning nodes are not needed for SequenceINN.
      cond_shape (tuple[int]): the shape of the condition tensor.
      **kwargs: Further keyword arguments that are passed to the constructor of module_class (see example).
    """
50 Записывает в dims_in значение [self.shapes[-1]]
51 Вызывает self.conditions.append(cond)
53 Если isinstance(module_class, InvertibleModule)
54   Записывает в module значение module_class
55   Если module.dims_in != dims_in
56     Выбрасывает исключение — raise ValueError( f"You passed an instance of {module.__class__.__name__} to " f"SequenceINN which expects a {module.dims_in} input, " f"but the output of the previous layer is of shape " f"{dims_in}." )
62   Если len(kwargs) > 0
63     Выбрасывает исключение — raise ValueError( "You try to append an instanciated " "InvertibleModule to SequenceINN, but also provided " "constructor kwargs." )
68 Иначе
69   Если cond is not None
70     Записывает в kwargs['dims_c'] значение [cond_shape]
71   Записывает в module значение module_class(dims_in, **kwargs)
72 Вызывает self.module_list.append(module)
73 Записывает в output_dims значение module.output_dims(dims_in)
74 Если len(output_dims) != 1
75   Выбрасывает исключение — raise ValueError( f"Module of type {module.__class__} has more than one output: " f"{output_dims}" )
79 Вызывает self.shapes.append(output_dims[0])
```

<a id="sym-2112470"></a>

## __setitem__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/sequence_inn.py, строка 81 · function

```
__setitem__(self, key, value: InvertibleModule)
```

AST · строки 81–114

```
82 Операция — """
    Replaces the module at position key with value.
    """
85 Если isinstance(key, slice)
86   Выбрасывает исключение — raise NotImplementedError("Setting sequence_inn[...] with slices as index is not supported.")
87 Записывает в existing_module значение self.module_list[key]
88 Операция — assert isinstance(existing_module, InvertibleModule)
91 Если existing_module.dims_in != value.dims_in
92   Выбрасывает исключение — raise ValueError( f"Module at position {key} must have input shape {existing_module.dims_in}, " f"but the replacement has input shape {value.dims_in}." )
98 Записывает в existing_dims_out значение existing_module.output_dims(existing_module.dims_in)
99 Записывает в target_dims_out значение value.output_dims(value.dims_in)
100 Если existing_dims_out != target_dims_out
101   Выбрасывает исключение — raise ValueError( f"Module at position {key} must have input shape {existing_dims_out}, " f"but the replacement has input shape {target_dims_out}." )
107 Если existing_module.dims_c != value.dims_c
108   Выбрасывает исключение — raise ValueError( f"Module at position {key} must have condition shape {existing_dims_out}, " f"but the replacement has condition shape {target_dims_out}." )
114 Записывает в self.module_list[key] значение value
```

<a id="sym-2112471"></a>

## __getitem__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/sequence_inn.py, строка 116 · function

```
Union[InvertibleModule,"SequenceINN"] __getitem__(self, item)
```

AST · строки 116–137

```
117 Если isinstance(item, slice)
119   Записывает в in_dims значение self.shapes[item]
120   Записывает в start, stop, stride значение item.indices(len(self))
121   Записывает в sub_inn значение SequenceINN(*self.shapes[start], force_tuple_output=self.force_tuple_output)
122   Если len(in_dims) == 0
123     Возвращает sub_inn
124   Записывает в cond_map значение {None: None}
125   Записывает в cond_counter значение 0
126   Цикл — for idx in range(start, stop, stride)
127     Записывает в module значение self.module_list[idx]
128     Записывает в module_condition значение self.conditions[idx]
129     Если stride < 0
130       Записывает в module значение Inverse(module)
131     Если module_condition not in cond_map
132       Записывает в cond_map[module_condition] значение cond_counter
133       Обновляет cond_counter операцией += с 1
134     Вызывает sub_inn.append(module, cond_map[module_condition])
135   Возвращает sub_inn
137 Возвращает self.module_list.__getitem__(item)
```

<a id="sym-2112472"></a>

## __len__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/sequence_inn.py, строка 139 · function

```
__len__(self)
```

AST · строки 139–140

```
140 Возвращает self.module_list.__len__()
```

<a id="sym-2112473"></a>

## __iter__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/sequence_inn.py, строка 142 · function

```
__iter__(self)
```

AST · строки 142–143

```
143 Возвращает self.module_list.__iter__()
```

<a id="sym-2112474"></a>

## output_dims

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/sequence_inn.py, строка 145 · function

```
List[Tuple[int]] output_dims(self, input_dims: List[Tuple[int]] = None)
```

AST · строки 145–162

```
147 Операция — """
    Extends the definition in InvertibleModule to also return the output
    dimension when
    """
151 Если input_dims is not None
152   Если self.force_tuple_output
153     Если input_dims != self.shapes[0]
154       Выбрасывает исключение — raise ValueError(f"Passed input shapes {input_dims!r} do " f"not match with those passed in the " f"construction of the SequenceINN " f"{self.shapes[0]}")
158   Иначе
159     Выбрасывает исключение — raise ValueError("You can only call output_dims on a " "SequenceINN when setting " "force_tuple_output=True.")
162 Возвращает [self.shapes[-1]]
```

<a id="sym-2112475"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/framework/sequence_inn.py, строка 164 · function

```
Tuple[Tensor,Tensor] forward(self, x_or_z: Tensor, c: Iterable[Tensor] = None, rev: bool = False, jac: bool = True)
```

AST · строки 164–199

```
166 Операция — """
    Executes the sequential INN in forward or inverse (rev=True) direction.

    Args:
        x_or_z: input tensor (in contrast to GraphINN, a list of
                tensors is not supported, as SequenceINN only has
                one input).
        c: list of conditions.
        rev: whether to compute the network forward or reversed.
        jac: whether to compute the log jacobian

    Returns:
        z_or_x (Tensor): network output.
        jac (Tensor): log-jacobian-determinant.
    """
182 Записывает в iterator значение range(len(self.module_list))
183 Записывает в log_det_jac значение torch.zeros(x_or_z.shape[0], device=x_or_z.device)
185 Если rev
186   Записывает в iterator значение reversed(iterator)
188 Если torch.is_tensor(x_or_z)
189   Записывает в x_or_z значение (x_or_z,)
190 Цикл — for i in iterator
191   Если self.conditions[i] is None
192     Записывает в x_or_z, j значение self.module_list[i](x_or_z, jac=jac, rev=rev)
193   Иначе
194     Записывает в x_or_z, j значение self.module_list[i](x_or_z, c=[c[self.conditions[i]]], jac=jac, rev=rev)
197   Записывает в log_det_jac значение j + log_det_jac
199 Возвращает x_or_z if self.force_tuple_output else x_or_z[0], log_det_jac
```

<a id="sym-2112476"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/all_in_one_block.py, строка 45 · function

```
__init__(self, dims_in, dims_c=[], subnet_constructor: Callable = None, affine_clamping: float = 2., gin_block: bool = False, global_affine_init: float = 1., global_affine_type: str = 'SOFTPLUS', permute_soft: bool = False, learned_householder_permutation: int = 0, reverse_permutation: bool = False)
```

AST · строки 45–172

```
54 Операция — '''
    Args:
      subnet_constructor:
        class or callable ``f``, called as ``f(channels_in, channels_out)`` and
        should return a torch.nn.Module. Predicts coupling coefficients :math:`s, t`.
      affine_clamping:
        clamp the output of the multiplicative coefficients before
        exponentiation to +/- ``affine_clamping`` (see :math:`\\alpha` above).
      gin_block:
        Turn the block into a GIN block from Sorrenson et al, 2019.
        Makes it so that the coupling operations as a whole is volume preserving.
      global_affine_init:
        Initial value for the global affine scaling
      global_affine_init:
        ``'SIGMOID'``, ``'SOFTPLUS'``, or ``'EXP'``. Defines the activation to be used
        on the beta for the global affine scaling (:math:`\\Psi` above).
      permute_soft:
        bool, whether to sample the permutation matrix :math:`R` from :math:`SO(N)`,
        or to use hard permutations instead. Note, ``permute_soft=True`` is very slow
        when working with >512 dimensions.
      learned_householder_permutation:
        Int, if >0, turn on the matrix :math:`V` above, that represents
        multiple learned householder reflections. Slow if large number.
        Dubious whether it actually helps network performance.
      reverse_permutation:
        Reverse the permutation before the block, as introduced by Putzky
        et al, 2019. Turns on the :math:`R^{-1} V^{-1}` pre-multiplication above.
    '''
83 Вызывает super().__init__(dims_in, dims_c)
85 Записывает в channels значение dims_in[0][0]
87 Записывает в self.input_rank значение len(dims_in[0]) - 1
89 Записывает в self.sum_dims значение tuple(range(1, 2 + self.input_rank))
91 Если len(dims_c) == 0
92   Записывает в self.conditional значение False
93   Записывает в self.condition_channels значение 0
94 Иначе
95   Операция — assert tuple(dims_c[0][1:]) == tuple(dims_in[0][1:]), \ F"Dimensions of input and condition don't agree: {dims_c} vs {dims_in}."
97   Записывает в self.conditional значение True
98   Записывает в self.condition_channels значение sum(dc[0] for dc in dims_c)
100 Записывает в split_len1 значение channels - channels // 2
101 Записывает в split_len2 значение channels // 2
102 Записывает в self.splits значение [split_len1, split_len2]
104 Защищённый блок — try
105   Если permute_soft or learned_householder_permutation
106     Записывает в self.permute_function значение {0: F.linear, 1: F.conv1d, 2: F.conv2d, 3: F.conv3d}[self.input_rank]
110   Иначе
111     Записывает в self.permute_function значение lambda x, p: x[:, p]
112   Обработчик исключения — except KeyError
113     Выбрасывает исключение — raise ValueError(f"Data is {1 + self.input_rank}D. Must be 1D-4D.")
115 Записывает в self.in_channels значение channels
116 Записывает в self.clamp значение affine_clamping
117 Записывает в self.GIN значение gin_block
118 Записывает в self.reverse_pre_permute значение reverse_permutation
119 Записывает в self.householder значение learned_householder_permutation
121 Если permute_soft and channels > 512
122   Вызывает warnings.warn(("Soft permutation will take a very long time to initialize " f"with {channels} feature channels. Consider using hard permutation instead."))
130 Если global_affine_type == 'SIGMOID'
131   Записывает в global_scale значение 2. - np.log(10. / global_affine_init - 1.)
132   Записывает в self.global_scale_activation значение self._sigmoid_global_scale_activation
133 Иначе, если global_affine_type == 'SOFTPLUS'
134   Записывает в global_scale значение 2. * np.log(np.exp(0.5 * 10. * global_affine_init) - 1)
135   Записывает в self.softplus значение nn.Softplus(beta=0.5)
136   Записывает в self.global_scale_activation значение self._softplus_global_scale_activation
137 Иначе, если global_affine_type == 'EXP'
138   Записывает в global_scale значение np.log(global_affine_init)
139   Записывает в self.global_scale_activation значение self._exp_global_scale_activation
140 Иначе
141   Выбрасывает исключение — raise ValueError('Global affine activation must be "SIGMOID", "SOFTPLUS" or "EXP"')
143 Записывает в self.global_scale значение nn.Parameter(torch.ones(1, self.in_channels, *([1] * self.input_rank)) * float(global_scale))
144 Записывает в self.global_offset значение nn.Parameter(torch.zeros(1, self.in_channels, *([1] * self.input_rank)))
146 Если permute_soft
147   Записывает в w значение special_ortho_group.rvs(channels)
148 Иначе
149   Записывает в w_index значение torch.randperm(channels, requires_grad=False)
151 Если self.householder
155   Записывает в self.vk_householder значение nn.Parameter(0.2 * torch.randn(self.householder, channels), requires_grad=True)
156   Записывает в self.w_perm значение None
157   Записывает в self.w_perm_inv значение None
158   Записывает в self.w_0 значение nn.Parameter(torch.from_numpy(w).float(), requires_grad=False)
159 Иначе, если permute_soft
160   Записывает в self.w_perm значение nn.Parameter(torch.from_numpy(w).float().view(channels, channels, *([1] * self.input_rank)).contiguous(), requires_grad=False)
162   Записывает в self.w_perm_inv значение nn.Parameter(torch.from_numpy(w.T).float().view(channels, channels, *([1] * self.input_rank)).contiguous(), requires_grad=False)
164 Иначе
165   Записывает в self.w_perm значение nn.Parameter(w_index, requires_grad=False)
166   Записывает в self.w_perm_inv значение nn.Parameter(torch.argsort(w_index), requires_grad=False)
168 Если subnet_constructor is None
169   Выбрасывает исключение — raise ValueError("Please supply a callable subnet_constructor " "function or object (see docstring)")
171 Записывает в self.subnet значение subnet_constructor(self.splits[0] + self.condition_channels, 2 * self.splits[1])
172 Записывает в self.last_jac значение None
```

<a id="sym-2112477"></a>

## _sigmoid_global_scale_activation

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/all_in_one_block.py, строка 174 · function

```
_sigmoid_global_scale_activation(self, a)
```

AST · строки 174–175

```
175 Возвращает 10 * torch.sigmoid(a - 2.)
```

<a id="sym-2112478"></a>

## _softplus_global_scale_activation

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/all_in_one_block.py, строка 177 · function

```
_softplus_global_scale_activation(self, a)
```

AST · строки 177–178

```
178 Возвращает 0.1 * self.softplus(a)
```

<a id="sym-2112479"></a>

## _exp_global_scale_activation

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/all_in_one_block.py, строка 180 · function

```
_exp_global_scale_activation(self, a)
```

AST · строки 180–181

```
181 Возвращает torch.exp(a)
```

<a id="sym-2112480"></a>

## _construct_householder_permutation

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/all_in_one_block.py, строка 183 · function

```
_construct_householder_permutation(self)
```

AST · строки 183–192

```
184 Операция — '''Computes a permutation matrix from the reflection vectors that are
    learned internally as nn.Parameters.'''
186 Записывает в w значение self.w_0
187 Цикл — for vk in self.vk_householder
188   Записывает в w значение torch.mm(w, torch.eye(self.in_channels).to(w.device) - 2 * torch.ger(vk, vk) / torch.dot(vk, vk))
190 Цикл — for i in range(self.input_rank)
191   Записывает в w значение w.unsqueeze(-1)
192 Возвращает w
```

<a id="sym-2112481"></a>

## _permute

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/all_in_one_block.py, строка 194 · function

```
_permute(self, x, rev=False)
```

AST · строки 194–209

```
195 Операция — '''Performs the permutation and scaling after the coupling operation.
    Returns transformed outputs and the LogJacDet of the scaling operation.'''
197 Если self.GIN
198   Записывает в scale значение 1.
199   Записывает в perm_log_jac значение 0.
200 Иначе
201   Записывает в scale значение self.global_scale_activation(self.global_scale)
202   Записывает в perm_log_jac значение torch.sum(torch.log(scale))
204 Если rev
205   Возвращает ((self.permute_function(x, self.w_perm_inv) - self.global_offset) / scale, perm_log_jac)
207 Иначе
208   Возвращает (self.permute_function(x * scale + self.global_offset, self.w_perm), perm_log_jac)
```

<a id="sym-2112482"></a>

## _pre_permute

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/all_in_one_block.py, строка 211 · function

```
_pre_permute(self, x, rev=False)
```

AST · строки 211–217

```
212 Операция — '''Permutes before the coupling block, only used if
    reverse_permutation is set'''
214 Если rev
215   Возвращает self.permute_function(x, self.w_perm)
216 Иначе
217   Возвращает self.permute_function(x, self.w_perm_inv)
```

<a id="sym-2112483"></a>

## _affine

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/all_in_one_block.py, строка 219 · function

```
_affine(self, x, a, rev=False)
```

AST · строки 219–238

```
220 Операция — '''Given the passive half, and the pre-activation outputs of the
    coupling subnetwork, perform the affine coupling operation.
    Returns both the transformed inputs and the LogJacDet.'''
226 Записывает в a значение a * 0.1
227 Записывает в ch значение x.shape[1]
229 Записывает в sub_jac значение self.clamp * torch.tanh(a[:, :ch]/self.clamp)
230 Если self.GIN
231   Записывает в sub_jac значение sub_jac - torch.mean(sub_jac, dim=self.sum_dims, keepdim=True)
233 Если not rev
234   Возвращает (x * torch.exp(sub_jac) + a[:, ch:], torch.sum(sub_jac, dim=self.sum_dims))
236 Иначе
237   Возвращает ((x - a[:, ch:]) * torch.exp(-sub_jac), -torch.sum(sub_jac, dim=self.sum_dims))
```

<a id="sym-2112484"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/all_in_one_block.py, строка 240 · function

```
forward(self, x, c=[], rev=False, jac=True)
```

AST · строки 240–284

```
241 Операция — '''See base class docstring'''
242 Если tuple(x[0].shape[1:]) != self.dims_in[0]
243   Выбрасывает исключение — raise RuntimeError(f"Expected input of shape {self.dims_in[0]}, " f"got {tuple(x[0].shape[1:])}.")
245 Если self.householder
246   Записывает в self.w_perm значение self._construct_householder_permutation()
247   Если rev or self.reverse_pre_permute
248     Записывает в self.w_perm_inv значение self.w_perm.transpose(0, 1).contiguous()
250 Если rev
251   Записывает в x, global_scaling_jac значение self._permute(x[0], rev=True)
252   Записывает в x значение (x,)
253 Иначе, если self.reverse_pre_permute
254   Записывает в x значение (self._pre_permute(x[0], rev=False),)
256 Записывает в x1, x2 значение torch.split(x[0], self.splits, dim=1)
258 Если self.conditional
259   Записывает в x1c значение torch.cat([x1, *c], 1)
260 Иначе
261   Записывает в x1c значение x1
263 Если not rev
264   Записывает в a1 значение self.subnet(x1c)
265   Записывает в x2, j2 значение self._affine(x2, a1)
266 Иначе
267   Записывает в a1 значение self.subnet(x1c)
268   Записывает в x2, j2 значение self._affine(x2, a1, rev=True)
270 Записывает в log_jac_det значение j2
271 Записывает в x_out значение torch.cat((x1, x2), 1)
273 Если not rev
274   Записывает в x_out, global_scaling_jac значение self._permute(x_out, rev=False)
275 Иначе, если self.reverse_pre_permute
276   Записывает в x_out значение self._pre_permute(x_out, rev=True)
281 Записывает в n_pixels значение x_out[0, :1].numel()
282 Записывает в log_jac_det значение log_jac_det + (-1)**rev * n_pixels * global_scaling_jac
284 Возвращает (x_out,), log_jac_det
```

<a id="sym-2112485"></a>

## output_dims

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/all_in_one_block.py, строка 286 · function

```
output_dims(self, input_dims)
```

AST · строки 286–287

```
287 Возвращает input_dims
```

<a id="sym-2112486"></a>

## list_of_int_tuples

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/base.py, строка 13 · function

```
ShapeList list_of_int_tuples(list_of_tuples: ShapeList)
```

AST · строки 13–51

```
14 Записывает в BASIC_ERROR значение ( f"Invalid dimension specification: You passed {list_of_tuples}, but a " f"list of int tuples was expected. Problem:" )
20 Защищённый блок — try
21   Вызывает iter(list_of_tuples)
22   Обработчик исключения — except TypeError
23     Выбрасывает исключение — raise TypeError( f"{BASIC_ERROR} {list_of_tuples!r} cannot be iterated." )
28 Цикл — for int_tuple in list_of_tuples
29   Защищённый блок — try
30     Вызывает iter(int_tuple)
31     Обработчик исключения — except TypeError
32       Защищённый блок — try
33         Вызывает int(int_tuple)
34         Записывает в addendum значение ( " Even if you have only one input, " "you need to wrap it in a list." )
38         Обработчик исключения — except TypeError
39           Записывает в addendum значение ""
40       Выбрасывает исключение — raise TypeError( f"{BASIC_ERROR} {int_tuple!r} cannot be iterated.{addendum}" )
43   Цикл — for supposed_int in int_tuple
44     Защищённый блок — try
45       Вызывает int(supposed_int)
46       Обработчик исключения — except TypeError
47         Выбрасывает исключение — raise TypeError( f"{BASIC_ERROR} {supposed_int!r} cannot be cast to an int." )
51 Возвращает [tuple(map(int, int_tuple)) for int_tuple in list_of_tuples]
```

<a id="sym-2112487"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/base.py, строка 81 · function

```
__init__(self, dims_in: ShapeList, dims_c: ShapeList = None)
```

AST · строки 81–94

```
83 Операция — """
    Args:
        dims_in: list of tuples specifying the shape of the inputs to this
                 operator: ``dims_in = [shape_x_0, shape_x_1, ...]``
        dims_c:  list of tuples specifying the shape of the conditions to
                 this operator.
    """
90 Вызывает super().__init__()
91 Если dims_c is None
92   Записывает в dims_c значение []
93 Записывает в self.dims_in значение list_of_int_tuples(dims_in)
94 Записывает в self.dims_c значение list_of_int_tuples(dims_c)
```

<a id="sym-2112488"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/base.py, строка 96 · function

```
Tuple[Tuple[Tensor],Tensor] forward(self, x_or_z: Iterable[Tensor], c: Iterable[Tensor] = None, rev: bool = False, jac: bool = True)
```

AST · строки 96–127

```
99 Операция — """
    Perform a forward (default, ``rev=False``) or backward pass (``rev=True``)
    through this module/operator.

    **Note to implementers:**

    - Subclasses MUST return a Jacobian when ``jac=True``, but CAN return a
      valid Jacobian when ``jac=False`` (not punished). The latter is only recommended
      if the computation of the Jacobian is trivial.
    - Subclasses MUST follow the convention that the returned Jacobian be
      consistent with the evaluation direction. Let's make this more precise:
      Let :math:`f` be the function that the subclass represents. Then:

      .. math::

          J &= \\log \\det \\frac{\\partial f}{\\partial x} \\\\
          -J &= \\log \\det \\frac{\\partial f^{-1}}{\\partial z}.

      Any subclass MUST return :math:`J` for forward evaluation (``rev=False``),
      and :math:`-J` for backward evaluation (``rev=True``).

    Args:
        x_or_z: input data (array-like of one or more tensors)
        c:      conditioning data (array-like of none or more tensors)
        rev:    perform backward pass
        jac:    return Jacobian associated to the direction
    """
126 Выбрасывает исключение — raise NotImplementedError( f"{self.__class__.__name__} does not provide forward(...) method")
```

<a id="sym-2112489"></a>

## log_jacobian

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/base.py, строка 129 · function

```
log_jacobian(self, *args, **kwargs)
```

AST · строки 129–133

```
130 Операция — '''This method is deprecated, and does nothing except raise a warning.'''
131 Выбрасывает исключение — raise DeprecationWarning("module.log_jacobian(...) is deprecated. " "module.forward(..., jac=True) returns a " "tuple (out, jacobian) now.")
```

<a id="sym-2112490"></a>

## output_dims

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/base.py, строка 135 · function

```
ShapeList output_dims(self, input_dims: ShapeList)
```

AST · строки 135–158

```
136 Операция — '''
    Used for shape inference during construction of the graph. MUST be
    implemented for each subclass of ``InvertibleModule``.

    Args:
      input_dims: A list with one entry for each input to the module.
        Even if the module only has one input, must be a list with one
        entry. Each entry is a tuple giving the shape of that input,
        excluding the batch dimension. For example for a module with one
        input, which receives a 32x32 pixel RGB image, ``input_dims`` would
        be ``[(3, 32, 32)]``

    Returns:
        A list structured in the same way as ``input_dims``. Each entry
        represents one output of the module, and the entry is a tuple giving
        the shape of that output. For example if the module splits the image
        into a right and a left half, the return value should be
        ``[(3, 16, 32), (3, 16, 32)]``. It is up to the implementor of the
        subclass to ensure that the total number of elements in all inputs
        and all outputs is consistent.
    '''
157 Выбрасывает исключение — raise NotImplementedError( f"{self.__class__.__name__} does not provide output_dims(...)")
```

<a id="sym-2112491"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/coupling_layers.py, строка 16 · function

```
__init__(self, dims_in, dims_c=[], clamp: float = 2., clamp_activation: Union[str, Callable] = "ATAN", split_len: Union[float, int] = 0.5)
```

AST · строки 16–75

```
20 Операция — '''
    Additional args in docstring of base class.

    Args:
      clamp: Soft clamping for the multiplicative component. The
        amplification or attenuation of each input dimension can be at most
        exp(±clamp).
      clamp_activation: Function to perform the clamping. String values
        "ATAN", "TANH", and "SIGMOID" are recognized, or a function of
        object can be passed. TANH behaves like the original realNVP paper.
        A custom function should take tensors and map -inf to -1 and +inf to +1.
      split_len: Specify the dimension where the data should be split.
        If given as int, directly indicates the split dimension.
        If given as float, must fulfil 0 <= split_len <= 1 and number of
        unchanged dimensions is set to `round(split_len * dims_in[0, 0])`.
    '''
37 Вызывает super().__init__(dims_in, dims_c)
39 Записывает в self.channels значение dims_in[0][0]
43 Записывает в self.ndims значение len(dims_in[0])
45 Если isinstance(split_len, float)
46   Если not (0 <= split_len <= 1)
47     Выбрасывает исключение — raise ValueError(f"Float split_len must be in range [0, 1], " f"but is: {split_len}")
49   Записывает в split_len значение round(self.channels * split_len)
50 Иначе
51   Если not (0 <= split_len <= self.channels)
52     Выбрасывает исключение — raise ValueError(f"Integer split_len must be in range " f"0 <= split_len <= {self.channels}, " f"but is: {split_len}")
55 Записывает в self.split_len1 значение split_len
56 Записывает в self.split_len2 значение self.channels - split_len
58 Записывает в self.clamp значение clamp
60 Операция — assert all([tuple(dims_c[i][1:]) == tuple(dims_in[0][1:]) for i in range(len(dims_c))]), \ F"Dimensions of input {dims_in} and one or more conditions {dims_c} don't agree."
62 Записывает в self.conditional значение (len(dims_c) > 0)
63 Записывает в self.condition_length значение sum([dims_c[i][0] for i in range(len(dims_c))])
65 Если isinstance(clamp_activation, str)
66   Если clamp_activation == "ATAN"
67     Записывает в self.f_clamp значение (lambda u: 0.636 * torch.atan(u))
68   Иначе, если clamp_activation == "TANH"
69     Записывает в self.f_clamp значение torch.tanh
70   Иначе, если clamp_activation == "SIGMOID"
71     Записывает в self.f_clamp значение (lambda u: 2. * (torch.sigmoid(u) - 0.5))
72   Иначе
73     Выбрасывает исключение — raise ValueError(f'Unknown clamp activation "{clamp_activation}"')
74 Иначе
75   Записывает в self.f_clamp значение clamp_activation
```

<a id="sym-2112492"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/coupling_layers.py, строка 77 · function

```
forward(self, x, c=[], rev=False, jac=True)
```

AST · строки 77–102

```
78 Операция — '''See base class docstring'''
86 Записывает в x1, x2 значение torch.split(x[0], [self.split_len1, self.split_len2], dim=1)
88 Если not rev
89   Записывает в x2_c значение torch.cat([x2, *c], 1) if self.conditional else x2
90   Записывает в y1, j1 значение self._coupling1(x1, x2_c)
92   Записывает в y1_c значение torch.cat([y1, *c], 1) if self.conditional else y1
93   Записывает в y2, j2 значение self._coupling2(x2, y1_c)
94 Иначе
96   Записывает в x1_c значение torch.cat([x1, *c], 1) if self.conditional else x1
97   Записывает в y2, j2 значение self._coupling2(x2, x1_c, rev=True)
99   Записывает в y2_c значение torch.cat([y2, *c], 1) if self.conditional else y2
100   Записывает в y1, j1 значение self._coupling1(x1, y2_c, rev=True)
102 Возвращает (torch.cat((y1, y2), 1),), j1 + j2
```

<a id="sym-2112493"></a>

## _coupling1

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/coupling_layers.py, строка 104 · function

```
_coupling1(self, x1, u2, rev=False)
```

AST · строки 104–116

```
105 Операция — '''The first/left coupling operation in a two-sided coupling block.

    Args:
      x1 (Tensor): the 'active' half being transformed.
      u2 (Tensor): the 'passive' half, including the conditions, from
        which the transformation is computed.
    Returns:
      y1 (Tensor): same shape as x1, the transformed 'active' half.
      j1 (float or Tensor): the Jacobian, only has batch dimension.
        If the Jacobian is zero of fixed, may also return float.
    '''
116 Выбрасывает исключение — raise NotImplementedError()
```

<a id="sym-2112494"></a>

## _coupling2

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/coupling_layers.py, строка 118 · function

```
_coupling2(self, x2, u1, rev=False)
```

AST · строки 118–130

```
119 Операция — '''The second/right coupling operation in a two-sided coupling block.

    Args:
      x2 (Tensor): the 'active' half being transformed.
      u1 (Tensor): the 'passive' half, including the conditions, from
        which the transformation is computed.
    Returns:
      y2 (Tensor): same shape as x1, the transformed 'active' half.
      j2 (float or Tensor): the Jacobian, only has batch dimension.
        If the Jacobian is zero of fixed, may also return float.
    '''
130 Выбрасывает исключение — raise NotImplementedError()
```

<a id="sym-2112495"></a>

## output_dims

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/coupling_layers.py, строка 132 · function

```
output_dims(self, input_dims)
```

AST · строки 132–136

```
133 Операция — '''See base class for docstring'''
134 Если len(input_dims) != 1
135   Выбрасывает исключение — raise ValueError("Can only use 1 input")
136 Возвращает input_dims
```

<a id="sym-2112496"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/coupling_layers.py, строка 146 · function

```
__init__(self, dims_in, dims_c=[], subnet_constructor: callable = None, split_len: Union[float, int] = 0.5)
```

AST · строки 146–165

```
149 Операция — '''
    Additional args in docstring of base class.

    Args:
      subnet_constructor:
        Callable function, class, or factory object, with signature
        constructor(dims_in, dims_out). The result should be a torch
        nn.Module, that takes dims_in input channels, and dims_out output
        channels. See tutorial for examples.
        Two of these subnetworks will be initialized inside the block.
    '''
160 Вызывает super().__init__(dims_in, dims_c, clamp=0., clamp_activation=(lambda u: u), split_len=split_len)
164 Записывает в self.F значение subnet_constructor(self.split_len2 + self.condition_length, self.split_len1)
165 Записывает в self.G значение subnet_constructor(self.split_len1 + self.condition_length, self.split_len2)
```

<a id="sym-2112497"></a>

## _coupling1

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/coupling_layers.py, строка 167 · function

```
_coupling1(self, x1, u2, rev=False)
```

AST · строки 167–170

```
168 Если rev
169   Возвращает x1 - self.F(u2), 0.
170 Возвращает x1 + self.F(u2), 0.
```

<a id="sym-2112498"></a>

## _coupling2

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/coupling_layers.py, строка 172 · function

```
_coupling2(self, x2, u1, rev=False)
```

AST · строки 172–175

```
173 Если rev
174   Возвращает x2 - self.G(u1), 0.
175 Возвращает x2 + self.G(u1), 0.
```

<a id="sym-2112499"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/coupling_layers.py, строка 186 · function

```
__init__(self, dims_in, dims_c=[], subnet_constructor: Callable = None, clamp: float = 2., clamp_activation: Union[str, Callable] = "ATAN", split_len: Union[float, int] = 0.5)
```

AST · строки 186–215

```
191 Операция — '''
    Additional args in docstring of base class.

    Args:
      subnet_constructor: function or class, with signature
        constructor(dims_in, dims_out).  The result should be a torch
        nn.Module, that takes dims_in input channels, and dims_out output
        channels. See tutorial for examples. Four of these subnetworks will be
        initialized in the block.
      clamp: Soft clamping for the multiplicative component. The
        amplification or attenuation of each input dimension can be at most
        exp(±clamp).
      clamp_activation: Function to perform the clamping. String values
        "ATAN", "TANH", and "SIGMOID" are recognized, or a function of
        object can be passed. TANH behaves like the original realNVP paper.
        A custom function should take tensors and map -inf to -1 and +inf to +1.
    '''
209 Вызывает super().__init__(dims_in, dims_c, clamp, clamp_activation, split_len=split_len)
212 Записывает в self.subnet_s1 значение subnet_constructor(self.split_len1 + self.condition_length, self.split_len2)
213 Записывает в self.subnet_t1 значение subnet_constructor(self.split_len1 + self.condition_length, self.split_len2)
214 Записывает в self.subnet_s2 значение subnet_constructor(self.split_len2 + self.condition_length, self.split_len1)
215 Записывает в self.subnet_t2 значение subnet_constructor(self.split_len2 + self.condition_length, self.split_len1)
```

<a id="sym-2112500"></a>

## _coupling1

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/coupling_layers.py, строка 217 · function

```
_coupling1(self, x1, u2, rev=False)
```

AST · строки 217–237

```
228 Записывает в s2, t2 значение self.subnet_s2(u2), self.subnet_t2(u2)
229 Записывает в s2 значение self.clamp * self.f_clamp(s2)
230 Записывает в j1 значение torch.sum(s2, dim=tuple(range(1, self.ndims + 1)))
232 Если rev
233   Записывает в y1 значение (x1 - t2) * torch.exp(-s2)
234   Возвращает y1, -j1
235 Иначе
236   Записывает в y1 значение torch.exp(s2) * x1 + t2
237   Возвращает y1, j1
```

<a id="sym-2112501"></a>

## _coupling2

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/coupling_layers.py, строка 239 · function

```
_coupling2(self, x2, u1, rev=False)
```

AST · строки 239–249

```
240 Записывает в s1, t1 значение self.subnet_s1(u1), self.subnet_t1(u1)
241 Записывает в s1 значение self.clamp * self.f_clamp(s1)
242 Записывает в j2 значение torch.sum(s1, dim=tuple(range(1, self.ndims + 1)))
244 Если rev
245   Записывает в y2 значение (x2 - t1) * torch.exp(-s1)
246   Возвращает y2, -j2
247 Иначе
248   Записывает в y2 значение torch.exp(s1) * x2 + t1
249   Возвращает y2, j2
```

<a id="sym-2112502"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/coupling_layers.py, строка 261 · function

```
__init__(self, dims_in, dims_c=[], subnet_constructor: Callable = None, clamp: float = 2., clamp_activation: Union[str, Callable] = "ATAN", split_len: Union[float, int] = 0.5)
```

AST · строки 261–288

```
266 Операция — '''
    Additional args in docstring of base class.

    Args:
      subnet_constructor: function or class, with signature
        constructor(dims_in, dims_out).  The result should be a torch
        nn.Module, that takes dims_in input channels, and dims_out output
        channels. See tutorial for examples. Two of these subnetworks will be
        initialized in the block.
      clamp: Soft clamping for the multiplicative component. The
        amplification or attenuation of each input dimension can be at most
        exp(±clamp).
      clamp_activation: Function to perform the clamping. String values
        "ATAN", "TANH", and "SIGMOID" are recognized, or a function of
        object can be passed. TANH behaves like the original realNVP paper.
        A custom function should take tensors and map -inf to -1 and +inf to +1.
    '''
284 Вызывает super().__init__(dims_in, dims_c, clamp, clamp_activation, split_len=split_len)
287 Записывает в self.subnet1 значение subnet_constructor(self.split_len1 + self.condition_length, self.split_len2 * 2)
288 Записывает в self.subnet2 значение subnet_constructor(self.split_len2 + self.condition_length, self.split_len1 * 2)
```

<a id="sym-2112503"></a>

## _coupling1

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/coupling_layers.py, строка 290 · function

```
_coupling1(self, x1, u2, rev=False)
```

AST · строки 290–311

```
301 Записывает в a2 значение self.subnet2(u2)
302 Записывает в s2, t2 значение a2[:, :self.split_len1], a2[:, self.split_len1:]
303 Записывает в s2 значение self.clamp * self.f_clamp(s2)
304 Записывает в j1 значение torch.sum(s2, dim=tuple(range(1, self.ndims + 1)))
306 Если rev
307   Записывает в y1 значение (x1 - t2) * torch.exp(-s2)
308   Возвращает y1, -j1
309 Иначе
310   Записывает в y1 значение torch.exp(s2) * x1 + t2
311   Возвращает y1, j1
```

<a id="sym-2112504"></a>

## _coupling2

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/coupling_layers.py, строка 313 · function

```
_coupling2(self, x2, u1, rev=False)
```

AST · строки 313–324

```
314 Записывает в a1 значение self.subnet1(u1)
315 Записывает в s1, t1 значение a1[:, :self.split_len2], a1[:, self.split_len2:]
316 Записывает в s1 значение self.clamp * self.f_clamp(s1)
317 Записывает в j2 значение torch.sum(s1, dim=tuple(range(1, self.ndims + 1)))
319 Если rev
320   Записывает в y2 значение (x2 - t1) * torch.exp(-s1)
321   Возвращает y2, -j2
322 Иначе
323   Записывает в y2 значение torch.exp(s1) * x2 + t1
324   Возвращает y2, j2
```

<a id="sym-2112505"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/coupling_layers.py, строка 342 · function

```
__init__(self, dims_in, dims_c=[], subnet_constructor: Callable = None, clamp: float = 2., clamp_activation: Union[str, Callable] = "ATAN", split_len: Union[float, int] = 0.5)
```

AST · строки 342–369

```
347 Операция — '''
    Additional args in docstring of base class.

    Args:
      subnet_constructor: function or class, with signature
        constructor(dims_in, dims_out).  The result should be a torch
        nn.Module, that takes dims_in input channels, and dims_out output
        channels. See tutorial for examples. Two of these subnetworks will be
        initialized in the block.
      clamp: Soft clamping for the multiplicative component. The
        amplification or attenuation of each input dimension can be at most
        exp(±clamp).
      clamp_activation: Function to perform the clamping. String values
        "ATAN", "TANH", and "SIGMOID" are recognized, or a function of
        object can be passed. TANH behaves like the original realNVP paper.
        A custom function should take tensors and map -inf to -1 and +inf to +1.
    '''
365 Вызывает super().__init__(dims_in, dims_c, clamp, clamp_activation, split_len=split_len)
368 Записывает в self.subnet1 значение subnet_constructor(self.split_len1 + self.condition_length, self.split_len2 * 2)
369 Записывает в self.subnet2 значение subnet_constructor(self.split_len2 + self.condition_length, self.split_len1 * 2)
```

<a id="sym-2112506"></a>

## _coupling1

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/coupling_layers.py, строка 371 · function

```
_coupling1(self, x1, u2, rev=False)
```

AST · строки 371–392

```
382 Записывает в a2 значение self.subnet2(u2)
383 Записывает в s2, t2 значение a2[:, :self.split_len1], a2[:, self.split_len1:]
384 Записывает в s2 значение self.clamp * self.f_clamp(s2)
385 Обновляет s2 операцией -= с s2.mean(1, keepdim=True)
387 Если rev
388   Записывает в y1 значение (x1 - t2) * torch.exp(-s2)
389   Возвращает y1, 0.
390 Иначе
391   Записывает в y1 значение torch.exp(s2) * x1 + t2
392   Возвращает y1, 0.
```

<a id="sym-2112507"></a>

## _coupling2

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/coupling_layers.py, строка 394 · function

```
_coupling2(self, x2, u1, rev=False)
```

AST · строки 394–405

```
395 Записывает в a1 значение self.subnet1(u1)
396 Записывает в s1, t1 значение a1[:, :self.split_len2], a1[:, self.split_len2:]
397 Записывает в s1 значение self.clamp * self.f_clamp(s1)
398 Обновляет s1 операцией -= с s1.mean(1, keepdim=True)
400 Если rev
401   Записывает в y2 значение (x2 - t1) * torch.exp(-s1)
402   Возвращает y2, 0.
403 Иначе
404   Записывает в y2 значение torch.exp(s1) * x2 + t1
405   Возвращает y2, 0.
```

<a id="sym-2112508"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/coupling_layers.py, строка 414 · function

```
__init__(self, dims_in, dims_c=[], subnet_constructor: Callable = None, clamp: float = 2., clamp_activation: Union[str, Callable] = "ATAN", split_len: Union[float, int] = 0.5)
```

AST · строки 414–439

```
419 Операция — '''
    Additional args in docstring of base class.

    Args:
      subnet_constructor: function or class, with signature
        constructor(dims_in, dims_out).  The result should be a torch
        nn.Module, that takes dims_in input channels, and dims_out output
        channels. See tutorial for examples. One subnetwork will be
        initialized in the block.
      clamp: Soft clamping for the multiplicative component. The
        amplification or attenuation of each input dimension can be at most
        exp(±clamp).
      clamp_activation: Function to perform the clamping. String values
        "ATAN", "TANH", and "SIGMOID" are recognized, or a function of
        object can be passed. TANH behaves like the original realNVP paper.
        A custom function should take tensors and map -inf to -1 and +inf to +1.
    '''
437 Вызывает super().__init__(dims_in, dims_c, clamp, clamp_activation, split_len=split_len)
439 Записывает в self.subnet значение subnet_constructor(self.split_len1 + self.condition_length, 2 * self.split_len2)
```

<a id="sym-2112509"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/coupling_layers.py, строка 441 · function

```
forward(self, x, c=[], rev=False, jac=True)
```

AST · строки 441–463

```
442 Записывает в x1, x2 значение torch.split(x[0], [self.split_len1, self.split_len2], dim=1)
443 Записывает в x1_c значение torch.cat([x1, *c], 1) if self.conditional else x1
452 Записывает в a значение self.subnet(x1_c)
453 Записывает в s, t значение a[:, :self.split_len2], a[:, self.split_len2:]
454 Записывает в s значение self.clamp * self.f_clamp(s)
455 Записывает в j значение torch.sum(s, dim=tuple(range(1, self.ndims + 1)))
457 Если rev
458   Записывает в y2 значение (x2 - t) * torch.exp(-s)
459   Обновляет j операцией *= с -1
460 Иначе
461   Записывает в y2 значение x2 * torch.exp(s) + t
463 Возвращает (torch.cat((x1, y2), 1),), j
```

<a id="sym-2112510"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/coupling_layers.py, строка 472 · function

```
__init__(self, dims_in, dims_c=[], subnet_constructor: Callable = None, clamp: float = 2., clamp_activation: Union[str, Callable] = "ATAN", split_len: Union[float, int] = 0.5)
```

AST · строки 472–501

```
477 Операция — '''
    Additional args in docstring of base class.

    Args:
      subnet_constructor: function or class, with signature
        constructor(dims_in, dims_out).  The result should be a torch
        nn.Module, that takes dims_in input channels, and dims_out output
        channels. See tutorial for examples. One subnetwork will be
        initialized in the block.
      clamp: Soft clamping for the multiplicative component. The
        amplification or attenuation of each input dimension can be at most
        exp(±clamp).
      clamp_activation: Function to perform the clamping. String values
        "ATAN", "TANH", and "SIGMOID" are recognized, or a function of
        object can be passed. TANH behaves like the original realNVP paper.
        A custom function should take tensors and map -inf to -1 and +inf to +1.
    '''
495 Вызывает super().__init__(dims_in, dims_c, clamp, clamp_activation, split_len=split_len)
498 Если not self.conditional
499   Выбрасывает исключение — raise ValueError("ConditionalAffineTransform must have a condition")
501 Записывает в self.subnet значение subnet_constructor(self.condition_length, 2 * self.channels)
```

<a id="sym-2112511"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/coupling_layers.py, строка 503 · function

```
forward(self, x, c=[], rev=False, jac=True)
```

AST · строки 503–528

```
504 Если len(c) > 1
505   Записывает в cond значение torch.cat(c, 1)
506 Иначе
507   Записывает в cond значение c[0]
518 Записывает в a значение self.subnet(cond)
519 Записывает в s, t значение a[:, :self.channels], a[:, self.channels:]
520 Записывает в s значение self.clamp * self.f_clamp(s)
521 Записывает в j значение torch.sum(s, dim=tuple(range(1, self.ndims + 1)))
523 Если rev
524   Записывает в y значение (x[0] - t) * torch.exp(-s)
525   Возвращает (y,), -j
526 Иначе
527   Записывает в y значение torch.exp(s) * x[0] + t
528   Возвращает (y,), j
```

<a id="sym-2112512"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/fixed_transforms.py, строка 15 · function

```
__init__(self, dims_in, dims_c=None, seed: Union[int, None] = None)
```

AST · строки 15–35

```
16 Операция — '''Additional args in docstring of base class FrEIA.modules.InvertibleModule.

    Args:
      seed: Int seed for the permutation (numpy is used for RNG). If seed is
        None, do not reseed RNG.
    '''
22 Вызывает super().__init__(dims_in, dims_c)
24 Записывает в self.in_channels значение dims_in[0][0]
26 Если seed is not None
27   Вызывает np.random.seed(seed)
28 Записывает в self.perm значение np.random.permutation(self.in_channels)
30 Записывает в self.perm_inv значение np.zeros_like(self.perm)
31 Цикл — for i, p in enumerate(self.perm)
32   Записывает в self.perm_inv[p] значение i
34 Записывает в self.perm значение nn.Parameter(torch.LongTensor(self.perm), requires_grad=False)
35 Записывает в self.perm_inv значение nn.Parameter(torch.LongTensor(self.perm_inv), requires_grad=False)
```

<a id="sym-2112513"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/fixed_transforms.py, строка 37 · function

```
forward(self, x, rev=False, jac=True)
```

AST · строки 37–41

```
38 Если not rev
39   Возвращает [x[0][:, self.perm]], 0.
40 Иначе
41   Возвращает [x[0][:, self.perm_inv]], 0.
```

<a id="sym-2112514"></a>

## output_dims

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/fixed_transforms.py, строка 43 · function

```
output_dims(self, input_dims)
```

AST · строки 43–46

```
44 Если len(input_dims) != 1
45   Выбрасывает исключение — raise ValueError(f"{self.__class__.__name__} can only use 1 input")
46 Возвращает input_dims
```

<a id="sym-2112515"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/fixed_transforms.py, строка 54 · function

```
__init__(self, dims_in, dims_c=None, M: torch.Tensor = None, b: Union[None, torch.Tensor] = None)
```

AST · строки 54–78

```
56 Операция — '''Additional args in docstring of base class FrEIA.modules.InvertibleModule.

    Args:
      M: Square, invertible matrix, with which each input is multiplied. Shape ``(d, d)``.
      b: Optional vector which is added element-wise. Shape ``(d,)``.
    '''
62 Вызывает super().__init__(dims_in, dims_c)
67 Если M is None
68   Выбрасывает исключение — raise ValueError("Need to specify the M argument, the matrix to be multiplied.")
70 Вызывает self.register_buffer("M", M.t())
71 Вызывает self.register_buffer("M_inv", M.t().inverse())
73 Если b is None
74   Вызывает self.register_buffer("b", torch.tensor(0.))
75 Иначе
76   Вызывает self.register_buffer("b", b.unsqueeze(0))
78 Вызывает self.register_buffer("logDetM", torch.slogdet(M)[1])
```

<a id="sym-2112516"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/fixed_transforms.py, строка 80 · function

```
forward(self, x, rev=False, jac=True)
```

AST · строки 80–87

```
81 Записывает в j значение self.logDetM.expand(x[0].shape[0])
82 Если not rev
83   Записывает в out значение x[0].mm(self.M) + self.b
84   Возвращает (out,), j
85 Иначе
86   Записывает в out значение (x[0] - self.b).mm(self.M_inv)
87   Возвращает (out,), -j
```

<a id="sym-2112517"></a>

## output_dims

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/fixed_transforms.py, строка 89 · function

```
output_dims(self, input_dims)
```

AST · строки 89–92

```
90 Если len(input_dims) != 1
91   Выбрасывает исключение — raise ValueError(f"{self.__class__.__name__} can only use 1 input")
92 Возвращает input_dims
```

<a id="sym-2112518"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/fixed_transforms.py, строка 100 · function

```
__init__(self, dims_in, dims_c=None, M: torch.Tensor = None)
```

AST · строки 100–116

```
101 Операция — '''Additional args in docstring of base class FrEIA.modules.InvertibleModule.

    Args:
      M: Square, invertible matrix, with which each input is multiplied. Shape ``(d, d)``.
    '''
106 Вызывает super().__init__(dims_in, dims_c)
111 Если M is None
112   Выбрасывает исключение — raise ValueError("Need to specify the M argument, the matrix to be multiplied.")
114 Записывает в self.M значение nn.Parameter(M.t().view(*M.shape, 1, 1), requires_grad=False)
115 Записывает в self.M_inv значение nn.Parameter(M.t().inverse().view(*M.shape, 1, 1), requires_grad=False)
116 Записывает в self.logDetM значение nn.Parameter(torch.slogdet(M)[1], requires_grad=False)
```

<a id="sym-2112519"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/fixed_transforms.py, строка 118 · function

```
forward(self, x, rev=False, jac=True)
```

AST · строки 118–125

```
119 Записывает в n_pixels значение x[0][0, 0].numel()
120 Записывает в j значение self.logDetM * n_pixels
122 Если not rev
123   Возвращает (F.conv2d(x[0], self.M),), j
124 Иначе
125   Возвращает (F.conv2d(x[0], self.M_inv),), -j
```

<a id="sym-2112520"></a>

## output_dims

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/fixed_transforms.py, строка 127 · function

```
output_dims(self, input_dims)
```

AST · строки 127–133

```
128 Операция — '''See base class for docstring'''
129 Если len(input_dims) != 1
130   Выбрасывает исключение — raise ValueError(f"{self.__class__.__name__} can only use 1 input")
131 Если len(input_dims[0]) != 3
132   Выбрасывает исключение — raise ValueError(f"{self.__class__.__name__} requires 3D input (channels, height, width)")
133 Возвращает input_dims
```

<a id="sym-2112521"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/fixed_transforms.py, строка 153 · function

```
__init__(self, dims_in, **kwargs)
```

AST · строки 153–154

```
154 Вызывает super().__init__(dims_in, **kwargs)
```

<a id="sym-2112522"></a>

## output_dims

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/fixed_transforms.py, строка 156 · function

```
output_dims(self, dims_in)
```

AST · строки 156–157

```
157 Возвращает dims_in
```

<a id="sym-2112523"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/fixed_transforms.py, строка 159 · function

```
Tuple[Tuple[torch.Tensor],torch.Tensor] forward(self, x_or_z: Iterable[torch.Tensor], c: Iterable[torch.Tensor] = None, rev: bool = False, jac: bool = True)
```

AST · строки 159–182

```
162 Записывает в x_or_z значение x_or_z[0]
163 Если not rev
165   Записывает в result значение 1 / (1 + torch.exp(-x_or_z))
166 Иначе
169   Записывает в result значение torch.log(x_or_z / (1 - x_or_z))
170 Если not jac
171   Возвращает (result, )
174 Записывает в _input значение result if rev else x_or_z
176 Записывает в logJ значение torch.log(1 / ((1 + torch.exp(_input)) * (1 + torch.exp(-_input))))
178 Записывает в detLogJ значение logJ.sum(1)
179 Если not rev
180   Возвращает ((result, ), detLogJ)
181 Иначе
182   Возвращает ((result, ), -detLogJ)
```

<a id="sym-2112524"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/gaussian_mixture.py, строка 23 · function

```
__init__(self, dims_in, dims_c)
```

AST · строки 23–29

```
24 Вызывает super().__init__(dims_in, dims_c)
26 Записывает в self.x_dims значение dims_in[0][0]
28 Записывает в self.mask_upper значение (torch.triu(torch.ones(self.x_dims, self.x_dims), diagonal=1) == 1)
29 Записывает в self.mask_diagonal значение torch.eye(self.x_dims, self.x_dims).bool()
```

<a id="sym-2112525"></a>

## pick_mixture_component

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/gaussian_mixture.py, строка 33 · function

```
pick_mixture_component(w, seed=None)
```

AST · строки 33–51

```
34 Операция — '''Randomly choose mixture component indices with probability given by
    the component weights w. Works on batches of component weights.

    w:      Weights of the mixture components, must be positive and sum to one
    seed:   Optional RNG seed for consistent decisions'''
40 Записывает в w_thresholds значение torch.cumsum(w, dim=1)
42 Записывает в rng значение torch.Generator(device=w.device)
43 Если isinstance(seed, int)
44   Записывает в rng значение rng.manual_seed(seed)
45 Иначе
46   Вызывает rng.seed()
48 Записывает в u значение torch.rand(w.shape[0], 1, device=w.device, generator=rng)
49 Записывает в indices значение torch.sum(u > w_thresholds, dim=1).int()
51 Возвращает indices
```

<a id="sym-2112526"></a>

## normalize_weights

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/gaussian_mixture.py, строка 55 · function

```
normalize_weights(w)
```

AST · строки 55–62

```
56 Операция — '''Apply softmax to ensure component weights are positive and sum to
    one. Works on batches of component weights.

    w:  Unnormalized weights for Gaussian mixture components, must be of
        size [batch_size, n_components]'''
62 Возвращает F.softmax(w - w.max(), dim=-1)
```

<a id="sym-2112527"></a>

## nll_loss

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/gaussian_mixture.py, строка 66 · function

```
nll_loss(w, z, log_jacobian)
```

AST · строки 66–76

```
67 Операция — '''Negative log-likelihood loss for training a Mixture Density Network.

    w:              Mixture component weights, must be positive and sum to
                    one. Tensor must be of size [batch_size, n_components].
    z:              Latent codes for all mixture components. Tensor must be
                    of size [batch, n_components, n_dims].
    log_jacobian:   Jacobian log-determinants for each precision matrix.
                    Tensor size must be [batch_size, n_components].'''
76 Возвращает -((-0.5 * (z**2).sum(dim=-1) + log_jacobian).exp() * w).sum(dim=-1).log()
```

<a id="sym-2112528"></a>

## nll_upper_bound

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/gaussian_mixture.py, строка 80 · function

```
nll_upper_bound(w, z, log_jacobian)
```

AST · строки 80–91

```
81 Операция — '''Numerically more stable upper bound of the negative log-likelihood
    loss for training a Mixture Density Network.

    w:              Mixture component weights, must be positive and sum to
                    one. Tensor must be of size [batch_size, n_components].
    z:              Latent codes for all mixture components. Tensor must be
                    of size [batch, n_components, n_dims].
    log_jacobian:   Jacobian log-determinants for each precision matrix.
                    Tensor size must be [batch_size, n_components].'''
91 Возвращает -(w.log() - 0.5 * (z**2).sum(dim=-1) + log_jacobian).sum(dim=-1)
```

<a id="sym-2112529"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/gaussian_mixture.py, строка 94 · function

```
forward(self, x, c, rev=False, jac=True)
```

AST · строки 94–170

```
95 Операция — '''Map between data distribution and standard normal latent distribution
    of mixture components or entire mixture, in an invertible way.

    x:  Data during forward pass or latent codes during backward pass. Size
        must be [batch_size, n_dims] if component indices i are specified
        and should be [batch_size, n_components, n_dims] if not.

    The conditional input c must be a list [w, mu, U, i] of parameters for
    the Gaussian mixture model with the following properties:

    w:  Weights of the mixture components, must be positive and sum to one
        and have size [batch_size, n_components].
    mu: Means of the mixture components, must have size [batch_size,
        n_components, n_dims].
    U:  Entries for the (upper triangular) Cholesky factors for the
        precision matrices of the mixture components. These are needed to
        parameterize the covariance of the mixture components and must have
        size [batch_size, n_components, n_dims * (n_dims + 1) / 2].
    i:  Tensor of component indices (size [batch_size]), or a single integer
        to be used as random number generator seed for component selection,
        or None to indicate that all mixture components are modelled.'''
116 Операция — assert len(x) == 1, f"GaussianMixtureModel got {len(x)} inputs, but " \ f"only one is allowed."
118 Записывает в x значение x[0]
121 Записывает в w, mu, U_entries, i значение c
122 Записывает в batch_size, n_components значение w.shape
125 Записывает в U значение torch.zeros(batch_size, n_components, self.x_dims, self.x_dims, device=x.device, dtype=U_entries.dtype)
127 Записывает в U[self.mask_upper.expand(batch_size,n_components,-1,-1)] значение U_entries[:,:,self.x_dims:].reshape(-1)
129 Записывает в U[self.mask_diagonal.expand(batch_size,n_components,-1,-1)] значение U_entries[:,:,:self.x_dims].exp().reshape(-1)
132 Если i is None
133   Записывает в fixed_components значение False
134 Иначе
135   Записывает в fixed_components значение True
136   Если not isinstance(i, torch.Tensor)
137     Записывает в i значение self.pick_mixture_component(w, seed=i)
139 Если jac
142   Если fixed_components
144     Записывает в j значение torch.stack([U_entries[b, i[b], :self.x_dims].sum(dim=-1) for b in range(batch_size)])
145   Иначе
147     Записывает в j значение U_entries[:, :, :self.x_dims].sum(dim=-1)
149   Если rev
150     Обновляет j операцией *= с -1
151 Иначе
152   Записывает в j значение None
155 Если not rev
156   Если fixed_components
158     Возвращает [torch.stack([torch.matmul(U[b,i[b],:,:], x[b,:] - mu[b,i[b],:]) for b in range(batch_size)])], j
159   Иначе
161     Если len(x.shape) < 3
162       Записывает в x значение x[:,None,:]
163     Возвращает [torch.matmul(U, (x - mu)[...,None])[...,0]], j
164 Иначе
165   Если fixed_components
167     Возвращает [torch.stack([mu[b,i[b],:] + torch.matmul(torch.inverse(U[b,i[b],:,:]), x[b,:]) for b in range(batch_size)])], j
168   Иначе
170     Возвращает [torch.matmul(torch.inverse(U), x[...,None])[...,0] + mu], j
```

<a id="sym-2112530"></a>

## output_dims

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/gaussian_mixture.py, строка 172 · function

```
output_dims(self, input_dims)
```

AST · строки 172–174

```
173 Операция — assert len(input_dims) == 1, "Can only use 1 input"
174 Возвращает input_dims
```

<a id="sym-2112531"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/graph_topology.py, строка 18 · function

```
__init__(self, dims_in: Sequence[Sequence[int]], section_sizes: Union[int, Sequence[int]] = None, n_sections: int = 2, dim: int = 0, )
```

AST · строки 18–72

```
24 Операция — """Inits the Split module with the attributes described above and
    checks that split sizes and dimensionality are compatible.

    Args:
      dims_in:
        A list of tuples containing the non-batch dimensionality of all
        incoming tensors. Handled automatically during compute graph setup.
        Split only takes one input tensor.
      section_sizes:
        If set, takes precedence over ``n_sections`` and behaves like the
        argument in torch.split(), except when a list of section sizes is given
        that doesn't add up to the size of ``dim``, an additional split section is
        created to take the slack. Defaults to None.
      n_sections:
        If ``section_sizes`` is None, the tensor is split into ``n_sections``
        parts of equal size or close to it. This mode behaves like
        ``numpy.array_split()``. Defaults to 2, i.e. splitting the data into two
        equal halves.
      dim:
        Index of the dimension along which to split, not counting the batch
        dimension. Defaults to 0, i.e. the channel dimension in structured data.
    """
46 Вызывает super().__init__(dims_in)
49 Операция — assert len(dims_in) == 1, "Split layer takes exactly one input tensor"
50 Операция — assert len(dims_in[0]) >= dim, "Split dimension index out of range"
51 Записывает в self.dim значение dim
52 Записывает в l_dim значение dims_in[0][dim]
54 Если section_sizes is None
55   Операция — assert 2 <= n_sections, "'n_sections' must be a least 2"
56   Если l_dim % n_sections != 0
57     Вызывает warnings.warn('Split will create sections of unequal size')
58   Записывает в self.split_size_or_sections значение ( [l_dim//n_sections + 1] * (l_dim%n_sections) + [l_dim//n_sections] * (n_sections - l_dim%n_sections))
61 Иначе
62   Если isinstance(section_sizes, int)
63     Операция — assert section_sizes < l_dim, "'section_sizes' too large"
64     Записывает в section_sizes значение [section_sizes, l_dim - section_sizes]
65   Иначе
66     Операция — assert isinstance(section_sizes, (list, tuple)), \ "'section_sizes' must be either int or list/tuple of int"
68     Операция — assert sum(section_sizes) <= l_dim, "'section_sizes' too large"
69     Если sum(section_sizes) < l_dim
70       Вызывает warnings.warn("'section_sizes' too small, adding additional section")
71       Записывает в section_sizes значение list(section_sizes) + [l_dim - sum(section_sizes)]
72   Записывает в self.split_size_or_sections значение section_sizes
```

<a id="sym-2112532"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/graph_topology.py, строка 74 · function

```
forward(self, x, rev=False, jac=True)
```

AST · строки 74–81

```
75 Операция — """See super class InvertibleModule.
    Jacobian log-det of splitting is always zero."""
77 Если rev
78   Возвращает [torch.cat(x, dim=self.dim+1)], 0
79 Иначе
80   Возвращает torch.split(x[0], self.split_size_or_sections, dim=self.dim+1), 0
```

<a id="sym-2112533"></a>

## output_dims

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/graph_topology.py, строка 83 · function

```
output_dims(self, input_dims)
```

AST · строки 83–89

```
84 Операция — """See super class InvertibleModule."""
85 Операция — assert len(input_dims) == 1, "Split layer takes exactly one input tensor"
87 Возвращает [tuple(input_dims[0][j] if (j != self.dim) else section_size for j in range(len(input_dims[0]))) for section_size in self.split_size_or_sections]
```

<a id="sym-2112534"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/graph_topology.py, строка 99 · function

```
__init__(self, dims_in: Sequence[Sequence[int]], dim: int = 0, )
```

AST · строки 99–134

```
103 Операция — """Inits the Concat module with the attributes described above and
    checks that all dimensions are compatible.

    Args:
      dims_in:
        A list of tuples containing the non-batch dimensionality of all
        incoming tensors. Handled automatically during compute graph setup.
        Dimensionality of incoming tensors must be identical, except in the
        merge dimension ``dim``. Concat only makes sense with multiple input
        tensors.
      dim:
        Index of the dimension along which to concatenate, not counting the
        batch dimension. Defaults to 0, i.e. the channel dimension in structured
        data.
    """
118 Вызывает super().__init__(dims_in)
119 Операция — assert len(dims_in) > 1, ("Concatenation only makes sense for " "multiple inputs")
121 Операция — assert len(dims_in[0]) >= dim, "Merge dimension index out of range"
122 Операция — assert all(len(dims_in[i]) == len(dims_in[0]) for i in range(len(dims_in))), ( "All input tensors must have same number of " "dimensions" )
127 Операция — assert all(dims_in[i][j] == dims_in[0][j] for i in range(len(dims_in)) for j in range(len(dims_in[i])) if j != dim), ( "All input tensor dimensions except merge " "dimension must be identical" )
132 Записывает в self.dim значение dim
133 Записывает в self.split_size_or_sections значение [dims_in[i][dim] for i in range(len(dims_in))]
```

<a id="sym-2112535"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/graph_topology.py, строка 136 · function

```
forward(self, x, rev=False, jac=True)
```

AST · строки 136–143

```
137 Операция — """See super class InvertibleModule.
    Jacobian log-det of concatenation is always zero."""
139 Если rev
140   Возвращает torch.split(x[0], self.split_size_or_sections, dim=self.dim+1), 0
142 Иначе
143   Возвращает [torch.cat(x, dim=self.dim+1)], 0
```

<a id="sym-2112536"></a>

## output_dims

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/graph_topology.py, строка 145 · function

```
output_dims(self, input_dims)
```

AST · строки 145–152

```
146 Операция — """See super class InvertibleModule."""
147 Операция — assert len(input_dims) > 1, ("Concatenation only makes sense for " "multiple inputs")
149 Записывает в output_dims значение deepcopy(list(input_dims[0]))
150 Записывает в output_dims[self.dim] значение sum(input_dim[self.dim] for input_dim in input_dims)
152 Возвращает [tuple(output_dims)]
```

<a id="sym-2112537"></a>

## _deprecated_by

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/graph_topology.py, строка 155 · function

```
_deprecated_by(orig_class)
```

AST · строки 155–163

```
156 Вложенное определение — class deprecated_class(orig_class):
163 Возвращает deprecated_class
```

<a id="sym-2112538"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/graph_topology.py, строка 157 · function

```
__init__(self, *args, **kwargs)
```

AST · строки 157–161

```
158 Вызывает warnings.warn(F"{self.__class__.__name__} is deprecated and will be removed in the public release. " F"Use {orig_class.__name__} instead.", DeprecationWarning)
161 Вызывает super().__init__(*args, **kwargs)
```

<a id="sym-2112539"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/inv_auto_layers.py, строка 29 · function

```
__init__(self, dims_in, dims_c=None, init_pos: float = 2.0, init_neg: float = 0.5, learnable: bool = True)
```

AST · строки 29–52

```
30 Операция — '''
    Args:
      init_pos: The initial slope for the positive half of the activation. Must be > 0.
        Note that the initial value accounts for the exp-activation, meaning
        :math:`\\exp(\\alpha_+) =` ``init_pos``.
      init_pos: The initial slope for the negative half of the activation. Must be > 0.
        The initial value accounts for the exp-activation the same as init_pos.
      learnable: If False, the slopes are fixed at their initial value, and not learned.
    '''
39 Вызывает super().__init__(dims_in, dims_c)
40 Записывает в self.tensor_rank значение len(dims_in[0])
42 Записывает в self.alpha_pos значение np.log(init_pos) * torch.ones(dims_in[0][0])
43 Записывает в self.alpha_pos значение self.alpha_pos.view(1, -1, *([1] * (self.tensor_rank - 1)))
44 Записывает в self.alpha_pos значение nn.Parameter(self.alpha_pos)
46 Записывает в self.alpha_neg значение np.log(init_neg) * torch.ones(dims_in[0][0])
47 Записывает в self.alpha_neg значение self.alpha_neg.view(1, -1, *([1] * (self.tensor_rank - 1)))
48 Записывает в self.alpha_neg значение nn.Parameter(self.alpha_neg)
50 Если not learnable
51   Записывает в self.alpha_pos.requires_grad значение False
52   Записывает в self.alpha_neg.requires_grad значение False
```

<a id="sym-2112540"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/inv_auto_layers.py, строка 54 · function

```
forward(self, x, rev=False, jac=True)
```

AST · строки 54–65

```
56 Записывает в log_slope значение self.alpha_pos + 0.5 * (self.alpha_neg - self.alpha_pos) * (1 - x[0].sign())
57 Если rev
58   Обновляет log_slope операцией *= с -1
60 Если jac
61   Записывает в j значение torch.sum(log_slope, dim=tuple(range(1, self.tensor_rank + 1)))
62 Иначе
63   Записывает в j значение None
65 Возвращает [x[0] * torch.exp(log_slope)], j
```

<a id="sym-2112541"></a>

## output_dims

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/inv_auto_layers.py, строка 67 · function

```
output_dims(self, input_dims)
```

AST · строки 67–70

```
68 Если len(input_dims) != 1
69   Выбрасывает исключение — raise ValueError(f"{self.__class__.__name__} can only use 1 input")
70 Возвращает input_dims
```

<a id="sym-2112542"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/inv_auto_layers.py, строка 90 · function

```
__init__(self, dims_in, dims_c=None, slope_init=2.0, learnable=True)
```

AST · строки 90–104

```
91 Операция — '''
    Args:
      slope_init: The initial value of the slope on the positive side.
        Accounts for the exp-activation, i.e. :math:`\\exp(\\alpha) =` ``slope_init``.
      learnable: If False, the slopes are fixed at their initial value, and not learned.
    '''
97 Вызывает super().__init__(dims_in, dims_c)
99 Записывает в self.tensor_rank значение len(dims_in[0])
100 Записывает в self.alpha значение np.log(slope_init) * torch.ones(1, dims_in[0][0], *([1] * (len(dims_in[0]) - 1)))
101 Записывает в self.alpha значение nn.Parameter(self.alpha)
103 Если not learnable
104   Записывает в self.alpha.requires_grad значение False
```

<a id="sym-2112543"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/inv_auto_layers.py, строка 106 · function

```
forward(self, x, rev=False, jac=True)
```

AST · строки 106–116

```
107 Записывает в log_slope значение self.alpha * x[0].sign()
108 Если rev
109   Обновляет log_slope операцией *= с -1
111 Если jac
112   Записывает в j значение torch.sum(log_slope, dim=tuple(range(1, self.tensor_rank + 1)))
113 Иначе
114   Записывает в j значение None
116 Возвращает [x[0] * torch.exp(log_slope)], j
```

<a id="sym-2112544"></a>

## output_dims

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/inv_auto_layers.py, строка 118 · function

```
output_dims(self, input_dims)
```

AST · строки 118–121

```
119 Если len(input_dims) != 1
120   Выбрасывает исключение — raise ValueError(f"{self.__class__.__name__} can only use 1 input")
121 Возвращает input_dims
```

<a id="sym-2112545"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/inv_auto_layers.py, строка 125 · function

```
__init__(self, *args, **kwargs)
```

AST · строки 125–127

```
126 Вызывает super().__init__(*args, **kwargs)
127 Вызывает warnings.warn("Deprecated: please use InvAutoAct with the learnable=False argument.")
```

<a id="sym-2112546"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/inv_auto_layers.py, строка 141 · function

```
__init__(self, dims_in, dims_c=None, init_scale=1.0)
```

AST · строки 141–148

```
142 Операция — '''
    Args:
      init_scale: The initial scaling value. It accounts for the exp-activation, 
        i.e. :math:`\\exp(s) =` ``init_scale``.
    '''
147 Вызывает super().__init__(dims_in, dims_c)
148 Записывает в self.s значение nn.Parameter(np.log(init_scale) * torch.ones(1, *dims_in[0]))
```

<a id="sym-2112547"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/inv_auto_layers.py, строка 150 · function

```
forward(self, x, rev=False, jac=True)
```

AST · строки 150–162

```
152 Если rev
153   Записывает в scale значение -self.s
154 Иначе
155   Записывает в scale значение self.s
157 Если jac
158   Записывает в jac значение torch.sum(self.s).unsqueeze(0)
159 Иначе
160   Записывает в jac значение None
162 Возвращает [x[0] * torch.exp(scale)], jac
```

<a id="sym-2112548"></a>

## output_dims

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/inv_auto_layers.py, строка 164 · function

```
output_dims(self, input_dims)
```

AST · строки 164–167

```
165 Если len(input_dims) != 1
166   Выбрасывает исключение — raise ValueError(f"{self.__class__.__name__} can only use 1 input")
167 Возвращает input_dims
```

<a id="sym-2112549"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/inv_auto_layers.py, строка 177 · function

```
__init__(self, dims_in, dims_c=None, dims_out=None)
```

AST · строки 177–196

```
178 Операция — '''
    Args:
      dims_out: If None, the output dimenison equals the input dimenison.
        However, becuase InvAuto is only asymptotically invertible, there is
        no strict limitation to have the same number of input- and
        ouput-dimensions. If dims_out is an integer instead of None,
        that number of output dimensions is used.
    '''
186 Вызывает super().__init__(dims_in, dims_c)
187 Записывает в self.dims_in значение dims_in
188 Если dims_out is None
189   Записывает в self.dims_out значение dims_in[0][0]
190 Иначе
191   Записывает в self.dims_out значение dims_out
193 Записывает в self.weights значение nn.Parameter(np.sqrt(1. / self.dims_out) * torch.randn(self.dims_out, self.dims_in[0][0]))
194 Записывает в self.bias значение nn.Parameter(torch.randn(1, self.dims_out))
195 Вызывает print(self.weights.shape)
196 Вызывает print(self.bias.shape)
```

<a id="sym-2112550"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/inv_auto_layers.py, строка 198 · function

```
forward(self, x, rev=False, jac=True)
```

AST · строки 198–206

```
199 Если jac
200   Вызывает warnings.warn('Invertible Autoencoder layers do not have a tractable log-det-Jacobian. ' 'It approaches 0 at convergence, but the value may be incorrect duing training.')
203 Если not rev
204   Возвращает [f.linear(x[0], self.weights) + self.bias], 0.
205 Иначе
206   Возвращает [f.linear(x[0] - self.bias, self.weights.t())], 0.
```

<a id="sym-2112551"></a>

## output_dims

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/inv_auto_layers.py, строка 208 · function

```
output_dims(self, input_dims)
```

AST · строки 208–213

```
209 Если len(input_dims) != 1
210   Выбрасывает исключение — raise ValueError(f"{self.__class__.__name__} can only use 1 input")
211 Если len(input_dims[0]) != 1
212   Выбрасывает исключение — raise ValueError(f"{self.__class__.__name__} can only use flattened (1D) input")
213 Возвращает [(self.dims_out,)]
```

<a id="sym-2112552"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/inv_auto_layers.py, строка 224 · function

```
__init__(self, dims_in, dims_c=None, dims_out=None, kernel_size=3, padding=1)
```

AST · строки 224–251

```
225 Операция — '''
    Args:
      kernel_size: Spatial size of the convlution kernel.
      padding: Padding of the input. Choosing ``padding = kernel_size // 2`` retains
        the image shape between in- and output.
      dims_out: If None, the output dimenison equals the input dimenison.
        However, becuase InvAuto is only asymptotically invertible, there is
        no strict limitation to have the same number of input- and
        ouput-dimensions. Therefore dims_out can also be a tuple of length 3:
        (channels, width, height). The channels are the output channels of the
        convolution. The user is responsible for making the width and height match
        with the actual output, depending on kernel_size and padding.
    '''
239 Вызывает super().__init__(dims_in, dims_c)
240 Записывает в self.dims_in значение dims_in
242 Если dims_out is None
243   Записывает в self.dims_out значение dims_in[0]
244 Иначе
245   Записывает в self.dims_out значение dims_out
247 Записывает в self.kernel_size значение kernel_size
248 Записывает в self.padding значение padding
250 Записывает в self.conv2d значение nn.Conv2d(dims_in[0][0], self.dims_out[0], kernel_size=kernel_size, padding=padding, bias=False)
251 Записывает в self.bias значение nn.Parameter(torch.randn(1, self.dims_out[0], 1, 1))
```

<a id="sym-2112553"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/inv_auto_layers.py, строка 253 · function

```
forward(self, x, rev=False, jac=True)
```

AST · строки 253–265

```
254 Если jac
255   Вызывает warnings.warn('Invertible Autoencoder layers do not have a tractable log-det-Jacobian.' 'It approaches 0 at convergence, but the value may be incorrect duing training.')
258 Если not rev
259   Записывает в out значение self.conv2d(x[0])
260   Обновляет out операцией += с self.bias
261 Иначе
262   Записывает в out значение x[0] - self.bias
263   Записывает в out значение f.conv_transpose2d(out, self.conv2d.weight, bias=None, padding=self.padding)
265 Возвращает [out], 0.
```

<a id="sym-2112554"></a>

## output_dims

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/inv_auto_layers.py, строка 267 · function

```
output_dims(self, input_dims)
```

AST · строки 267–272

```
268 Если len(input_dims) != 1
269   Выбрасывает исключение — raise ValueError(f"{self.__class__.__name__} can only use 1 input")
270 Если len(input_dims[0]) != 3
271   Выбрасывает исключение — raise ValueError(f"{self.__class__.__name__} can only use image input (3D tensors)")
272 Возвращает [self.dims_out]
```

<a id="sym-2112555"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/inverse.py, строка 13 · function

```
__init__(self, module: InvertibleModule)
```

AST · строки 13–17

```
15 Записывает в input_dims значение output_dims_compatible(module)
16 Вызывает super().__init__(input_dims, module.dims_c)
17 Записывает в self.module значение module
```

<a id="sym-2112556"></a>

## force_tuple_output

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/inverse.py, строка 20 · function

```
force_tuple_output(self)
```

AST · строки 20–24

```
21 Защищённый блок — try
22   Возвращает self.module.force_tuple_output
23   Обработчик исключения — except AttributeError
24     Возвращает True
```

<a id="sym-2112557"></a>

## output_dims

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/inverse.py, строка 26 · function

```
List[Tuple[int]] output_dims(self, input_dims: List[Tuple[int]])
```

AST · строки 26–27

```
27 Возвращает self.module.dims_in
```

<a id="sym-2112558"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/inverse.py, строка 29 · function

```
Tuple[Tuple[Tensor],Tensor] forward(self, *args, rev: bool = False, **kwargs)
```

AST · строки 29–31

```
31 Возвращает self.module(*args, rev=not rev, **kwargs)
```

<a id="sym-2112559"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/invertible_resnet.py, строка 28 · function

```
__init__(self, dims_in, dims_c=None, init_data: torch.Tensor = None)
```

AST · строки 28–39

```
29 Вызывает super().__init__(dims_in, dims_c)
31 Вызывает self.register_buffer("is_initialized", torch.tensor(False))
33 Записывает в dims значение list(next(iter(dims_in)))
34 Записывает в dims[1:] значение [1] * len(dims[1:])
35 Записывает в self.log_scale значение nn.Parameter(torch.empty(1, *dims))
36 Записывает в self.loc значение nn.Parameter(torch.empty(1, *dims))
38 Если init_data is not None
39   Вызывает self.initialize(init_data)
```

<a id="sym-2112560"></a>

## scale

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/invertible_resnet.py, строка 42 · function

```
scale(self)
```

AST · строки 42–43

```
43 Возвращает torch.exp(self.log_scale)
```

<a id="sym-2112561"></a>

## initialize

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/invertible_resnet.py, строка 45 · function

```
initialize(self, batch: torch.Tensor)
```

AST · строки 45–63

```
46 Если batch.ndim != self.log_scale.ndim
47   Выбрасывает исключение — raise ValueError(f"Expected batch of dimension {self.log_scale.ndim}, but got {batch.ndim}.")
50 Записывает в dims значение [0] + list(range(2, batch.ndim))
52 Записывает в loc значение torch.mean(batch, dim=dims, keepdim=True)
53 Записывает в scale значение torch.std(batch, dim=dims, keepdim=True)
56 Если torch.any(torch.isclose(scale, torch.tensor(0.0)))
57   Выбрасывает исключение — raise ValueError("Failed to initialize ActNorm: One or more channels have zero standard deviation.")
60 Записывает в self.log_scale.data[:] значение torch.log(scale)
61 Записывает в self.loc.data[:] значение loc
63 Записывает в self.is_initialized.data значение torch.tensor(True)
```

<a id="sym-2112562"></a>

## output_dims

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/invertible_resnet.py, строка 65 · function

```
output_dims(self, input_dims)
```

AST · строки 65–67

```
66 Операция — assert len(input_dims) == 1, "Can only use one input"
67 Возвращает input_dims
```

<a id="sym-2112563"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/invertible_resnet.py, строка 69 · function

```
forward(self, x, c=None, rev=False, jac=True)
```

AST · строки 69–85

```
70 Если c is not None
71   Выбрасывает исключение — raise ValueError(f"{self.__class__.__name__} is unconditional.")
73 Записывает в x значение x[0]
75 Если not self.is_initialized
76   Вызывает self.initialize(x)
78 Если not rev
79   Записывает в out значение (x - self.loc) / self.scale
80   Записывает в log_jac_det значение -utils.sum_except_batch(self.log_scale) * torch.prod(torch.tensor(x.shape[2:]).float())
81 Иначе
82   Записывает в out значение self.scale * x + self.loc
83   Записывает в log_jac_det значение utils.sum_except_batch(self.log_scale) * torch.prod(torch.tensor(x.shape[2:]).float())
85 Возвращает (out,), log_jac_det
```

<a id="sym-2112564"></a>

## load_state_dict

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/invertible_resnet.py, строка 87 · function

```
load_state_dict(self, state_dict, strict=True)
```

AST · строки 87–101

```
88 Если list(state_dict.keys()) == ["scale", "bias"]
89   Если strict
90     Вызывает warnings.warn(DeprecationWarning(f"Parameter names in {self.__class__.__name__} have changed. " f"Converting state_dict to new format. " f"Please overwrite your old state_dicts."))
95   Записывает в state_dict значение { "log_scale": -state_dict["scale"], "loc": -(torch.exp(-state_dict["scale"]) * state_dict["bias"]), "is_initialized": torch.tensor(True), }
101 Возвращает super().load_state_dict(state_dict, strict)
```

<a id="sym-2112565"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/invertible_resnet.py, строка 110 · function

```
__init__(self, dims_in, dims_c=[], internal_size=None, n_internal_layers=1, jacobian_iterations=20, hutchinson_samples=1, fixed_point_iterations=50, lipschitz_iterations=10, lipschitz_batchsize=10, spectral_norm_max=0.8)
```

AST · строки 110–150

```
120 Вызывает super().__init__(dims_in, dims_c)
122 Если internal_size
123   Записывает в self.internal_size значение internal_size
124 Иначе
125   Записывает в self.internal_size значение 2 * dims_in[0][0]
126 Записывает в self.n_internal_layers значение n_internal_layers
127 Записывает в self.jacobian_iterations значение jacobian_iterations
128 Записывает в self.hutchinson_samples значение hutchinson_samples
129 Записывает в self.fixed_point_iterations значение fixed_point_iterations
130 Записывает в self.lipschitz_iterations значение lipschitz_iterations
131 Записывает в self.lipschitz_batchsize значение lipschitz_batchsize
132 Записывает в self.spectral_norm_max значение spectral_norm_max
133 Операция — assert 0 < spectral_norm_max <= 1, "spectral_norm_max must be in (0,1]."
135 Записывает в self.dims_in значение dims_in[0]
136 Если len(self.dims_in) == 1
138   Записывает в self.layers значение [nn.Linear(self.dims_in[0], self.internal_size),]
139   Цикл — for i in range(self.n_internal_layers)
140     Вызывает self.layers.append(nn.Linear(self.internal_size, self.internal_size))
141   Вызывает self.layers.append(nn.Linear(self.internal_size, self.dims_in[0]))
142 Иначе
144   Записывает в self.layers значение [nn.Conv2d(self.dims_in[0], self.internal_size, 3, padding=1),]
145   Цикл — for i in range(self.n_internal_layers)
146     Вызывает self.layers.append(nn.Conv2d(self.internal_size, self.internal_size, 3, padding=1))
147   Вызывает self.layers.append(nn.Conv2d(self.internal_size, self.dims_in[0], 3, padding=1))
148 Записывает в elus значение [nn.ELU() for i in range(len(self.layers))]
149 Записывает в module_list значение sum(zip(self.layers, elus), ())[:-1]
150 Записывает в self.residual значение nn.Sequential(*module_list)
```

<a id="sym-2112566"></a>

## lipschitz_correction

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/invertible_resnet.py, строка 153 · function

```
lipschitz_correction(self)
```

AST · строки 153–176

```
154 В контексте — with torch.no_grad(): # Power method to approximate spectral norm # Following https://arxiv.org/pdf/1804.04368.pdf
157   Цикл — for i in range(len(self.layers))
158     Записывает в W значение self.layers[i].weight
159     Записывает в x значение torch.randn(self.lipschitz_batchsize, W.shape[1], *self.dims_in[1:], device=W.device)
161     Если len(self.dims_in) == 1
163       Цикл — for j in range(self.lipschitz_iterations)
164         Записывает в x значение W.t().matmul(W.matmul(x.unsqueeze(-1))).squeeze(-1)
165       Записывает в spectral_norm значение (torch.norm(W.matmul(x.unsqueeze(-1)).squeeze(-1), dim=1) /\ torch.norm(x, dim=1)).max()
167     Иначе
169       Цикл — for j in range(self.lipschitz_iterations)
170         Записывает в x значение conv2d(x, W)
171         Записывает в x значение conv_transpose2d(x, W)
172       Записывает в spectral_norm значение (torch.norm(conv2d(x, W).view(self.lipschitz_batchsize, -1), dim=1) /\ torch.norm(x.view(self.lipschitz_batchsize, -1), dim=1)).max()
175     Если spectral_norm > self.spectral_norm_max
176       Обновляет self.layers[i].weight.data операцией *= с self.spectral_norm_max / spectral_norm
```

<a id="sym-2112567"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/invertible_resnet.py, строка 179 · function

```
forward(self, x, c=[], rev=False, jac=True)
```

AST · строки 179–194

```
180 Если jac
181   Записывает в jac значение self._jacobian(x, c, rev=rev)
182 Иначе
183   Записывает в jac значение None
185 Если not rev
186   Возвращает [x[0] + self.residual(x[0])], jac
187 Иначе
189   Записывает в y значение x[0]
190   В контексте — with torch.no_grad()
191     Записывает в x_hat значение x[0]
192     Цикл — for i in range(self.fixed_point_iterations)
193       Записывает в x_hat значение y - self.residual(x_hat)
194   Возвращает [y - self.residual(x_hat.detach())], jac
```

<a id="sym-2112568"></a>

## _jacobian

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/invertible_resnet.py, строка 197 · function

```
_jacobian(self, x, c=[], rev=False)
```

AST · строки 197–244

```
198 Если rev
199   Возвращает -self._jacobian(x, c=c)
202 Записывает в batch_size значение x[0].shape[0]
203 Записывает в logdet_J значение x[0].new_zeros(batch_size)
205 Если x[0].is_leaf
206   Записывает в x[0].requires_grad значение True
209 Записывает в v_right значение [torch.randn_like(x[0]).sign() for i in range(self.hutchinson_samples)]
210 Записывает в v_left значение [v.clone() for v in v_right]
213 Цикл — for k in range(1, self.jacobian_iterations+1): # Estimate trace of Jacobian of residual branch
215   Записывает в trace_est значение []
216   Цикл — for i in range(self.hutchinson_samples): # Compute vector-Jacobian product v.t() * J
218     Записывает в residual значение self.residual(x[0])
219     Записывает в v_left[i] значение torch.autograd.grad(outputs=[residual], inputs=x, grad_outputs=[v_left[i]])[0]
222     Вызывает trace_est.append(v_left[i].view(batch_size, 1, -1).matmul(v_right[i].view(batch_size, -1, 1)).squeeze(-1).squeeze(-1))
223   Если len(trace_est) > 1
224     Записывает в trace_est значение torch.stack(trace_est).mean(dim=0)
225   Иначе
226     Записывает в trace_est значение trace_est[0]
228   Записывает в logdet_J значение logdet_J + (-1)**(k+1) * trace_est / k
244 Возвращает logdet_J
```

<a id="sym-2112569"></a>

## output_dims

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/invertible_resnet.py, строка 247 · function

```
output_dims(self, input_dims)
```

AST · строки 247–249

```
248 Операция — assert len(input_dims) == 1, "Can only use 1 input"
249 Возвращает input_dims
```

<a id="sym-2112570"></a>

## _fast_h

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/orthogonal.py, строка 7 · function

```
_fast_h(v, stride=2)
```

AST · строки 7–63

```
8 Операция — """
    Fast product of a series of Householder matrices. This implementation is oriented to the one introducesd in:
    https://invertibleworkshop.github.io/accepted_papers/pdfs/10.pdf
    This makes use of method 2 in: https://ecommons.cornell.edu/bitstream/handle/1813/6521/85-681.pdf?sequence=1&isAllowed=y

    :param v: Batched series of Householder matrices. The last dim is the dim of one vector and the second last is the
    number of elements in one product. This is the min amount of dims that need to be present.
    All further ones are considered batch dimensions.
    :param stride: Controls the number of parallel operations by the WY representation (see paper)
    should not be larger than half the number of matrices in one product.
    :return: The batched product of Householder matrices defined by v
    """
20 Операция — assert v.ndim > 1
21 Операция — assert stride <= v.shape[-2]
23 Записывает в d, m значение v.shape[-2], v.shape[-1]
24 Записывает в k значение d // stride
25 Записывает в last значение k * stride
26 Записывает в v значение v / torch.norm(v, dim=-1, p=2, keepdim=True)
27 Записывает в v значение v.unsqueeze(-1)
28 Записывает в u значение 2 * v
29 Записывает в ID значение torch.eye(m, device=u.device)
30 Цикл — for dim in range(v.ndim-3)
31   Записывает в ID значение ID.unsqueeze(0)
34 Записывает в W значение u[..., 0:last:stride, :, :]
35 Записывает в Y значение v[..., 0:last:stride, :, :]
37 Цикл — for idx in range(1, stride)
38   Записывает в Pt значение ID - torch.matmul(u[..., idx:last:stride, :, :], v[..., idx:last:stride, :, :].transpose(-1, -2))
39   Записывает в W значение torch.cat([W, u[..., idx:last:stride, :, :]], dim=-1)
40   Записывает в Y значение torch.cat([torch.matmul(Pt, Y), v[..., idx:last:stride, :, :]], dim=-1)
43 Записывает в P значение ID - torch.matmul(W[..., k-1, :, :], Y[..., k-1, :, :].transpose(-1, -2))
44 Цикл — for idx in reversed(range(0, k-1))
45   Записывает в P значение P - torch.matmul(W[..., idx, :, :], torch.matmul(Y[..., idx, :, :].transpose(-1, -2), P))
48 Если d > last
49   Записывает в even_end значение d if (d-last) % 2 == 0 else d - 1
50   Записывает в W_resi значение u[..., last:even_end:2, :, :]
51   Записывает в Y_resi значение v[..., last:even_end:2, :, :]
52   Цикл — for idx in range(last+1, d if d == last+1 else last+2)
53     Записывает в Pt значение ID - torch.matmul(u[..., idx:even_end:2, :, :], v[..., idx:even_end:2, :, :].transpose(-1, -2))
54     Записывает в W_resi значение torch.cat([W_resi, u[..., idx:even_end:2, :, :]], dim=-1)
55     Записывает в Y_resi значение torch.cat([torch.matmul(Pt, Y_resi), v[..., idx:even_end:2, :, :]], dim=-1)
57   Цикл — for idx in range(0, W_resi.shape[-3])
58     Записывает в P значение P - torch.matmul(P, torch.matmul(W_resi[..., idx, :, :], Y_resi[..., idx, :, :].transpose(-1, -2)))
60   Если even_end != d
61     Записывает в P значение P - torch.matmul(P, torch.matmul(u[..., -1, :, :], v[..., -1, :, :].transpose(-1, -2)))
63 Возвращает P
```

<a id="sym-2112571"></a>

## orth_correction

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/orthogonal.py, строка 65 · function

```
orth_correction(R)
```

AST · строки 65–70

```
66 Обновляет R[0] операцией /= с torch.norm(R[0])
67 Цикл — for i in range(1, R.shape[0])
69   Обновляет R[i] операцией -= с torch.sum( R[:i].t() * torch.matmul(R[:i], R[i]), dim=1)
70   Обновляет R[i] операцией /= с torch.norm(R[i])
```

<a id="sym-2112572"></a>

## correct_weights

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/orthogonal.py, строка 72 · function

```
correct_weights(module, grad_in, grad_out)
```

AST · строки 72–78

```
74 Обновляет module.back_counter операцией += с 1
76 Если module.back_counter > module.correction_interval
77   Записывает в module.back_counter значение np.random.randint(0, module.correction_interval) // 4
78   Вызывает orth_correction(module.weights.data)
```

<a id="sym-2112573"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/orthogonal.py, строка 96 · function

```
__init__(self, dims_in, dims_c=None, correction_interval: int = 256, clamp: float = 5.)
```

AST · строки 96–123

```
99 Операция — '''
    Args:

      correction_interval: After this many gradient steps, the matrix is
        projected back to the Stiefel manifold to make it perfectly orthogonal.
      clamp: clamps the log scaling for stability. Corresponds to
        :math:`alpha` above.
    '''
107 Вызывает super().__init__(dims_in, dims_c)
108 Записывает в self.width значение dims_in[0][0]
109 Записывает в self.clamp значение clamp
111 Записывает в self.correction_interval значение correction_interval
112 Записывает в self.back_counter значение np.random.randint(0, correction_interval) // 2
114 Записывает в self.weights значение torch.randn(self.width, self.width)
115 Записывает в self.weights значение self.weights + self.weights.t()
116 Записывает в self.weights, S, V значение torch.svd(self.weights)
118 Записывает в self.weights значение nn.Parameter(self.weights)
120 Записывает в self.bias значение nn.Parameter(0.05 * torch.randn(1, self.width))
121 Записывает в self.scaling значение nn.Parameter(0.02 * torch.randn(1, self.width))
123 Вызывает self.register_backward_hook(correct_weights)
```

<a id="sym-2112574"></a>

## _log_e

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/orthogonal.py, строка 125 · function

```
_log_e(self, s)
```

AST · строки 125–127

```
126 Операция — '''log of the nonlinear function e'''
127 Возвращает self.clamp * 0.636 * torch.atan(s/self.clamp)
```

<a id="sym-2112575"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/orthogonal.py, строка 129 · function

```
forward(self, x, rev=False, jac=True)
```

AST · строки 129–135

```
130 Записывает в log_scaling значение self._log_e(self.scaling)
131 Записывает в j значение torch.sum(log_scaling, dim=1).expand(x[0].shape[0])
133 Если rev
134   Возвращает [(x[0] * torch.exp(-log_scaling) - self.bias).mm(self.weights.t())], -j
135 Возвращает [(x[0].mm(self.weights) + self.bias) * torch.exp(log_scaling)], j
```

<a id="sym-2112576"></a>

## output_dims

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/orthogonal.py, строка 137 · function

```
output_dims(self, input_dims)
```

AST · строки 137–142

```
138 Если len(input_dims) != 1
139   Выбрасывает исключение — raise ValueError(f"{self.__class__.__name__} can only use 1 input")
140 Если len(input_dims[0]) != 1
141   Выбрасывает исключение — raise ValueError(f"{self.__class__.__name__} input tensor must be 1D")
142 Возвращает input_dims
```

<a id="sym-2112577"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/orthogonal.py, строка 163 · function

```
__init__(self, dims_in, dims_c=None, n_reflections: int = 1, fixed: bool = False)
```

AST · строки 163–208

```
166 Операция — '''
    Args:

      n_reflections: How many subsequent householder reflections to perform.
        Each householder reflection is learned independently.
        Must be ``>= 2`` due to implementation reasons.
      fixed: If true, the householder matrices are initialized randomly and
        only computed once, and then kept fixed from there on.
    '''
175 Вызывает super().__init__(dims_in, dims_c)
176 Записывает в self.width значение dims_in[0][0]
177 Записывает в self.n_reflections значение n_reflections
178 Записывает в self.fixed значение fixed
179 Записывает в self.conditional значение (not dims_c is None) and (len(dims_c) > 0)
181 Если self.n_reflections < 2
182   Выбрасывает исключение — raise ValueError("Need at least 2 householder reflections.")
184 Если self.conditional
185   Если len(dims_c) != 1
186     Выбрасывает исключение — raise ValueError("No more than one conditional input supported.")
187   Если self.fixed
188     Выбрасывает исключение — raise ValueError("Permutation can't be fixed and conditional simultaneously.")
189   Если np.prod(dims_c[0]) != self.width * self.n_reflections
190     Выбрасывает исключение — raise ValueError("Dimensions of input, n_reflections and condition don't agree.")
191 Иначе
192   Если self.fixed
194     Записывает в init значение torch.randn(self.width, self.n_reflections)
195   Иначе
197     Записывает в init значение torch.eye(self.width, self.n_reflections)
198     Обновляет init операцией += с torch.randn_like(init) * 0.1
199   Записывает в Vs значение init.transpose(-1, -2)
200   Записывает в self.Vs значение nn.Parameter(Vs)
202   Записывает в Vs.requires_grad значение not self.fixed
203   Вызывает self.register_parameter('Vs', self.Vs)
205 Если self.fixed
206   Записывает в self.W значение _fast_h(self.Vs)
207   Записывает в self.W значение nn.Parameter(self.W, requires_grad=False)
208   Вызывает self.register_parameter('weight', self.W)
```

<a id="sym-2112578"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/orthogonal.py, строка 210 · function

```
forward(self, x, c=[], rev=False, jac=True)
```

AST · строки 210–224

```
212 Если self.conditional
213   Записывает в Vs значение c[0].reshape(-1, self.width, self.n_reflections).transpose(-1, -2)
214   Записывает в W значение _fast_h(Vs)
215 Иначе
216   Если self.fixed
217     Записывает в W значение self.W
218   Иначе
219     Записывает в W значение _fast_h(self.Vs)
221 Если not rev
222   Возвращает [x[0].mm(W)], 0.
223 Иначе
224   Возвращает [x[0].mm(W.transpose(-1, -2))], 0.
```

<a id="sym-2112579"></a>

## output_dims

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/orthogonal.py, строка 226 · function

```
output_dims(self, input_dims)
```

AST · строки 226–231

```
227 Если len(input_dims) != 1
228   Выбрасывает исключение — raise ValueError(f"{self.__class__.__name__} can only use 1 input")
229 Если len(input_dims[0]) != 1
230   Выбрасывает исключение — raise ValueError(f"{self.__class__.__name__} input tensor must be 1D")
231 Возвращает input_dims
```

<a id="sym-2112580"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/reshapes.py, строка 18 · function

```
__init__(self, dims_in, dims_c=None, legacy_backend: bool = False)
```

AST · строки 18–67

```
19 Операция — '''See docstring of base class (FrEIA.modules.InvertibleModule) for more.

    Args:
      legacy_backend: If True, uses the splitting and concatenating method,
        adapted from
        github.com/jhjacobsen/pytorch-i-revnet/blob/master/models/model_utils.py
        for the use in FrEIA. Is usually slower on GPU.
        If False, uses a 2d strided convolution with a kernel representing
        the downsampling. Note that the ordering of the output channels
        will be different. If pixels in each patch in channel 1
        are ``a1, b1,...``, and in channel 2 are ``a2, b2,...``
        Then the output channels will be the following:

        ``legacy_backend=True: a1, a2, ..., b1, b2, ..., c1, c2, ...``

        ``legacy_backend=False: a1, b1, ..., a2, b2, ..., a3, b3, ...``

        (see also order_by_wavelet in module HaarDownsampling)
        Generally this difference is completely irrelevant,
        unless a certaint subset of pixels or channels is supposed to be
        split off or extracted.
    '''
41 Вызывает super().__init__(dims_in, dims_c)
43 Записывает в self.channels значение dims_in[0][0]
44 Записывает в self.block_size значение 2
45 Записывает в self.block_size_sq значение self.block_size**2
46 Записывает в self.legacy_backend значение legacy_backend
48 Если not self.legacy_backend
58   Записывает в self.downsample_kernel значение torch.zeros(4, 1, 2, 2)
60   Записывает в self.downsample_kernel[0, 0, 0, 0] значение 1
61   Записывает в self.downsample_kernel[1, 0, 0, 1] значение 1
62   Записывает в self.downsample_kernel[2, 0, 1, 0] значение 1
63   Записывает в self.downsample_kernel[3, 0, 1, 1] значение 1
65   Записывает в self.downsample_kernel значение torch.cat([self.downsample_kernel] * self.channels, 0)
66   Записывает в self.downsample_kernel значение nn.Parameter(self.downsample_kernel)
67   Записывает в self.downsample_kernel.requires_grad значение False
```

<a id="sym-2112581"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/reshapes.py, строка 69 · function

```
forward(self, x, c=None, jac=True, rev=False)
```

AST · строки 69–115

```
70 Операция — '''See docstring of base class (FrEIA.modules.InvertibleModule).'''
71 Записывает в input значение x[0]
72 Если not rev
73   Если self.legacy_backend
76     Записывает в output значение input.permute(0, 2, 3, 1)
78     Записывает в (batch_size, s_height, s_width, s_depth) значение output.size()
79     Записывает в d_depth значение s_depth * self.block_size_sq
80     Записывает в d_height значение s_height // self.block_size
82     Записывает в t_1 значение output.split(self.block_size, dim=2)
83     Записывает в stack значение [t_t.contiguous().view(batch_size, d_height, d_depth) for t_t in t_1]
85     Записывает в output значение torch.stack(stack, 1)
86     Записывает в output значение output.permute(0, 2, 1, 3)
87     Записывает в output значение output.permute(0, 3, 1, 2)
88     Возвращает (output.contiguous(),), 0.
89   Иначе
90     Записывает в output значение F.conv2d(input, self.downsample_kernel, stride=2, groups=self.channels)
91     Возвращает (output,), 0.
93 Иначе
94   Если self.legacy_backend
97     Записывает в output значение input.permute(0, 2, 3, 1)
98     Записывает в (batch_size, d_height, d_width, d_depth) значение output.size()
99     Записывает в s_depth значение int(d_depth / self.block_size_sq)
100     Записывает в s_width значение int(d_width * self.block_size)
101     Записывает в s_height значение int(d_height * self.block_size)
102     Записывает в t_1 значение output.contiguous().view(batch_size, d_height, d_width, self.block_size_sq, s_depth)
104     Записывает в spl значение t_1.split(self.block_size, 3)
105     Записывает в stack значение [t_t.contiguous().view(batch_size, d_height, s_width, s_depth) for t_t in spl]
107     Записывает в output значение torch.stack(stack, 0).transpose(0, 1)
108     Записывает в output значение output.permute(0, 2, 1, 3, 4).contiguous()
109     Записывает в output значение output.view(batch_size, s_height, s_width, s_depth)
110     Записывает в output значение output.permute(0, 3, 1, 2)
111     Возвращает (output.contiguous(),), 0.
112   Иначе
113     Записывает в output значение F.conv_transpose2d(input, self.downsample_kernel, stride=2, groups=self.channels)
115     Возвращает (output,), 0.
```

<a id="sym-2112582"></a>

## output_dims

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/reshapes.py, строка 117 · function

```
output_dims(self, input_dims)
```

AST · строки 117–133

```
118 Операция — '''See docstring of base class (FrEIA.modules.InvertibleModule).'''
120 Если len(input_dims) != 1
121   Выбрасывает исключение — raise ValueError("i-RevNet downsampling must have exactly 1 input")
122 Если len(input_dims[0]) != 3
123   Выбрасывает исключение — raise ValueError("i-RevNet downsampling can only transform 2D images" "of the shape CxWxH (channels, width, height)")
126 Записывает в c, w, h значение input_dims[0]
127 Записывает в c2, w2, h2 значение c * 4, w // 2, h // 2
129 Если c * h * w != c2 * h2 * w2
130   Выбрасывает исключение — raise ValueError("Input cannot be cleanly reshaped, most likely because" "the input height or width are an odd number")
133 Возвращает ((c2, w2, h2),)
```

<a id="sym-2112583"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/reshapes.py, строка 139 · function

```
__init__(self, dims_in, dims_c=None, legacy_backend: bool = False)
```

AST · строки 139–166

```
140 Операция — '''See docstring of base class (FrEIA.modules.InvertibleModule) for more.

    Args:
      legacy_backend: If True, uses the splitting and concatenating method,
        adapted from
        github.com/jhjacobsen/pytorch-i-revnet/blob/master/models/model_utils.py
        for the use in FrEIA. Is usually slower on GPU.
        If False, uses a 2d strided transposed convolution with a representing
        the downsampling. Note that the expected ordering of the input channels
        will be different. If pixels in each output patch in channel 1
        are ``a1, b1,...``, and in channel 2 are ``a2, b2,...``
        Then the expected input channels are be the following:

        ``legacy_backend=True: a1, a2, ..., b1, b2, ..., c1, c2, ...``

        ``legacy_backend=False: a1, b1, ..., a2, b2, ..., a3, b3, ...``

        (see also order_by_wavelet in module HaarDownsampling)
        Generally this difference is completely irrelevant,
        unless a certaint subset of pixels or channels is supposed to be
        split off or extracted.
    '''
165 Записывает в inv_shape значение self.output_dims(dims_in)
166 Вызывает super().__init__(inv_shape, dims_c, legacy_backend=legacy_backend)
```

<a id="sym-2112584"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/reshapes.py, строка 168 · function

```
forward(self, x, c=None, jac=True, rev=False)
```

AST · строки 168–170

```
169 Операция — '''See docstring of base class (FrEIA.modules.InvertibleModule).'''
170 Возвращает super().forward(x, c=None, rev=not rev)
```

<a id="sym-2112585"></a>

## output_dims

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/reshapes.py, строка 172 · function

```
output_dims(self, input_dims)
```

AST · строки 172–188

```
173 Операция — '''See docstring of base class (FrEIA.modules.InvertibleModule).'''
175 Если len(input_dims) != 1
176   Выбрасывает исключение — raise ValueError("i-RevNet downsampling must have exactly 1 input")
177 Если len(input_dims[0]) != 3
178   Выбрасывает исключение — raise ValueError("i-RevNet downsampling can only transform 2D images" "of the shape cxwxh (channels, width, height)")
181 Записывает в c, w, h значение input_dims[0]
182 Записывает в c2, w2, h2 значение c // 4, w * 2, h * 2
184 Если c * h * w != c2 * h2 * w2
185   Выбрасывает исключение — raise ValueError("input cannot be cleanly reshaped, most likely because" "the input height or width are an odd number")
188 Возвращает ((c2, w2, h2),)
```

<a id="sym-2112586"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/reshapes.py, строка 195 · function

```
__init__(self, dims_in, dims_c = None, order_by_wavelet: bool = False, rebalance: float = 1.)
```

AST · строки 195–271

```
198 Операция — '''See docstring of base class (FrEIA.modules.InvertibleModule) for more.

    Args:
      order_by_wavelet: Whether to group the output by original channels or
        by wavelet. I.e. if the average, vertical, horizontal and diagonal
        wavelets for channel 1 are ``a1, v1, h1, d1``, those for channel 2 are
        ``a2, v2, h2, d2``, etc, then the output channels will be structured as
        follows:

        set to ``True: a1, a2, ..., v1, v2, ..., h1, h2, ..., d1, d2, ...``

        set to ``False: a1, v1, h1, d1, a2, v2, h2, d2, ...``

        The ``True`` option is slightly slower to compute than the ``False`` option.
        The option is useful if e.g. the average channels should be split
        off by a FrEIA.modules.Split. Then, setting ``order_by_wavelet=True``
        allows to split off the first quarter of channels to isolate the
        average wavelets only.
      rebalance: Must be !=0. There exist different conventions how to define
        the Haar wavelets. The wavelet components in the forward direction
        are multiplied with this factor, and those in the inverse direction
        are adjusted accordingly, so that the module as a whole is
        invertible.  Stability of the network may be increased for rebalance
        < 1 (e.g. 0.5).
    '''
223 Вызывает super().__init__(dims_in, dims_c)
225 Если rebalance == 0
226   Выбрасывает исключение — raise ValueError("'rebalance' argument must be != 0.")
228 Записывает в self.in_channels значение dims_in[0][0]
233 Записывает в self.fac_fwd значение 0.5 * rebalance
234 Записывает в self.jac_fwd значение (np.log(16.) + 4 * np.log(self.fac_fwd)) / 4.
236 Записывает в self.fac_rev значение 0.5 / rebalance
237 Записывает в self.jac_rev значение (np.log(16.) + 4 * np.log(self.fac_rev)) / 4.
241 Записывает в self.haar_weights значение torch.ones(4, 1, 2, 2)
243 Записывает в self.haar_weights[1, 0, 0, 1] значение -1
244 Записывает в self.haar_weights[1, 0, 1, 1] значение -1
246 Записывает в self.haar_weights[2, 0, 1, 0] значение -1
247 Записывает в self.haar_weights[2, 0, 1, 1] значение -1
249 Записывает в self.haar_weights[3, 0, 1, 0] значение -1
250 Записывает в self.haar_weights[3, 0, 0, 1] значение -1
252 Записывает в self.haar_weights значение torch.cat([self.haar_weights] * self.in_channels, 0)
253 Записывает в self.haar_weights значение nn.Parameter(self.haar_weights)
254 Записывает в self.haar_weights.requires_grad значение False
259 Записывает в self.permute значение order_by_wavelet
261 Если self.permute
262   Записывает в permutation значение []
263   Цикл — for i in range(4)
264     Обновляет permutation операцией += с [i + 4 * j for j in range(self.in_channels)]
266   Записывает в self.perm значение torch.LongTensor(permutation)
267   Записывает в self.perm_inv значение torch.LongTensor(permutation)
270   Цикл — for i, p in enumerate(self.perm)
271     Записывает в self.perm_inv[p] значение i
```

<a id="sym-2112587"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/reshapes.py, строка 273 · function

```
forward(self, x, c=None, jac=True, rev=False)
```

AST · строки 273–300

```
274 Операция — '''See docstring of base class (FrEIA.modules.InvertibleModule).'''
276 Записывает в inp значение x[0]
278 Записывает в ndims значение inp[0].numel()
280 Если not rev
281   Записывает в jac значение ndims * self.jac_fwd
282   Записывает в out значение F.conv2d(inp, self.haar_weights, bias=None, stride=2, groups=self.in_channels)
285   Если self.permute
286     Возвращает (out[:, self.perm] * self.fac_fwd,), jac
287   Иначе
288     Возвращает (out * self.fac_fwd,), jac
290 Иначе
291   Записывает в jac значение ndims * self.jac_rev
292   Если self.permute
293     Записывает в x_perm значение inp[:, self.perm_inv]
294   Иначе
295     Записывает в x_perm значение inp
297   Обновляет x_perm операцией *= с self.fac_rev
298   Записывает в out значение F.conv_transpose2d(x_perm, self.haar_weights, stride=2, groups=self.in_channels)
300   Возвращает (out,), jac
```

<a id="sym-2112588"></a>

## output_dims

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/reshapes.py, строка 302 · function

```
output_dims(self, input_dims)
```

AST · строки 302–318

```
303 Операция — '''See docstring of base class (FrEIA.modules.InvertibleModule).'''
305 Если len(input_dims) != 1
306   Выбрасывает исключение — raise ValueError("HaarDownsampling must have exactly 1 input")
307 Если len(input_dims[0]) != 3
308   Выбрасывает исключение — raise ValueError("HaarDownsampling can only transform 2D images" "of the shape CxWxH (channels, width, height)")
311 Записывает в c, w, h значение input_dims[0]
312 Записывает в c2, w2, h2 значение c * 4, w // 2, h // 2
314 Если c * h * w != c2 * h2 * w2
315   Выбрасывает исключение — raise ValueError("Input cannot be cleanly reshaped, most likely because" "the input height or width are an odd number")
318 Возвращает ((c2, w2, h2),)
```

<a id="sym-2112589"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/reshapes.py, строка 324 · function

```
__init__(self, dims_in, dims_c = None, order_by_wavelet: bool = False, rebalance: float = 1.)
```

AST · строки 324–352

```
327 Операция — '''See docstring of base class (FrEIA.modules.InvertibleModule) for more.

    Args:
      order_by_wavelet: Expected grouping of the input channels by wavelet or
        by output channel. I.e. if the average, vertical, horizontal and diagonal
        wavelets for channel 1 are ``a1, v1, h1, d1``, those for channel 2 are
        ``a2, v2, h2, d2``, etc, then the input channels are taken as follows:

        set to ``True: a1, a2, ..., v1, v2, ..., h1, h2, ..., d1, d2, ...``

        set to ``False: a1, v1, h1, d1, a2, v2, h2, d2, ...``

        The ``True`` option is slightly slower to compute than the ``False`` option.
        The option is useful if e.g. the input has been concatentated from average
        channels and the higher-frequency channels. Then, setting
        ``order_by_wavelet=True`` allows to split off the first quarter of
        channels to isolate the average wavelets only.
      rebalance: Must be !=0. There exist different conventions how to define
        the Haar wavelets. The wavelet components in the forward direction
        are multiplied with this factor, and those in the inverse direction
        are adjusted accordingly, so that the module as a whole is
        invertible.  Stability of the network may be increased for rebalance
        < 1 (e.g. 0.5).
    '''
351 Записывает в inv_shape значение self.output_dims(dims_in)
352 Вызывает super().__init__(inv_shape, dims_c, order_by_wavelet, rebalance)
```

<a id="sym-2112590"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/reshapes.py, строка 354 · function

```
forward(self, x, c=None, jac=True, rev=False)
```

AST · строки 354–356

```
355 Операция — '''See docstring of base class (FrEIA.modules.InvertibleModule).'''
356 Возвращает super().forward(x, c=None, rev=not rev)
```

<a id="sym-2112591"></a>

## output_dims

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/reshapes.py, строка 358 · function

```
output_dims(self, input_dims)
```

AST · строки 358–374

```
359 Операция — '''See docstring of base class (FrEIA.modules.InvertibleModule).'''
361 Если len(input_dims) != 1
362   Выбрасывает исключение — raise ValueError("i-revnet downsampling must have exactly 1 input")
363 Если len(input_dims[0]) != 3
364   Выбрасывает исключение — raise ValueError("i-revnet downsampling can only tranform 2d images" "of the shape cxwxh (channels, width, height)")
367 Записывает в c, w, h значение input_dims[0]
368 Записывает в c2, w2, h2 значение c // 4, w * 2, h * 2
370 Если c * h * w != c2 * h2 * w2
371   Выбрасывает исключение — raise ValueError("input cannot be cleanly reshaped, most likely because" "the input height or width are an odd number")
374 Возвращает ((c2, w2, h2),)
```

<a id="sym-2112592"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/reshapes.py, строка 380 · function

```
__init__(self, dims_in, dims_c=None)
```

AST · строки 380–388

```
381 Операция — '''See docstring of base class (FrEIA.modules.InvertibleModule).'''
382 Вызывает super().__init__(dims_in, dims_c)
384 Если len(dims_in) != 1
385   Выбрасывает исключение — raise ValueError("Flattening must have exactly 1 input")
387 Записывает в self.input_shape значение dims_in[0]
388 Записывает в self.output_shape значение (int(np.prod(dims_in[0])),)
```

<a id="sym-2112593"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/reshapes.py, строка 390 · function

```
forward(self, x, c=None, jac=True, rev=False)
```

AST · строки 390–395

```
391 Операция — '''See docstring of base class (FrEIA.modules.InvertibleModule).'''
392 Если not rev
393   Возвращает (x[0].view(x[0].shape[0], -1),), 0.
394 Иначе
395   Возвращает (x[0].view(x[0].shape[0], *self.input_shape),), 0.
```

<a id="sym-2112594"></a>

## output_dims

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/reshapes.py, строка 397 · function

```
output_dims(self, input_dims)
```

AST · строки 397–399

```
398 Операция — '''See docstring of base class (FrEIA.modules.InvertibleModule).'''
399 Возвращает (self.output_shape,)
```

<a id="sym-2112595"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/reshapes.py, строка 408 · function

```
__init__(self, dims_in, dims_c=None, output_dims: Iterable[int] = None, target_dim = None)
```

AST · строки 408–434

```
409 Операция — '''See docstring of base class (FrEIA.modules.InvertibleModule) for more.

    Args:
      output_dims: The shape the reshaped output is supposed to have (not
        including batch dimension)
      target_dim: Deprecated name for output_dims
    '''
416 Вызывает super().__init__(dims_in, dims_c)
418 Если target_dim is not None
419   Вызывает warn("Use the new name for the 'target_dim' argument: 'output_dims'" "the 'target_dim' argument will be removed in the next version")
421   Записывает в output_dims значение target_dim
423 Если output_dims is None
424   Выбрасывает исключение — raise ValueError("Please specify the desired output shape")
426 Записывает в self.size значение dims_in[0]
427 Записывает в self.target_dim значение output_dims
429 Если len(dims_in) != 1
430   Выбрасывает исключение — raise ValueError("Reshape must have exactly 1 input")
431 Если int(np.prod(dims_in[0])) != int(np.prod(self.target_dim))
432   Выбрасывает исключение — raise ValueError(f"Incoming dimensions {dims_in[0]} and target_dim" f"{self.target_dim} don't match." "Must have same number of elements for invertibility")
```

<a id="sym-2112596"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/reshapes.py, строка 436 · function

```
forward(self, x, c=None, jac=True, rev=False)
```

AST · строки 436–442

```
437 Операция — '''See docstring of base class (FrEIA.modules.InvertibleModule).'''
439 Если not rev
440   Возвращает (x[0].reshape(x[0].shape[0], *self.target_dim),), 0.
441 Иначе
442   Возвращает (x[0].reshape(x[0].shape[0], *self.size),), 0.
```

<a id="sym-2112597"></a>

## output_dims

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/reshapes.py, строка 444 · function

```
output_dims(self, dim)
```

AST · строки 444–446

```
445 Операция — '''See docstring of base class (FrEIA.modules.InvertibleModule).'''
446 Возвращает (self.target_dim,)
```

<a id="sym-2112598"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/splines/binned.py, строка 14 · function

```
None __init__(self, dims_in, dims_c=None, subnet_constructor: callable = None, split_len: Union[float, int] = 0.5, **kwargs)
```

AST · строки 14–26

```
16 Если dims_c is None
17   Записывает в dims_c значение []
19 Вызывает super().__init__(dims_in, dims_c, clamp=0.0, clamp_activation=lambda u: u, split_len=split_len)
22 Записывает в self.spline_base значение BinnedSplineBase(dims_in, dims_c, **kwargs)
24 Записывает в num_params значение sum(self.spline_base.parameter_counts.values())
25 Записывает в self.subnet1 значение subnet_constructor(self.split_len2 + self.condition_length, self.split_len1 * num_params)
26 Записывает в self.subnet2 значение subnet_constructor(self.split_len1 + self.condition_length, self.split_len2 * num_params)
```

<a id="sym-2112599"></a>

## _spline1

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/splines/binned.py, строка 28 · function

```
Tuple[torch.Tensor,torch.Tensor] _spline1(self, x1: torch.Tensor, parameters: Dict[str, torch.Tensor], rev: bool = False)
```

AST · строки 28–29

```
29 Выбрасывает исключение — raise NotImplementedError
```

<a id="sym-2112600"></a>

## _spline2

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/splines/binned.py, строка 31 · function

```
Tuple[torch.Tensor,torch.Tensor] _spline2(self, x2: torch.Tensor, parameters: Dict[str, torch.Tensor], rev: bool = False)
```

AST · строки 31–32

```
32 Выбрасывает исключение — raise NotImplementedError
```

<a id="sym-2112601"></a>

## _coupling1

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/splines/binned.py, строка 34 · function

```
Tuple[torch.Tensor,torch.Tensor] _coupling1(self, x1: torch.Tensor, u2: torch.Tensor, rev: bool = False)
```

AST · строки 34–46

```
35 Операция — """
    The full coupling consists of:
    1. Querying the parameter tensor from the subnetwork
    2. Splitting this tensor into the semantic parameters
    3. Constraining the parameters
    4. Performing the actual spline for each bin, given the parameters
    """
42 Записывает в parameters значение self.subnet1(u2)
43 Записывает в parameters значение self.spline_base.split_parameters(parameters, self.split_len1)
44 Записывает в parameters значение self.constrain_parameters(parameters)
46 Возвращает self.spline_base.binned_spline(x=x1, parameters=parameters, spline=self._spline1, rev=rev)
```

<a id="sym-2112602"></a>

## _coupling2

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/splines/binned.py, строка 48 · function

```
Tuple[torch.Tensor,torch.Tensor] _coupling2(self, x2: torch.Tensor, u1: torch.Tensor, rev: bool = False)
```

AST · строки 48–53

```
49 Записывает в parameters значение self.subnet2(u1)
50 Записывает в parameters значение self.spline_base.split_parameters(parameters, self.split_len2)
51 Записывает в parameters значение self.constrain_parameters(parameters)
53 Возвращает self.spline_base.binned_spline(x=x2, parameters=parameters, spline=self._spline2, rev=rev)
```

<a id="sym-2112603"></a>

## constrain_parameters

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/splines/binned.py, строка 55 · function

```
Dict[str,torch.Tensor] constrain_parameters(self, parameters: Dict[str, torch.Tensor])
```

AST · строки 55–56

```
56 Возвращает self.spline_base.constrain_parameters(parameters)
```

<a id="sym-2112604"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/splines/binned.py, строка 65 · function

```
None __init__(self, dims_in, dims_c=None, bins: int = 10, parameter_counts: Dict[str, int] = None, min_bin_sizes: Tuple[float] = (0.1, 0.1), default_domain: Tuple[float] = (-3.0, 3.0, -3.0, 3.0), identity_tails: bool = False, domain_clamping: float = None)
```

AST · строки 65–121

```
68 Операция — """
    Args:
        bins: number of bins to use
        parameter_counts: dictionary containing (parameter_name, parameter_counts)
            the counts are used to split the network outputs
        min_bin_sizes: tuple of (min_x_size, min_y_size)
            bins are scaled such that they never fall below this size
        default_domain: tuple of (left, right, bottom, top) default spline domain values
            these values will be used as the starting domain (when the network outputs zero)
        identity_tails: whether to use identity tails for the spline
        domain_clamping: clamping value for the domain, if float,
            clamp spline width and height to (-domain_clamping, domain_clamping)
    """
81 Если dims_c is None
82   Записывает в dims_c значение []
83 Если parameter_counts is None
84   Записывает в parameter_counts значение {}
86 Вызывает super().__init__(dims_in, dims_c)
88 Операция — assert bins >= 1, "need at least one bin"
89 Операция — assert all(s >= 0 for s in min_bin_sizes), "minimum bin size cannot be negative"
90 Операция — assert default_domain[1] > default_domain[0], "x domain must be increasing"
91 Операция — assert default_domain[3] > default_domain[2], "y domain must be increasing"
92 Операция — assert default_domain[1] - default_domain[0] >= min_bin_sizes[0] * bins, \ "{bins} bins of size {min_bin_sizes[0]} are too large for domain {default_domain[0]} to {default_domain[1]}"
94 Операция — assert default_domain[3] - default_domain[2] >= min_bin_sizes[1] * bins, \ "{bins} bins of size {min_bin_sizes[1]} are too large for domain {default_domain[2]} to {default_domain[3]}"
97 Вызывает self.register_buffer("bins", torch.tensor(bins, dtype=torch.int32))
98 Вызывает self.register_buffer("min_bin_sizes", torch.as_tensor(min_bin_sizes, dtype=torch.float32))
99 Вызывает self.register_buffer("default_domain", torch.as_tensor(default_domain, dtype=torch.float32))
100 Вызывает self.register_buffer("identity_tails", torch.tensor(identity_tails, dtype=torch.bool))
101 Вызывает self.register_buffer("default_width", torch.as_tensor(default_domain[1] - default_domain[0], dtype=torch.float32))
103 Записывает в self.domain_clamping значение domain_clamping
111 Записывает в default_parameter_counts значение dict( widths=bins, heights=bins, )
115 Если not identity_tails
116   Записывает в default_parameter_counts["bottom"] значение 1
117   Записывает в default_parameter_counts["left"] значение 1
118 Иначе
119   Записывает в default_parameter_counts["total_width"] значение 1
121 Записывает в self.parameter_counts значение {**default_parameter_counts, **parameter_counts}
```

<a id="sym-2112605"></a>

## split_parameters

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/splines/binned.py, строка 124 · function

```
Dict[str,torch.Tensor] split_parameters(self, parameters: torch.Tensor, split_len: int)
```

AST · строки 124–136

```
125 Операция — """
    Split parameter tensor into semantic parameters, as given by self.parameter_counts
    """
128 Записывает в keys значение list(self.parameter_counts.keys())
129 Записывает в lengths значение list(self.parameter_counts.values())
131 Записывает в parameters значение parameters.movedim(1, -1)
132 Записывает в parameters значение parameters.reshape(*parameters.shape[:-1], split_len, -1)
134 Записывает в values значение list(torch.split(parameters, lengths, dim=-1))
136 Возвращает dict(zip(keys, values))
```

<a id="sym-2112606"></a>

## clamp_domain

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/splines/binned.py, строка 138 · function

```
torch.Tensor clamp_domain(self, domain: torch.Tensor)
```

AST · строки 138–145

```
139 Операция — """
    Clamp domain to the a size between (-domain_clamping, domain_clamping)
    """
142 Если self.domain_clamping is None
143   Возвращает domain
144 Иначе
145   Возвращает self.domain_clamping * torch.tanh(domain / self.domain_clamping)
```

<a id="sym-2112607"></a>

## constrain_parameters

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/splines/binned.py, строка 147 · function

```
Dict[str,torch.Tensor] constrain_parameters(self, parameters: Dict[str, torch.Tensor])
```

AST · строки 147–189

```
148 Операция — """
    Constrain Parameters to meet certain conditions (e.g. positivity)
    """
155 Если self.identity_tails
156   Записывает в total_width значение parameters["total_width"]
157   Записывает в shift значение np.log(np.e - 1)
158   Записывает в total_width значение self.default_width * F.softplus(total_width + shift)
159   Записывает в total_width значение self.clamp_domain(total_width)
160   Записывает в parameters["left"] значение -total_width / 2
161   Записывает в parameters["bottom"] значение -total_width / 2
163   Записывает в parameters["widths"] значение total_width * F.softmax(parameters["widths"], dim=-1)
164   Записывает в parameters["heights"] значение total_width * F.softmax(parameters["heights"], dim=-1)
166 Иначе
167   Записывает в parameters["left"] значение parameters["left"] + self.default_domain[0]
168   Записывает в parameters["bottom"] значение parameters["bottom"] + self.default_domain[2]
170   Записывает в default_bin_width значение (self.default_domain[1] - self.default_domain[0]) / self.bins
171   Записывает в default_bin_height значение (self.default_domain[3] - self.default_domain[2]) / self.bins
173   Записывает в xshift значение torch.log(torch.exp(default_bin_width - self.min_bin_sizes[0]) - 1)
174   Записывает в yshift значение torch.log(torch.exp(default_bin_height - self.min_bin_sizes[1]) - 1)
176   Записывает в parameters["widths"] значение self.min_bin_sizes[0] + F.softplus(parameters["widths"] + xshift)
177   Записывает в parameters["heights"] значение self.min_bin_sizes[1] + F.softplus(parameters["heights"] + yshift)
179   Записывает в domain_width значение torch.sum(parameters["widths"], dim=-1, keepdim=True)
180   Записывает в domain_height значение torch.sum(parameters["heights"], dim=-1, keepdim=True)
181   Записывает в width_resize значение self.clamp_domain(domain_width) / domain_width
182   Записывает в height_resize значение self.clamp_domain(domain_height) / domain_height
184   Записывает в parameters["widths"] значение parameters["widths"] * width_resize
185   Записывает в parameters["heights"] значение parameters["heights"] * height_resize
186   Записывает в parameters["left"] значение parameters["left"] * width_resize
187   Записывает в parameters["bottom"] значение parameters["bottom"] * height_resize
189 Возвращает parameters
```

<a id="sym-2112608"></a>

## binned_spline

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/splines/binned.py, строка 191 · function

```
Tuple[torch.Tensor,torch.Tensor] binned_spline(self, x: torch.Tensor, parameters: Dict[str, torch.Tensor], spline: callable, rev: bool = False)
```

AST · строки 191–278

```
192 Операция — """
    Compute the spline for given bin and spline parameters
    """
195 Записывает в x значение x.movedim(1, -1)
198 Записывает в knot_x значение parameters["left"] + torch.cumsum(parameters["widths"], dim=-1)
199 Записывает в knot_y значение parameters["bottom"] + torch.cumsum(parameters["heights"], dim=-1)
202 Записывает в knot_x значение torch.cat((parameters["left"], knot_x), dim=-1)
203 Записывает в knot_y значение torch.cat((parameters["bottom"], knot_y), dim=-1)
207 Если not rev
208   Записывает в inside значение (knot_x[..., 0] < x) & (x <= knot_x[..., -1])
209 Иначе
210   Записывает в y значение x
211   Записывает в inside значение (knot_y[..., 0] < y) & (y <= knot_y[..., -1])
213 Записывает в knot_x значение knot_x[inside]
214 Записывает в knot_y значение knot_y[inside]
216 Записывает в x_in значение x[inside]
217 Записывает в x_out значение x[~inside]
219 Записывает в scale значение torch.sum(parameters["heights"], dim=-1, keepdim=True) / torch.sum(parameters["widths"], dim=-1, keepdim=True)
220 Записывает в shift значение parameters["bottom"] - scale * parameters["left"]
222 Записывает в scale значение scale[~inside].squeeze(-1)
223 Записывает в shift значение shift[~inside].squeeze(-1)
226 Если not rev
227   Записывает в upper значение torch.searchsorted(knot_x, x_in[..., None])
228 Иначе
229   Записывает в y_in значение x_in
230   Записывает в upper значение torch.searchsorted(knot_y, y_in[..., None])
231 Записывает в lower значение upper - 1
233 Записывает в spline_parameters значение dict()
236 Записывает в spline_parameters["left"] значение torch.gather(knot_x, dim=-1, index=lower).squeeze(-1)
237 Записывает в spline_parameters["right"] значение torch.gather(knot_x, dim=-1, index=upper).squeeze(-1)
238 Записывает в spline_parameters["bottom"] значение torch.gather(knot_y, dim=-1, index=lower).squeeze(-1)
239 Записывает в spline_parameters["top"] значение torch.gather(knot_y, dim=-1, index=upper).squeeze(-1)
242 Цикл — for key, value in parameters.items()
243   Если key in ["left", "bottom", "widths", "heights", "total_width"]
244     Переходит к следующей итерации — continue
246   Записывает в v значение value[inside]
248   Записывает в spline_parameters[f"{key}_left"] значение torch.gather(v, dim=-1, index=lower).squeeze(-1)
249   Записывает в spline_parameters[f"{key}_right"] значение torch.gather(v, dim=-1, index=upper).squeeze(-1)
251 Если not rev
252   Записывает в y значение torch.clone(x)
253   Записывает в log_jac значение y.new_zeros(y.shape)
255   Записывает в y[inside], log_jac[inside] значение spline(x_in, spline_parameters, rev=rev)
256   Записывает в y[~inside], log_jac[~inside] значение scale * x_out + shift, torch.log(scale)
258   Записывает в log_jac_det значение utils.sum_except_batch(log_jac)
260   Записывает в y значение y.movedim(-1, 1)
262   Возвращает y, log_jac_det
263 Иначе
264   Записывает в y значение x
265   Записывает в y_in значение x_in
266   Записывает в y_out значение x_out
268   Записывает в x значение torch.clone(y)
269   Записывает в log_jac значение x.new_zeros(x.shape)
271   Записывает в x[inside], log_jac[inside] значение spline(y_in, spline_parameters, rev=rev)
272   Записывает в x[~inside], log_jac[~inside] значение (y_out - shift) / scale, torch.log(scale)
274   Записывает в log_jac_det значение -utils.sum_except_batch(log_jac)
276   Записывает в x значение x.movedim(-1, 1)
278   Возвращает x, log_jac_det
```

<a id="sym-2112609"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/splines/linear.py, строка 9 · function

```
__init__(self, *args, bins: int = 10, **kwargs)
```

AST · строки 9–10

```
10 Вызывает super().__init__(*args, **kwargs, bins=bins, parameter_counts=None)
```

<a id="sym-2112610"></a>

## _spline1

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/splines/linear.py, строка 12 · function

```
Tuple[torch.Tensor,torch.Tensor] _spline1(self, x: torch.Tensor, parameters: Dict[str, torch.Tensor], rev: bool = False)
```

AST · строки 12–14

```
13 Записывает в left, right, bottom, top значение parameters["left"], parameters["right"], parameters["bottom"], parameters["top"]
14 Возвращает linear_spline(x, left, right, bottom, top, rev=rev)
```

<a id="sym-2112611"></a>

## _spline2

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/splines/linear.py, строка 16 · function

```
Tuple[torch.Tensor,torch.Tensor] _spline2(self, x: torch.Tensor, parameters: Dict[str, torch.Tensor], rev: bool = False)
```

AST · строки 16–18

```
17 Записывает в left, right, bottom, top значение parameters["left"], parameters["right"], parameters["bottom"], parameters["top"]
18 Возвращает linear_spline(x, left, right, bottom, top, rev=rev)
```

<a id="sym-2112612"></a>

## linear_spline

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/splines/linear.py, строка 21 · function

```
Tuple[torch.Tensor,torch.Tensor] linear_spline(x: torch.Tensor, left: torch.Tensor, right: torch.Tensor, bottom: torch.Tensor, top: torch.Tensor, rev: bool = False)
```

AST · строки 21–50

```
22 Операция — """
    Computes a linear spline, connecting each knot with a straight line
    Args:
        x: input tensor
        left: left bin edges for inputs inside the spline domain
        right: same as left
        bottom: same as left
        top: same as left
        rev: whether to run in reverse

    Returns:
        splined output tensor
        log jacobian matrix entries
    """
37 Записывает в dx значение right - left
38 Записывает в dy значение top - bottom
40 Записывает в scale значение dy / dx
41 Записывает в shift значение bottom - scale * left
43 Если not rev
44   Записывает в out значение scale * x + shift
45 Иначе
46   Записывает в out значение (x - shift) / scale
48 Записывает в log_jac значение torch.log(dy) - torch.log(dx)
50 Возвращает out, log_jac
```

<a id="sym-2112613"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/splines/rational_quadratic.py, строка 12 · function

```
__init__(self, *args, bins: int = 10, **kwargs)
```

AST · строки 12–15

```
15 Вызывает super().__init__(*args, bins=bins, parameter_counts={"deltas": bins - 1}, **kwargs)
```

<a id="sym-2112614"></a>

## constrain_parameters

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/splines/rational_quadratic.py, строка 17 · function

```
Dict[str,torch.Tensor] constrain_parameters(self, parameters: Dict[str, torch.Tensor])
```

AST · строки 17–35

```
18 Записывает в parameters значение super().constrain_parameters(parameters)
21 Записывает в deltas значение parameters["deltas"]
24 Записывает в shift значение np.log(np.e - 1)
25 Записывает в deltas значение F.softplus(deltas + shift)
28 Записывает в scale значение torch.sum(parameters["heights"], dim=-1, keepdim=True) / torch.sum(parameters["widths"], dim=-1, keepdim=True)
29 Записывает в scale значение scale.expand(*scale.shape[:-1], 2)
31 Записывает в deltas значение torch.cat((deltas, scale), dim=-1).roll(1, dims=-1)
33 Записывает в parameters["deltas"] значение deltas
35 Возвращает parameters
```

<a id="sym-2112615"></a>

## _spline1

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/splines/rational_quadratic.py, строка 37 · function

```
Tuple[torch.Tensor,torch.Tensor] _spline1(self, x: torch.Tensor, parameters: Dict[str, torch.Tensor], rev: bool = False)
```

AST · строки 37–40

```
38 Записывает в left, right, bottom, top значение parameters["left"], parameters["right"], parameters["bottom"], parameters["top"]
39 Записывает в deltas_left, deltas_right значение parameters["deltas_left"], parameters["deltas_right"]
40 Возвращает rational_quadratic_spline(x, left, right, bottom, top, deltas_left, deltas_right, rev=rev)
```

<a id="sym-2112616"></a>

## _spline2

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/splines/rational_quadratic.py, строка 42 · function

```
Tuple[torch.Tensor,torch.Tensor] _spline2(self, x: torch.Tensor, parameters: Dict[str, torch.Tensor], rev: bool = False)
```

AST · строки 42–45

```
43 Записывает в left, right, bottom, top значение parameters["left"], parameters["right"], parameters["bottom"], parameters["top"]
44 Записывает в deltas_left, deltas_right значение parameters["deltas_left"], parameters["deltas_right"]
45 Возвращает rational_quadratic_spline(x, left, right, bottom, top, deltas_left, deltas_right, rev=rev)
```

<a id="sym-2112617"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/splines/rational_quadratic.py, строка 49 · function

```
None __init__(self, dims_in, dims_c=[], subnet_constructor: Callable = None, bins: int = 10, **kwargs)
```

AST · строки 49–63

```
51 Вызывает super().__init__(dims_in, dims_c, bins=bins, parameter_counts={"deltas": bins - 1}, **kwargs)
53 Записывает в self.channels значение dims_in[0][0]
54 Записывает в self.condition_length значение sum([dims_c[i][0] for i in range(len(dims_c))])
55 Записывает в self.conditional значение len(dims_c) > 0
57 Записывает в num_params значение sum(self.parameter_counts.values())
60 Если self.conditional
61   Записывает в self.subnet значение subnet_constructor(self.condition_length, self.channels * num_params)
62 Иначе
63   Записывает в self.spline_parameters значение nn.Parameter(torch.zeros(self.channels * num_params, *dims_in[0][1:]))
```

<a id="sym-2112618"></a>

## constrain_parameters

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/splines/rational_quadratic.py, строка 66 · function

```
Dict[str,torch.Tensor] constrain_parameters(self, parameters: Dict[str, torch.Tensor])
```

AST · строки 66–84

```
67 Записывает в parameters значение super().constrain_parameters(parameters)
70 Записывает в deltas значение parameters["deltas"]
73 Записывает в shift значение np.log(np.e - 1)
74 Записывает в deltas значение F.softplus(deltas + shift)
77 Записывает в scale значение torch.sum(parameters["heights"], dim=-1, keepdim=True) / torch.sum(parameters["widths"], dim=-1, keepdim=True)
78 Записывает в scale значение scale.expand(*scale.shape[:-1], 2)
80 Записывает в deltas значение torch.cat((deltas, scale), dim=-1).roll(1, dims=-1)
82 Записывает в parameters["deltas"] значение deltas
84 Возвращает parameters
```

<a id="sym-2112619"></a>

## output_dims

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/splines/rational_quadratic.py, строка 86 · function

```
List[Tuple[int]] output_dims(self, input_dims: List[Tuple[int]])
```

AST · строки 86–87

```
87 Возвращает input_dims
```

<a id="sym-2112620"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/splines/rational_quadratic.py, строка 89 · function

```
Tuple[Tuple[torch.Tensor],torch.Tensor] forward(self, x_or_z: Iterable[torch.Tensor], c: Iterable[torch.Tensor] = None, rev: bool = False, jac: bool = True)
```

AST · строки 89–100

```
92 Если self.conditional
93   Записывает в parameters значение self.subnet(torch.cat(c, dim=1).float())
94 Иначе
95   Записывает в parameters значение self.spline_parameters.unsqueeze(0).repeat_interleave(x_or_z[0].shape[0], dim=0)
96 Записывает в parameters значение self.split_parameters(parameters, self.channels)
97 Записывает в parameters значение self.constrain_parameters(parameters)
99 Записывает в y, jac значение self.binned_spline(x=x_or_z[0], parameters=parameters, spline=self.spline, rev=rev)
100 Возвращает (y,), jac
```

<a id="sym-2112621"></a>

## spline

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/splines/rational_quadratic.py, строка 102 · function

```
Tuple[torch.Tensor,torch.Tensor] spline(self, x: torch.Tensor, parameters: Dict[str, torch.Tensor], rev: bool = False)
```

AST · строки 102–105

```
103 Записывает в left, right, bottom, top значение parameters["left"], parameters["right"], parameters["bottom"], parameters["top"]
104 Записывает в deltas_left, deltas_right значение parameters["deltas_left"], parameters["deltas_right"]
105 Возвращает rational_quadratic_spline(x, left, right, bottom, top, deltas_left, deltas_right, rev=rev)
```

<a id="sym-2112622"></a>

## rational_quadratic_spline

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/modules/splines/rational_quadratic.py, строка 107 · function

```
Tuple[torch.Tensor,torch.Tensor] rational_quadratic_spline(x: torch.Tensor, left: torch.Tensor, right: torch.Tensor, bottom: torch.Tensor, top: torch.Tensor, deltas_left: torch.Tensor, deltas_right: torch.Tensor, rev: bool = False, )
```

AST · строки 107–179

```
116 Операция — """
    Compute the rational-quadratic spline with the algorithm described in arXiv:1906.04032
    Forward output is defined for each bin by the fraction
    ..math::
        z = f(x) = \\frac{ \\beta_0 + \\beta_1 x + \\beta_2 x^2 }{ 1 + \\beta_3 x + \\beta_4 x^2 }

    where the \\beta are constrained to yield a smooth function over all bins
    Args:
        x: input tensor
        left: left bin edges for inputs inside the spline domain
        right: same as left
        bottom: same as left
        top: same as left
        deltas_left: spline derivatives at the left and bottom bin edge
        deltas_right: spline derivatives at the right and top bin edge
        rev: whether to run in reverse

    Returns:
        splined output tensor
        log jacobian matrix entries
    """
139 Записывает в xk значение left
140 Записывает в xkp значение right
141 Записывает в yk значение bottom
142 Записывает в ykp значение top
143 Записывает в dk значение deltas_left
144 Записывает в dkp значение deltas_right
147 Записывает в dx значение xkp - xk
148 Записывает в dy значение ykp - yk
149 Записывает в sk значение dy / dx
151 Если not rev
152   Записывает в xi значение (x - xk) / dx
155   Записывает в numerator значение dy * (sk * xi ** 2 + dk * xi * (1 - xi))
156   Записывает в denominator значение sk + (dkp + dk - 2 * sk) * xi * (1 - xi)
157   Записывает в out значение yk + numerator / denominator
158 Иначе
159   Записывает в y значение x
161   Записывает в a значение dy * (sk - dk) + (y - yk) * (dkp + dk - 2 * sk)
162   Записывает в b значение dy * dk - (y - yk) * (dkp + dk - 2 * sk)
163   Записывает в c значение -sk * (y - yk)
166   Записывает в discriminant значение b ** 2 - 4 * a * c
167   Если not torch.all(discriminant >= 0)
168     Выбрасывает исключение — raise(RuntimeError(f"Discriminant must be positive, but is violated by {torch.min(discriminant)}"))
170   Записывает в xi значение 2 * c / (-b - torch.sqrt(discriminant))
172   Записывает в out значение xi * dx + xk
175 Записывает в numerator значение sk ** 2 * (dkp * xi ** 2 + 2 * sk * xi * (1 - xi) + dk * (1 - xi) ** 2)
176 Записывает в denominator значение (sk + (dkp + dk - 2 * sk) * xi * (1 - xi)) ** 2
177 Записывает в log_jac значение torch.log(numerator) - torch.log(denominator)
179 Возвращает out, log_jac
```

<a id="sym-2112623"></a>

## output_dims_compatible

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/utils.py, строка 10 · function

```
output_dims_compatible(invertible_module)
```

AST · строки 10–25

```
11 Операция — """
    Hack to get output dimensions from any module as
    SequenceINN and GraphINN do not work with input/output shape API.
    """
15 Записывает в no_output_dims значение ( hasattr(invertible_module, "force_tuple_output") and not invertible_module.force_tuple_output )
19 Если not no_output_dims
20   Возвращает invertible_module.output_dims(invertible_module.dims_in)
21 Иначе
22   Защищённый блок — try
23     Возвращает invertible_module.output_dims(None)
24     Обработчик исключения — except TypeError
25       Выбрасывает исключение — raise NotImplementedError(f"Can't determine output dimensions for {invertible_module.__class__}.")
```

<a id="sym-2112624"></a>

## f_except

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/utils.py, строка 28 · function

```
f_except(f: Callable, x: torch.Tensor, *dim, **kwargs)
```

AST · строки 28–36

```
29 Операция — """ Apply f on all dimensions except those specified in dim """
30 Записывает в result значение x
31 Записывает в dimensions значение [d for d in range(x.dim()) if d not in dim]
33 Если not dimensions
34   Выбрасывает исключение — raise ValueError(f"Cannot exclude dims {dim} from x with shape {x.shape}: No dimensions left.")
36 Возвращает f(result, dim=dimensions, **kwargs)
```

<a id="sym-2112625"></a>

## sum_except

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/utils.py, строка 39 · function

```
sum_except(x: torch.Tensor, *dim)
```

AST · строки 39–41

```
40 Операция — """ Sum all dimensions of x except the ones specified in dim """
41 Возвращает f_except(torch.sum, x, *dim)
```

<a id="sym-2112626"></a>

## sum_except_batch

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/utils.py, строка 44 · function

```
sum_except_batch(x)
```

AST · строки 44–46

```
45 Операция — """ Sum all dimensions of x except the first (batch) dimension """
46 Возвращает sum_except(x, 0)
```

<a id="sym-2112627"></a>

## force_to

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/utils.py, строка 49 · function

```
Any force_to(obj: Any, *args, **kwargs)
```

AST · строки 49–82

```
50 Операция — """
    Applies `.to()` on all tensors in the object structure of obj.
    Use this as long as https://github.com/pytorch/pytorch/issues/7795 is unresolved.
    """
54 Записывает в applied_stack значение set()
56 Вложенное определение — def _deep_to(obj):
82 Возвращает _deep_to(obj)
```

<a id="sym-2112628"></a>

## force_to::_deep_to

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/utils.py, строка 56 · function

```
force_to::_deep_to(obj)
```

AST · строки 56–80

```
57 Операция — """ Applies `fn` to all tensors referenced in `obj` """
58 Записывает в obj_id значение id(obj)
59 Если obj_id in applied_stack
60   Выбрасывает исключение — raise ValueError(f"Cannot call deep_to(...) on self-referential structure.")
61 Вызывает applied_stack.add(obj_id)
63 Если torch.is_tensor(obj)
64   Записывает в obj значение obj.to(*args, **kwargs)
65 Иначе, если isinstance(obj, dict)
66   Цикл — for key, value in obj.items()
67     Записывает в obj[key] значение _deep_to(value)
68 Иначе, если isinstance(obj, list)
69   Цикл — for i, value in enumerate(obj)
70     Записывает в obj[i] значение _deep_to(value)
71 Иначе, если isinstance(obj, tuple)
72   Записывает в obj значение tuple( _deep_to(value) for value in obj )
76 Иначе, если hasattr(obj, '__dict__')
77   Вызывает _deep_to(obj.__dict__)
79 Вызывает applied_stack.remove(obj_id)
80 Возвращает obj
```

<a id="sym-2112629"></a>

## tuple_free_forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/utils.py, строка 85 · function

```
Tuple[torch.Tensor,Union[torch.Tensor,None]] tuple_free_forward(module, data: torch.Tensor, *args, **kwargs)
```

AST · строки 85–97

```
86 Защищённый блок — try
87   Записывает в is_tuple_module значение module.force_tuple_output
88   Обработчик исключения — except AttributeError
89     Записывает в is_tuple_module значение True
91 Если is_tuple_module
92   Записывает в data значение data,
93 Записывает в out, jac значение module(data, *args, **kwargs)
95 Если is_tuple_module
96   Записывает в out, значение out
97 Возвращает out, jac
```

<a id="sym-2112630"></a>

## tuple_free_batch_forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/utils.py, строка 100 · function

```
Tuple[torch.Tensor,Union[torch.Tensor,None]] tuple_free_batch_forward(module, data: torch.Tensor, batch_size, loader_kwargs=None, device=None, **forward_kwargs)
```

AST · строки 100–136

```
102 Операция — """
    Executes a module on the passed data in batches.

    A dataloader is used to push the data to cuda if the data is on the cpu.
    You can specify workers etc. via loader_kwargs.
    """
108 Если loader_kwargs is None
109   Записывает в loader_kwargs значение dict()
111 Записывает в target_device значение data.device
112 Записывает в outs значение []
113 Записывает в jacs значение []
115 Если data.device == torch.device("cpu")
116   Записывает в dataset значение TensorDataset(data)
117   Записывает в dataloader значение DataLoader(dataset, batch_size=batch_size, **loader_kwargs)
118 Иначе
119   Если len(loader_kwargs) == 0
120     Выбрасывает исключение — raise ValueError("Can't use loader_kwargs with non-cpu data.")
121   Записывает в dataloader значение data.split(batch_size)
123 Цикл — for (batch,) in dataloader
124   Записывает в out, jac значение tuple_free_forward(module, batch.to(device), **forward_kwargs)
125   Вызывает outs.append(out.to(target_device))
126   Если jac is None
127     Вызывает jacs.append(None)
128   Иначе
129     Вызывает jacs.append(jac.to(target_device))
131 Записывает в out_cat значение torch.cat(outs)
132 Если all(jac is not None for jac in jacs)
133   Записывает в jac_cat значение torch.cat(jacs)
134 Иначе
135   Записывает в jac_cat значение None
136 Возвращает out_cat, jac_cat
```

<a id="sym-2112631"></a>

## _get_node_type_for_plotting

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/utils.py, строка 139 · function

```
_get_node_type_for_plotting(n)
```

AST · строки 139–145

```
140 Записывает в node_type значение n.module
141 Если node_type == None
142   Записывает в node_type значение n.__repr__().split(" ")[0]
143 Иначе
144   Записывает в node_type значение node_type._get_name()
145 Возвращает node_type
```

<a id="sym-2112632"></a>

## _reverse_edges

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/utils.py, строка 148 · function

```
_reverse_edges(edges)
```

AST · строки 148–154

```
149 Записывает в rev_edges значение {}
150 Цикл — for node_out, node_ins in edges.items()
151   Цикл — for node_in in node_ins
152     Записывает в rev_edges[node_in] значение node_out
154 Возвращает rev_edges
```

<a id="sym-2112633"></a>

## _get_edges

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/utils.py, строка 157 · function

```
_get_edges(nodes, rev=False)
```

AST · строки 157–171

```
158 Записывает в edges_out_to_in значение {node_b: [node_a for node_a in node_b.inputs] for node_b in nodes if node_b.inputs}
161 Записывает в cond_edges_out_to_in значение {node_b: [node_a for node_a in node_b.conditions] for node_b in nodes if node_b.conditions}
164 Если not rev
165   Записывает в edges значение _reverse_edges(edges_out_to_in)
166   Записывает в cond_edges значение _reverse_edges(cond_edges_out_to_in)
167 Иначе
168   Записывает в edges значение edges_out_to_in
169   Записывает в cond_edges значение cond_edges_out_to_in
171 Возвращает edges, cond_edges
```

<a id="sym-2112634"></a>

## plot_graph

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/FrEIA/utils.py, строка 174 · function

```
None plot_graph(nodes: Iterable, path: str, filename: str)
```

AST · строки 174–213

```
175 Операция — """
    Generates a plot of the GraphINN and stores it as pdf and dot file

    Parameters:
        path: Directory to store the plots in. Must exist previous to plotting
        filename: Name of the newly generated plots
    """
182 Если not os.path.exists(path)
183   Выбрасывает исключение — raise Exception("Path %s does not exist." % path)
185 Операция — import graphviz as g
187 Записывает в G значение g.Digraph()
188 Цикл — for n in nodes
189   Записывает в node_type значение _get_node_type_for_plotting(n)
190   Вызывает G.node(str(id(n)), node_type)
192 Записывает в edges, cond_edges значение _get_edges(nodes, rev=True)
194 Цикл — for key, value in edges.items()
195   Цикл — for idx, v in enumerate(value)
196     Записывает в dims значение key.input_dims[idx]
197     Записывает в label значение '(' + ','.join(str(d) for d in dims) + ')'
198     Вызывает G.edge(str(id(v[0])), str(id(key)), label=label)
200 Цикл — for key, value in cond_edges.items()
201   Цикл — for idx, v in enumerate(value)
202     Записывает в dims значение v.output_dims[0]
203     Записывает в label значение '(' + ','.join(str(d) for d in dims) + ')'
204     Вызывает G.edge(str(id(v)), str(id(key)), label=label)
206 Записывает в file_path значение os.path.abspath(os.path.join(path, filename))
207 Защищённый блок — try
208   Вызывает G.render(file_path)
209   Обработчик исключения — except g.backend.execute.ExecutableNotFound
210     Выбрасывает исключение — raise Exception( "Skipped plotting graph since graphviz backend is not installed. " "Try installing it via 'sudo apt-get install graphviz'" )
```

<a id="sym-2112635"></a>

## so3_to_SO3

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/barf/rotations.py, строка 38 · function

```
so3_to_SO3(self, w)
```

AST · строки 38–45

```
39 Записывает в wx значение self.skew_symmetric(w)
40 Записывает в theta значение w.norm(dim=-1)[..., None, None]
41 Записывает в I значение torch.eye(3, device=w.device, dtype=torch.float32)
42 Записывает в A значение self.taylor_A(theta)
43 Записывает в B значение self.taylor_B(theta)
44 Записывает в R значение I + A * wx + B * wx @ wx
45 Возвращает R
```

<a id="sym-2112636"></a>

## SO3_to_so3

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/barf/rotations.py, строка 47 · function

```
SO3_to_so3(self, R, eps=1e-7)
```

AST · строки 47–57

```
48 Записывает в trace значение R[..., 0, 0] + R[..., 1, 1] + R[..., 2, 2]
49 Записывает в theta значение ((trace - 1) / 2).clamp(-1 + eps, 1 - eps).acos_()[ ..., None, None ] % np.pi
52 Записывает в lnR значение ( 1 / (2 * self.taylor_A(theta) + 1e-8) * (R - R.transpose(-2, -1)) )
55 Записывает в w0, w1, w2 значение lnR[..., 2, 1], lnR[..., 0, 2], lnR[..., 1, 0]
56 Записывает в w значение torch.stack([w0, w1, w2], dim=-1)
57 Возвращает w
```

<a id="sym-2112637"></a>

## se3_to_SE3

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/barf/rotations.py, строка 59 · function

```
se3_to_SE3(self, wu)
```

AST · строки 59–70

```
60 Записывает в w, u значение wu.split([3, 3], dim=-1)
61 Записывает в wx значение self.skew_symmetric(w)
62 Записывает в theta значение w.norm(dim=-1)[..., None, None]
63 Записывает в I значение torch.eye(3, device=w.device, dtype=torch.float32)
64 Записывает в A значение self.taylor_A(theta)
65 Записывает в B значение self.taylor_B(theta)
66 Записывает в C значение self.taylor_C(theta)
67 Записывает в R значение I + A * wx + B * wx @ wx
68 Записывает в V значение I + B * wx + C * wx @ wx
69 Записывает в Rt значение torch.cat([R, (V @ u[..., None])], dim=-1)
70 Возвращает Rt
```

<a id="sym-2112638"></a>

## SE3_to_se3

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/barf/rotations.py, строка 72 · function

```
SE3_to_se3(self, Rt, eps=1e-8)
```

AST · строки 72–83

```
73 Записывает в R, t значение Rt.split([3, 1], dim=-1)
74 Записывает в w значение self.SO3_to_so3(R)
75 Записывает в wx значение self.skew_symmetric(w)
76 Записывает в theta значение w.norm(dim=-1)[..., None, None]
77 Записывает в I значение torch.eye(3, device=w.device, dtype=torch.float32)
78 Записывает в A значение self.taylor_A(theta)
79 Записывает в B значение self.taylor_B(theta)
80 Записывает в invV значение I - 0.5 * wx + (1 - A / (2 * B)) / (theta**2 + eps) * wx @ wx
81 Записывает в u значение (invV @ t)[..., 0]
82 Записывает в wu значение torch.cat([w, u], dim=-1)
83 Возвращает wu
```

<a id="sym-2112639"></a>

## skew_symmetric

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/barf/rotations.py, строка 85 · function

```
skew_symmetric(self, w)
```

AST · строки 85–96

```
86 Записывает в w0, w1, w2 значение w.unbind(dim=-1)
87 Записывает в O значение torch.zeros_like(w0)
88 Записывает в wx значение torch.stack( [ torch.stack([O, -w2, w1], dim=-1), torch.stack([w2, O, -w0], dim=-1), torch.stack([-w1, w0, O], dim=-1), ], dim=-2, )
96 Возвращает wx
```

<a id="sym-2112640"></a>

## taylor_A

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/barf/rotations.py, строка 98 · function

```
taylor_A(self, x, nth=10)
```

AST · строки 98–106

```
100 Записывает в ans значение torch.zeros_like(x)
101 Записывает в denom значение 1.0
102 Цикл — for i in range(nth + 1)
103   Если i > 0
104     Обновляет denom операцией *= с (2 * i) * (2 * i + 1)
105   Записывает в ans значение ans + (-1) ** i * x ** (2 * i) / denom
106 Возвращает ans
```

<a id="sym-2112641"></a>

## taylor_B

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/barf/rotations.py, строка 108 · function

```
taylor_B(self, x, nth=10)
```

AST · строки 108–115

```
110 Записывает в ans значение torch.zeros_like(x)
111 Записывает в denom значение 1.0
112 Цикл — for i in range(nth + 1)
113   Обновляет denom операцией *= с (2 * i + 1) * (2 * i + 2)
114   Записывает в ans значение ans + (-1) ** i * x ** (2 * i) / denom
115 Возвращает ans
```

<a id="sym-2112642"></a>

## taylor_C

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/barf/rotations.py, строка 117 · function

```
taylor_C(self, x, nth=10)
```

AST · строки 117–124

```
119 Записывает в ans значение torch.zeros_like(x)
120 Записывает в denom значение 1.0
121 Цикл — for i in range(nth + 1)
122   Обновляет denom операцией *= с (2 * i + 2) * (2 * i + 3)
123   Записывает в ans значение ans + (-1) ** i * x ** (2 * i) / denom
124 Возвращает ans
```

<a id="sym-2112643"></a>

## se3_to_SE3

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/barf/rotations.py, строка 127 · function

```
Tensor se3_to_SE3(wu: Tensor)
```

AST · строки 127–129

```
128 Записывает в lie значение Lie()
129 Возвращает lie.se3_to_SE3(wu)
```

<a id="sym-2112644"></a>

## SE3_to_se3

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/barf/rotations.py, строка 131 · function

```
Tensor SE3_to_se3(Rt: Tensor)
```

AST · строки 131–134

```
133 Записывает в lie значение Lie()
134 Возвращает lie.SE3_to_se3(Rt)
```

<a id="sym-2112645"></a>

## _opencv_lens_distortion

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/nerfacc/cameras.py, строка 38 · function

```
Tensor _opencv_lens_distortion(uv: Tensor, params: Tensor)
```

AST · строки 38–52

```
39 Операция — """The opencv camera distortion of {k1, k2, p1, p2, k3, k4, k5, k6}.

    See https://docs.opencv.org/3.4/d9/d0c/group__calib3d.html for more details.
    """
43 Записывает в k1, k2, p1, p2, k3, k4, k5, k6 значение torch.unbind(params, dim=-1)
44 Записывает в s1, s2, s3, s4 значение 0, 0, 0, 0
45 Записывает в u, v значение torch.unbind(uv, dim=-1)
46 Записывает в r2 значение u * u + v * v
47 Записывает в r4 значение r2**2
48 Записывает в r6 значение r4 * r2
49 Записывает в ratial значение (1 + k1 * r2 + k2 * r4 + k3 * r6) / (1 + k4 * r2 + k5 * r4 + k6 * r6)
50 Записывает в fx значение 2 * p1 * u * v + p2 * (r2 + 2 * u * u) + s1 * r2 + s2 * r4
51 Записывает в fy значение 2 * p2 * u * v + p1 * (r2 + 2 * v * v) + s3 * r2 + s4 * r4
52 Возвращает torch.stack([u * ratial + fx, v * ratial + fy], dim=-1)
```

<a id="sym-2112646"></a>

## _compute_residual_and_jacobian

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/nerfacc/cameras.py, строка 56 · function

```
Tuple[Tensor,Tensor,Tensor,Tensor,Tensor,Tensor] _compute_residual_and_jacobian( x: Tensor, y: Tensor, xd: Tensor, yd: Tensor, params: Tensor )
```

AST · строки 56–103

```
59 Операция — assert params.shape[-1] == 8
61 Записывает в k1, k2, p1, p2, k3, k4, k5, k6 значение torch.unbind(params, dim=-1)
67 Записывает в r значение x * x + y * y
68 Записывает в alpha значение 1.0 + r * (k1 + r * (k2 + r * k3))
69 Записывает в beta значение 1.0 + r * (k4 + r * (k5 + r * k6))
70 Записывает в d значение alpha / beta
83 Записывает в fx значение d * x + 2 * p1 * x * y + p2 * (r + 2 * x * x) - xd
84 Записывает в fy значение d * y + 2 * p2 * x * y + p1 * (r + 2 * y * y) - yd
87 Записывает в alpha_r значение k1 + r * (2.0 * k2 + r * (3.0 * k3))
88 Записывает в beta_r значение k4 + r * (2.0 * k5 + r * (3.0 * k6))
91 Записывает в d_r значение (alpha_r * beta - alpha * beta_r) / (beta * beta)
92 Записывает в d_x значение 2.0 * x * d_r
93 Записывает в d_y значение 2.0 * y * d_r
96 Записывает в fx_x значение d + d_x * x + 2.0 * p1 * y + 6.0 * p2 * x
97 Записывает в fx_y значение d_y * x + 2.0 * p1 * x + 2.0 * p2 * y
100 Записывает в fy_x значение d_x * y + 2.0 * p2 * y + 2.0 * p1 * x
101 Записывает в fy_y значение d + d_y * y + 2.0 * p2 * x + 6.0 * p1 * y
103 Возвращает fx, fy, fx_x, fx_y, fy_x, fy_y
```

<a id="sym-2112647"></a>

## _opencv_lens_undistortion

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/Lib/site-packages/nerfacc/cameras.py, строка 107 · function

```
Tensor _opencv_lens_undistortion( uv: Tensor, params: Tensor, eps: float = 1e-6, iters: int = 10 )
```

AST · строки 107–149

```
110 Операция — """Same as opencv_lens_undistortion(), but native PyTorch.

    Took from with bug fix and modification.
    https://github.com/nerfstudio-project/nerfstudio/blob/ec603634edbd61b13bdf2c598fda8c993370b8f7/nerfstudio/cameras/camera_utils.py
    """
115 Операция — assert uv.shape[-1] == 2
116 Операция — assert params.shape[-1] in [0, 1, 2, 4, 8]
118 Если params.shape[-1] == 0
119   Возвращает uv
120 Иначе, если params.shape[-1] < 8
121   Записывает в params значение F.pad(params, (0, 8 - params.shape[-1]), "constant", 0.0)
122 Операция — assert params.shape[-1] == 8
125 Записывает в x, y значение x0, y0 = torch.unbind(uv, dim=-1)
127 Записывает в zeros значение torch.zeros_like(x)
128 Цикл — for _ in range(iters)
129   Записывает в fx, fy, fx_x, fx_y, fy_x, fy_y значение _compute_residual_and_jacobian( x=x, y=y, xd=x0, yd=y0, params=params )
132   Записывает в denominator значение fy_x * fx_y - fx_x * fy_y
133   Записывает в mask значение torch.abs(denominator) > eps
135   Если torch.any(mask == 0)
136     Вызывает print( "_opencv_lens_undistortion: Undistortion of rays not numerically stable!" )
141   Записывает в x_numerator значение fx * fy_y - fy * fx_y
142   Записывает в y_numerator значение fy * fx_x - fx * fy_x
143   Записывает в step_x значение torch.where(mask, x_numerator / denominator, zeros)
144   Записывает в step_y значение torch.where(mask, y_numerator / denominator, zeros)
146   Записывает в x значение x + step_x
147   Записывает в y значение y + step_y
149 Возвращает torch.stack([x, y], dim=-1)
```

<a id="sym-2112648"></a>

## make_intrinsics_matrix

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/calib_funcs.py, строка 21 · function

```
np.ndarray make_intrinsics_matrix(fx: float, fy: float, cx: float, cy: float)
```

AST · строки 21–22

```
22 Возвращает np.array([[fx, 0, cx], [0, fy, cy], [0, 0, 1.0]])
```

<a id="sym-2112649"></a>

## get_range

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/calib_funcs.py, строка 24 · function

```
get_range(point_coords: np.ndarray)
```

AST · строки 24–33

```
25 Возвращает tuple( np.concatenate( ( point_coords.min(axis=0).min(axis=0, keepdims=True), point_coords.max(axis=0).max(axis=0, keepdims=True), ), axis=0, ).T.flatten() )
```

<a id="sym-2112650"></a>

## make_rotation_matrices

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/calib_funcs.py, строка 35 · function

```
np.ndarray make_rotation_matrices( r_vecs: np.ndarray, )
```

AST · строки 35–45

```
38 Операция — assert len(r_vecs.shape) == 2
39 Операция — assert r_vecs.shape[1] == 3
40 Записывает в num_images значение r_vecs.shape[0]
41 Записывает в r_mats значение []
42 Цикл — for i in range(num_images)
43   Вызывает r_mats.append(cv2.Rodrigues(r_vecs[i, :])[0])
45 Возвращает np.array(r_mats)
```

<a id="sym-2112651"></a>

## render_stmap

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/calib_funcs.py, строка 47 · function

```
render_stmap(distortion_map, undistortion_map)
```

AST · строки 47–57

```
48 Записывает в image_width значение distortion_map.shape[0]
49 Записывает в image_height значение distortion_map.shape[1]
51 Записывает в img значение np.zeros((image_height, image_width, 4), dtype=np.float32)
53 Записывает в B, G, R, A значение (0, 1, 2, 3)
54 Записывает в img[:, :, [R,G]] значение np.swapaxes(undistortion_map, 0, 1)
55 Записывает в img[:, :, [B,A]] значение np.swapaxes(distortion_map, 0, 1)
57 Возвращает img
```

<a id="sym-2112652"></a>

## compute_displacement_map

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/calib_funcs.py, строка 59 · function

```
Tuple[Tensor,Tensor] compute_displacement_map( distortion: LensDistortion, intrinsics: Tuple[float, float, float, float], resolution_wh: Tuple[int, int], resolution_stmap: Tuple[int, int], )
```

AST · строки 59–94

```
66 Записывает в prev_time значение start_timing()
68 Записывает в uv_range значение CamGroup.sensor_coord_range( resolution_wh=resolution_wh, intrinsics=intrinsics, distortion=None, )
74 Записывает в distortion_map значение distortion.st_map( stmap_resolution=resolution_stmap, image_resolution=resolution_wh, intrinsics=intrinsics, uv_range=uv_range, sensor_to_frustum=True, )
82 Записывает в undistortion_map значение distortion.st_map( stmap_resolution=resolution_stmap, image_resolution=resolution_wh, intrinsics=intrinsics, uv_range=uv_range, sensor_to_frustum=False, )
90 Записывает в prev_time значение log_timing_metrics(prev_time, "calib_func.compute_displacement_map", "Compute ST Map")
92 Вызывает stop_timing()
94 Возвращает distortion_map, undistortion_map
```

<a id="sym-2112653"></a>

## project_points_cv

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/calib_funcs.py, строка 96 · function

```
np.ndarray project_points_cv( object_points: np.ndarray, r_vecs: np.ndarray, t_vecs: np.ndarray, camera_matrix: np.ndarray, dist_coeffs: np.ndarray, )
```

AST · строки 96–118

```
104 Записывает в num_frames, num_points, _ значение object_points.shape
105 Записывает в points_all_frames значение np.zeros((num_frames, num_points, 2))
107 Цикл — for frame_index in range(num_frames)
108   Записывает в projected_points, _ значение cv2.projectPoints( objectPoints=object_points[frame_index, :, :].astype(np.float32), rvec=r_vecs[frame_index], tvec=t_vecs[frame_index], cameraMatrix=camera_matrix, distCoeffs=dist_coeffs, )
116   Записывает в points_all_frames[frame_index, :, :] значение projected_points.reshape(num_points, 2)
118 Возвращает points_all_frames
```

<a id="sym-2112654"></a>

## compute_rmse

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/calib_funcs.py, строка 120 · function

```
Tensor compute_rmse(observed_pixels: Tensor, projected_pixels: Tensor)
```

AST · строки 120–127

```
121 Записывает в observed_pixels значение observed_pixels.reshape(-1, 2)
122 Записывает в projected_pixels значение projected_pixels.reshape(observed_pixels.shape)
124 Записывает в diff значение observed_pixels - projected_pixels
125 Записывает в rmse значение torch.sqrt(torch.sum(torch.square(diff) / observed_pixels.shape[0]))
127 Возвращает rmse
```

<a id="sym-2112655"></a>

## calibrate_with_opencv

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/calib_funcs.py, строка 129 · function

```
Tuple[np.ndarray,np.ndarray,np.ndarray] calibrate_with_opencv( solver, point_coords, pixel_coords, train_frames: list[int], val_frames: list[int], intrinsics_guess: np.ndarray, resolution_wh: Tuple[int, int], )
```

AST · строки 129–204

```
138 Записывает в num_images значение point_coords.shape[0]
141 Записывает в r_vecs значение np.zeros((num_images, 3), dtype=np.float32)
142 Записывает в t_vecs значение np.zeros((num_images, 3), dtype=np.float32)
145 Записывает в (train_rmse, camera_matrix, dist_coeffs, r_vecs_train, t_vecs_train) значение cv2.calibrateCamera( objectPoints=point_coords[train_frames, :, :].astype(np.float32), imagePoints=pixel_coords[train_frames, :, :].astype(np.float32), imageSize=resolution_wh, cameraMatrix=intrinsics_guess, distCoeffs=None, flags=cv2.CALIB_USE_INTRINSIC_GUESS, )
155 Записывает в r_vecs[train_frames, :] значение np.array(r_vecs_train).reshape(-1, 3)
156 Записывает в t_vecs[train_frames, :] значение np.array(t_vecs_train).reshape(-1, 3)
159 Записывает в r_vecs_val значение []
160 Записывает в t_vecs_val значение []
162 Цикл — for frame in val_frames
163   Записывает в (retval_val, r_vec_val, t_vec_val) значение cv2.solvePnP( objectPoints=point_coords[frame, :, :].astype(np.float32), imagePoints=pixel_coords[frame, :, :].astype(np.float32), cameraMatrix=camera_matrix, distCoeffs=dist_coeffs, )
169   Вызывает r_vecs_val.append(r_vec_val)
170   Вызывает t_vecs_val.append(t_vec_val)
173 Записывает в projected_points_val значение project_points_cv( object_points=point_coords[val_frames, :, :], r_vecs=r_vecs_val, t_vecs=t_vecs_val, camera_matrix=camera_matrix, dist_coeffs=dist_coeffs, )
181 Записывает в val_rmse значение compute_rmse( observed_pixels=torch.from_numpy(pixel_coords[val_frames, :, :]), projected_pixels=torch.from_numpy(projected_points_val) )
187 Записывает в r_vecs[val_frames, :] значение np.array(r_vecs_val).reshape(-1, 3)
188 Записывает в t_vecs[val_frames, :] значение np.array(t_vecs_val).reshape(-1, 3)
190 Вызывает stop_timing()
192 Записывает в fx значение camera_matrix[0][0]
193 Записывает в fy значение camera_matrix[1][1]
194 Записывает в cx значение camera_matrix[0][2]
195 Записывает в cy значение camera_matrix[1][2]
197 Записывает в k1, k2, p1, p2, k3 значение dist_coeffs.flatten()
199 Вызывает print(f"opencv focal length=({fx:.9f}, {fy:.9f})")
200 Вызывает print(f"opencv image center=({cx:.9f}, {cy:.9f})")
201 Вызывает print(f"opencv distortion=({k1:.9f}, {k2:.9f}, {p1:.9f}, {p2:.9f}, {k3:.9f})")
202 Вызывает print(f"opencv train rmse={float(train_rmse):.9f}, val rmse={float(val_rmse):.9f}")
204 Возвращает (dist_coeffs, r_vecs, t_vecs)
```

<a id="sym-2112656"></a>

## calibrate_with_neural_net

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/calib_funcs.py, строка 206 · function

```
Tuple[np.ndarray,LensDistortion,np.ndarray,np.ndarray,float,float] calibrate_with_neural_net( solver, point_coords: Tensor, pixel_coords: Tensor, train_frames: list[int], val_frames: list[int], cam_group: CamGroup, resolution_wh: Tuple[int, int], )
```

AST · строки 206–431

```
215 Записывает в num_images, num_points, _ значение point_coords.shape
218 Операция — assert point_coords.shape[2] == 3
221 Операция — assert pixel_coords.shape[2] == 2
224 Операция — assert pixel_coords.shape[0] == num_images
225 Операция — assert pixel_coords.shape[1] == num_points
228 Записывает в train_dataset значение CornersDataset( pixels=pixel_coords[train_frames, :, :], frame_inds=torch.tensor(train_frames), resolution_wh=resolution_wh, )
234 Записывает в val_dataset значение CornersDataset( pixels=pixel_coords[val_frames, :, :], frame_inds=torch.tensor(val_frames), resolution_wh=resolution_wh, )
241 Записывает в batch_size значение 256
242 Записывает в train_dataloader значение DataLoader(train_dataset, batch_size=batch_size)
243 Записывает в val_dataloader значение DataLoader(val_dataset, batch_size=batch_size)
246 Записывает в num_epochs значение 1
247 Записывает в num_validation_epochs значение 1
249 Записывает в lr_cam_params значение 1e-5
250 Записывает в lr_distortion значение 1e-6
252 Записывает в lr_schedule_pct_start значение 0.3
255 Записывает в optimizer_train значение torch.optim.Adam( [ {"params": cam_group.cam_params, "lr": lr_cam_params}, {"params": cam_group.distortion.parameters(), "lr": lr_distortion}, ] )
264 Записывает в num_batches_per_epoch_train значение math.ceil(len(train_dataset) / batch_size)
266 Записывает в scheduler_train значение torch.optim.lr_scheduler.OneCycleLR( optimizer_train, max_lr=[lr_cam_params, lr_distortion], total_steps=num_epochs * num_batches_per_epoch_train, pct_start=lr_schedule_pct_start, )
274 Записывает в optimizer_val значение torch.optim.Adam( [ {"params": cam_group.cam_params, "lr": lr_cam_params}, ] )
281 Записывает в num_batches_per_epoch_val значение math.ceil(len(val_dataset) / batch_size)
283 Записывает в scheduler_val значение torch.optim.lr_scheduler.OneCycleLR( optimizer_val, max_lr=[lr_cam_params], total_steps=num_validation_epochs * num_batches_per_epoch_val, pct_start=lr_schedule_pct_start, )
291 Записывает в val_extrinsics_mask значение torch.zeros_like(cam_group.cam_params.data)
292 Цикл — for i in val_frames
293   Записывает в val_extrinsics_mask[i, cam_group.num_intrinsics :] значение 1.0
296 Записывает в step_count значение 0
297 Записывает в epoch_start_time значение start_timing()
298 Цикл — for epoch in range(num_epochs): # Training
300   Цикл — for observed_pixels, frame_inds, pt_inds in train_dataloader: # (batch_size, 2), (batch_size), (batch_size) # Reset the gradients of all optimized tensors in the training optimizer
302     Вызывает optimizer_train.zero_grad()
305     Записывает в projected_pixels значение cam_group.project_points( points_3d=point_coords[frame_inds, pt_inds, :], frame_inds=frame_inds, )
311     Записывает в loss_reprojection значение torch.nn.functional.smooth_l1_loss(observed_pixels, projected_pixels)
314     Записывает в fxfy_weight значение 1e-1
315     Записывает в cxcy_weight значение 1e-2
316     Записывает в loss_intrinsic_variance значение cam_group.intrinsic_variance(fxfy_weight=fxfy_weight, cxcy_weight=cxcy_weight)
318     Записывает в loss значение loss_reprojection + loss_intrinsic_variance
321     Вызывает loss.backward()
324     Записывает в grad_max_norm значение 0.5
325     Вызывает torch.nn.utils.clip_grad_norm_(cam_group.distortion.parameters(), max_norm=grad_max_norm)
328     Вызывает optimizer_train.step()
331     Вызывает scheduler_train.step()
333     Если (step_count + 1) % 50 == 0 or (step_count + 1) == num_epochs * len(train_dataset)
334       Вызывает print(f"step={step_count}, loss={loss_reprojection.item():0.4e}")
336     Записывает в step_count значение step_count + 1
338   Записывает в epoch_start_time значение log_timing_metrics(epoch_start_time, "calibrate_with_neural_net", "Epoch #" + str(epoch))
341   Записывает в val_every_n_epoch значение 5
342   Если epoch == 0 or (epoch + 1) % val_every_n_epoch == 0
344     В контексте — with torch.no_grad()
345       Записывает в avg_intrinsic_params значение cam_group.cam_params[train_frames, 0 : cam_group.num_intrinsics].mean(dim=0, keepdim=True)
346       Записывает в cam_group.cam_params[val_frames, 0 : cam_group.num_intrinsics] значение avg_intrinsic_params
348     Записывает в val_step_count значение 0
349     Записывает в num_validation_epochs значение 0
350     Цикл — for val_epoch in range(num_validation_epochs)
351       Цикл — for observed_pixels, frame_inds, pt_inds in val_dataloader: # (batch_size, 2), (batch_size), (batch_size) # Reset the gradients of all optimized tensors in the training optimizer
353         Вызывает optimizer_val.zero_grad()
356         Записывает в projected_pixels значение cam_group.project_points( points_3d=point_coords[frame_inds, pt_inds, :], frame_inds=frame_inds, )
362         Записывает в loss_reprojection значение torch.nn.functional.smooth_l1_loss(observed_pixels, projected_pixels)
365         Вызывает loss_reprojection.backward()
368         Записывает в cam_group.cam_params.grad значение (cam_group.cam_params.grad * val_extrinsics_mask)
371         Вызывает optimizer_val.step()
374         Вызывает scheduler_val.step()
376         Если (val_step_count + 1) % 50 == 0 or (val_step_count + 1) == num_validation_epochs * len(val_dataset)
377           Вызывает print(f"val step={val_step_count}, loss={loss_reprojection.item():0.4e}")
379         Записывает в val_step_count значение val_step_count + 1
381     В контексте — with torch.no_grad(): # eval val rmse
383       Записывает в projected_pixels значение cam_group.project_points( points_3d=point_coords[val_frames, :, :].reshape(-1, 3), frame_inds=torch.tensor(val_frames) .view(-1, 1) .expand(-1, num_points) .flatten(), )
390       Записывает в val_rmse значение torch.nn.functional.mse_loss(pixel_coords[val_frames, :, :].view(-1, 2), projected_pixels).sqrt()
391       Вызывает print(f"{epoch=} {val_rmse=}")
394 В контексте — with torch.no_grad(): # Compute train rmse
396   Записывает в projected_pixels значение cam_group.project_points( points_3d=point_coords[train_frames, :, :].reshape(-1, 3), frame_inds=torch.tensor(train_frames).view(-1, 1).expand(-1, num_points).flatten(), )
401   Записывает в train_rmse значение torch.nn.functional.mse_loss(pixel_coords[train_frames, :, :].view(-1, 2), projected_pixels).sqrt()
402   Вызывает print(f"final {train_rmse=}")
405   Записывает в projected_pixels значение cam_group.project_points( points_3d=point_coords[val_frames, :, :].reshape(-1, 3), frame_inds=torch.tensor(val_frames).view(-1, 1).expand(-1, num_points).flatten(), )
410   Записывает в val_rmse значение torch.nn.functional.mse_loss(pixel_coords[val_frames, :, :].view(-1, 2), projected_pixels).sqrt()
411   Вызывает print(f"final {val_rmse=}")
414 В контексте — with torch.no_grad()
415   Записывает в fx, fy, cx, cy значение cam_group.avg_intrinsics()
416   Записывает в intrinsics значение (float(fx), float(fy), float(cx), float(cy))
418   Записывает в distortion значение cam_group.distortion
420   Записывает в r_mats значение cam_group.rotations
421   Записывает в r_vecs значение []
422   Цикл — for i in range(r_mats.shape[0])
423     Вызывает r_vecs.append(cv2.Rodrigues(r_mats[i, :, :].detach().cpu().numpy())[0])
424   Записывает в r_vecs значение np.array(r_vecs)
426   Записывает в t_vecs значение cam_group.translations
427   Записывает в t_vecs значение t_vecs.detach().cpu().numpy()
429 Вызывает stop_timing()
431 Возвращает (intrinsics, distortion, r_vecs, t_vecs, float(train_rmse), float(val_rmse))
```

<a id="sym-2112657"></a>

## is_enabled

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/calibration.py, строка 45 · function

```
is_enabled()
```

AST · строки 45–46

```
46 Возвращает True
```

<a id="sym-2112658"></a>

## solve

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/calibration.py, строка 48 · function

```
solve(self, object_points_array, image_points_array, image_size, focal_length, image_center, init_distortion, camera_poses)
```

AST · строки 48–98

```
49 Вызывает print("Running pytorch calibration solver...")
51 Записывает в samples3d значение []
52 Записывает в samples2d значение []
54 Цикл — for object_points in object_points_array
55   Вызывает samples3d.append(ue_to_np(object_points.points))
57 Цикл — for image_points in image_points_array
58   Вызывает samples2d.append(ue_to_np(image_points.points))
60 Записывает в image_size_tuple значение (image_size.x, image_size.y)
61 Записывает в focal_length_tuple значение (focal_length.x, focal_length.y)
62 Записывает в image_center_tuple значение (image_center.x, image_center.y)
64 Записывает в start_time значение datetime.now()
66 Записывает в (rmse_torch, focal_length_torch, image_center_torch, stmap) значение solve_torch( self, samples3d, samples2d, image_size_tuple, focal_length_tuple, image_center_tuple )
75 Записывает в end_time значение datetime.now()
76 Записывает в diff значение end_time - start_time
77 Вызывает print("Total Time: " + str(diff.total_seconds()) + " seconds")
79 Записывает в timestamp_string значение end_time.strftime("%m-%d-%Y_%H-%M-%S")
80 Записывает в stmap_filename значение unreal.Paths.project_content_dir() + "STMap_" + timestamp_string + ".exr"
81 Вызывает cv2.imwrite(stmap_filename, stmap)
83 Вызывает torch.cuda.empty_cache()
84 Вызывает gc.collect()
86 Записывает в result значение unreal.DistortionCalibrationResult()
87 Записывает в result.reprojection_error значение rmse_torch
88 Записывает в result.st_map_full_path значение stmap_filename
90 Записывает в focal_length_result значение unreal.FocalLengthInfo()
91 Записывает в focal_length_result.fx_fy значение unreal.Vector2D(focal_length_torch[0], focal_length_torch[1])
92 Записывает в result.focal_length значение focal_length_result
94 Записывает в image_center_result значение unreal.ImageCenterInfo()
95 Записывает в image_center_result.principal_point значение unreal.Vector2D(image_center_torch[0], image_center_torch[1])
96 Записывает в result.image_center значение image_center_result
98 Возвращает result
```

<a id="sym-2112659"></a>

## solve_torch

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/calibration.py, строка 100 · function

```
solve_torch(self, samples3d, samples2d, image_size, focal_length, image_center)
```

AST · строки 100–207

```
101 Записывает в prev_time значение datetime.now()
104 Записывает в device_name значение "cuda"
105 Записывает в device значение torch.device(device_name)
107 В контексте — with torch.device(device): # Set up a generator for the dataset split
109   Записывает в manual_seed значение 42
110   Записывает в generator значение torch.Generator(device=device).manual_seed(manual_seed)
113   Записывает в dataset_ratio значение [0.85, 0.15]
116   Записывает в n_frames значение len(samples3d)
117   Записывает в dataset_lengths значение [int(ratio * n_frames) for ratio in dataset_ratio]
118   Записывает в dataset_lengths[0] значение n_frames - sum(dataset_lengths[1:])
121   Записывает в dataset_index_split значение random_split(range(n_frames), dataset_lengths, generator=generator)
123   Записывает в train_frames значение list(dataset_index_split[0].indices)
124   Записывает в val_frames значение list(dataset_index_split[1].indices)
127   Записывает в intrinsics_guess значение make_intrinsics_matrix(fx=focal_length[0], fy=focal_length[1], cx=image_center[0], cy=image_center[1])
129   Записывает в (dist_coeffs_cv, r_vecs_cv, t_vecs_cv) значение calibrate_with_opencv( solver=self, point_coords=np.array(samples3d), pixel_coords=np.array(samples2d), train_frames=train_frames, val_frames=val_frames, intrinsics_guess=intrinsics_guess, resolution_wh=image_size, )
140   Записывает в distortion_cv значение OpenCV8ParamDistortion(params=dist_coeffs_cv)
143   Записывает в volume_range значение get_range(np.array(samples3d))
146   Записывает в r_mats_cv значение make_rotation_matrices(r_vecs_cv)
149   Записывает в cam_group значение CamGroup( solver=self, distortion_init=distortion_cv, intrinsics_guess=intrinsics_guess, # TODO: Should this be the initial user guess or the calibrated intrinsics from opencv? r_mats=torch.from_numpy(r_mats_cv).to(device=device), # from_numpy() does not use the default device, so must specify explicitly t_vecs=torch.from_numpy(t_vecs_cv).to(device=device), # from_numpy() does not use the default device, so must specify explicitly resolution_wh=image_size, volume_range=volume_range, manual_seed=manual_seed, )
160   Записывает в prev_time значение log_timing_metrics(prev_time, "solve_torch", "Initialize CamGroup")
163   Записывает в ( intrinsics_nl, distortion_nl, r_mats_nl, # Currently unused, but may be useful later for outputting camera poses t_vecs_nl, # Currently unused, but may be useful later for outputting camera poses train_rmse_nl, val_rmse_nl ) значение calibrate_with_neural_net( solver=self, point_coords=torch.tensor(samples3d), pixel_coords=torch.tensor(samples2d), train_frames=train_frames, val_frames=val_frames, cam_group=cam_group, resolution_wh=image_size, )
180   Записывает в prev_time значение log_timing_metrics(prev_time, "solve_torch", "Solve neural network")
183   Записывает в resolution_stmap значение (256, 256)
185   В контексте — with torch.no_grad()
186     Записывает в distortion_map, undistortion_map значение compute_displacement_map( intrinsics=intrinsics_nl, distortion=distortion_nl, resolution_wh=image_size, resolution_stmap=resolution_stmap, )
193   Записывает в prev_time значение log_timing_metrics(prev_time, "solve_torch", "Calculate STMap for distortion network")
195   Вызывает torch.cuda.empty_cache()
197   Записывает в distortion_map_cpu значение distortion_map.cpu().numpy()
198   Записывает в undistortion_map_cpu значение undistortion_map.cpu().numpy()
200   Записывает в st_map значение render_stmap(distortion_map_cpu, undistortion_map_cpu)
202   Записывает в prev_time значение log_timing_metrics(prev_time, "solve_torch", "Render STMap to image")
204   Записывает в focal_length_result значение [intrinsics_nl[0], intrinsics_nl[1]]
205   Записывает в image_center_result значение [intrinsics_nl[2], intrinsics_nl[3]]
207   Возвращает (train_rmse_nl, focal_length_result, image_center_result, st_map)
```

<a id="sym-2112660"></a>

## log_timing_metrics

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/calibration_utils.py, строка 12 · function

```
log_timing_metrics(prev_time, context, label)
```

AST · строки 12–25

```
13 Если (PRINT_TIMING_METRICS == False)
14   Завершает вызов без значения
16 Операция — global debug_level
17 Записывает в current_time значение datetime.now()
18 Записывает в diff значение current_time - prev_time
19 Записывает в debug_str значение "Timing Metrics\t\t"
20 Цикл — for i in range(debug_level)
21   Обновляет debug_str операцией += с "\t"
23 Обновляет debug_str операцией += с context + "\t\t" + label + ": " + str(diff.total_seconds()) + " seconds"
24 Вызывает print(debug_str)
25 Возвращает current_time
```

<a id="sym-2112661"></a>

## start_timing

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/calibration_utils.py, строка 27 · function

```
start_timing()
```

AST · строки 27–30

```
28 Операция — global debug_level
29 Обновляет debug_level операцией += с 1
30 Возвращает datetime.now()
```

<a id="sym-2112662"></a>

## stop_timing

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/calibration_utils.py, строка 32 · function

```
stop_timing()
```

AST · строки 32–34

```
33 Операция — global debug_level
34 Обновляет debug_level операцией -= с 1
```

<a id="sym-2112663"></a>

## ue_to_np

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/calibration_utils.py, строка 36 · function

```
ue_to_np(ue_vectors)
```

AST · строки 36–42

```
37 Записывает в tuples значение []
39 Цикл — for vector in ue_vectors
40   Вызывает tuples.append(vector.to_tuple())
42 Возвращает np.array(tuples, dtype=np.float32)
```

<a id="sym-2112664"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/cam_group.py, строка 29 · function

```
__init__( self, solver, distortion_init: LensDistortion, intrinsics_guess: np.ndarray, r_mats: torch.Tensor, t_vecs: torch.Tensor, resolution_wh: Tuple[int, int], volume_range: Tuple[float, float, float, float, float, float], manual_seed: int = 42, )
```

AST · строки 29–97

```
40 Вызывает super().__init__()
42 Записывает в prev_time значение start_timing()
44 Записывает в self.num_frames значение r_mats.shape[0]
45 Записывает в self.resolution_wh значение resolution_wh
48 Операция — assert r_mats.shape[1] == 3 and r_mats.shape[2] == 3
51 Операция — assert t_vecs.shape[0] == self.num_frames
54 Операция — assert t_vecs.shape[1] == 3
56 Записывает в fx значение intrinsics_guess[0, 0]
57 Записывает в fy значение intrinsics_guess[1, 1]
58 Записывает в cx значение intrinsics_guess[0, 2]
59 Записывает в cy значение intrinsics_guess[1, 2]
61 Записывает в self.intrinsics_init значение torch.tensor([[fx, fy, cx, cy]], dtype=torch.float32)
64 Записывает в Rt значение torch.cat((r_mats, t_vecs.view(self.num_frames, 3, 1)), dim=2)
65 Записывает в self.se3_init значение SE3_to_se3(Rt)
69 Записывает в self.num_intrinsics значение self.intrinsics_init.shape[1]
70 Записывает в self.num_extrinsics значение 6
71 Записывает в num_cam_params значение self.num_intrinsics + self.num_extrinsics
73 Записывает в self.cam_params значение torch.nn.Parameter(torch.zeros((self.num_frames, num_cam_params), dtype=torch.float32))
76 Записывает в self.precondition_mat_invs значение torch.eye(num_cam_params, dtype=torch.float32).repeat(self.num_frames, 1, 1)
79 Записывает в self.distortion значение NeuralLensDistortion( num_nodes=2, internal_size=1024, num_internal_layers=2, inp_size_linear=2, )
86 Вызывает self.init_distortion_network(dist_init=distortion_init, focal_length=np.mean([fx, fy]))
89 В контексте — with torch.no_grad()
90   Записывает в self.precondition_mat_invs значение self.compute_conditioning_matrix( solver, volume_range=volume_range, manual_seed=manual_seed, )
96 Записывает в prev_time значение log_timing_metrics(prev_time, "CamGroup.__init__", "Compute CamP Pre-Conditioning Matrix")
97 Вызывает stop_timing()
```

<a id="sym-2112665"></a>

## compute_conditioning_matrix

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/cam_group.py, строка 99 · function

```
Tensor compute_conditioning_matrix( self, solver, volume_range: Tuple[float, float, float, float, float, float], manual_seed: int, )
```

AST · строки 99–172

```
106 Записывает в x_min, x_max, y_min, y_max, z_min, z_max значение volume_range
108 Записывает в scale значение torch.tensor([[x_max - x_min, y_max - y_min, z_max - z_min]], dtype=torch.float32)
109 Записывает в offset значение torch.tensor([[x_min, y_min, z_min]], dtype=torch.float32)
111 Записывает в sampler значение torch.quasirandom.SobolEngine(dimension=3, scramble=True, seed=manual_seed)
113 Записывает в num_points значение 64
114 Записывает в points значение sampler.draw(num_points).to(scale.device) * scale + offset
117 Записывает в precondition_mat_invs значение []
119 Записывает в num_frames значение self.se3_init.shape[0]
121 Записывает в loop_start_time значение start_timing()
122 Цикл — for i in range(self.num_frames)
123   Если (solver and solver.is_running() == False)
124     Завершает вызов без значения
126   Вложенное определение — def project_with_cam_params(cam_params_ith_frame):
142   Записывает в J_pi значение jacobian(func=project_with_cam_params, inputs=self.cam_params.data[i, :])
145   Записывает в sigma_pi значение J_pi.t() @ J_pi
148   Записывает в diag_weight значение 1e-1
149   Записывает в eye_weight значение 1e-8
151   Записывает в sigma_pi_dampened значение ( sigma_pi + diag_weight * sigma_pi.diag().diag() + eye_weight * torch.eye((sigma_pi.shape[0]), dtype=sigma_pi.dtype) )
159   Записывает в sigma_pi_np значение sigma_pi_dampened.detach().cpu().numpy()
160   Записывает в sigma_pi_sqrt_np значение scipy.linalg.sqrtm(sigma_pi_np)
161   Записывает в sigma_pi_sqrt значение torch.from_numpy(sigma_pi_sqrt_np).to(sigma_pi_dampened)
163   Записывает в p_inv значение torch.inverse(sigma_pi_sqrt)
165   Вызывает precondition_mat_invs.append(p_inv)
167   Вызывает print(f"precondition mat frame={i}/{self.num_frames}, jac max={J_pi.max():.2f}, cov max={sigma_pi.max():.2f}")
169   Записывает в loop_start_time значение log_timing_metrics(loop_start_time, "CamGroup.compute_conditioning_matrix", "Image #" + str(i))
171 Вызывает stop_timing()
172 Возвращает torch.stack(precondition_mat_invs, dim=0)
```

<a id="sym-2112666"></a>

## compute_conditioning_matrix::project_with_cam_params

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/cam_group.py, строка 126 · function

```
compute_conditioning_matrix::project_with_cam_params(cam_params_ith_frame)
```

AST · строки 126–138

```
128 Записывает в cam_params значение self.cam_params.data.clone()
129 Записывает в cam_params[i, :] значение cam_params_ith_frame
131 Записывает в projected_points значение self.project_points( cam_params=cam_params, points_3d=points, frame_inds=torch.full((num_points,), fill_value=i, dtype=torch.int64) )
137 Записывает в rescale значение 1.0 / max(self.resolution_wh)
138 Возвращает projected_points.flatten() * rescale
```

<a id="sym-2112667"></a>

## init_distortion_network

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/cam_group.py, строка 174 · function

```
init_distortion_network(self, dist_init: LensDistortion, focal_length: float)
```

AST · строки 174–190

```
176 Если (dist_init is None)
177   Завершает вызов без значения
179 Записывает в fx, fy, cx, cy значение self.intrinsics[0, :]
180 Записывает в sensor_range значение self.sensor_coord_range( resolution_wh=self.resolution_wh, intrinsics=self.intrinsics[0, :], distortion=self.distortion )
186 Вызывает self.distortion.pretrain( distort_gt=lambda pts_frustum: dist_init.forward(pts_frustum, sensor_to_frustum=False), input_range=sensor_range, focal_length=focal_length )
```

<a id="sym-2112668"></a>

## sensor_coord_range

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/cam_group.py, строка 193 · function

```
Tuple[float,float,float,float] sensor_coord_range( resolution_wh, intrinsics : Tuple[float, float, float, float], distortion: Optional[LensDistortion] = None, )
```

AST · строки 193–220

```
198 Записывает в width, height значение resolution_wh
199 Записывает в fx, fy, cx, cy значение intrinsics
202 Записывает в us значение torch.tensor([0, width - 1, 0, width - 1], dtype=torch.int32)
203 Записывает в vs значение torch.tensor([0, 0, height - 1, height - 1], dtype=torch.int32)
205 Записывает в xys значение torch.stack( ( (us - cx) / fx, (vs - cy) / fy, ), dim=-1)
212 Если distortion is not None
213   Записывает в xys значение distortion.forward(xys, sensor_to_frustum=True)
215 Возвращает ( float(xys[:, 0].min()), float(xys[:, 0].max()), float(xys[:, 1].min()), float(xys[:, 1].max()), )
```

<a id="sym-2112669"></a>

## precondition

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/cam_group.py, строка 222 · function

```
precondition(self, cam_params)
```

AST · строки 222–223

```
223 Возвращает self.precondition_mat_invs @ cam_params[:, :, None]
```

<a id="sym-2112670"></a>

## intrinsics_from_cam_params

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/cam_group.py, строка 225 · function

```
intrinsics_from_cam_params(self, cam_params: Tensor)
```

AST · строки 225–238

```
227 Записывает в preconditioned_params значение self.precondition(cam_params)
229 Записывает в intrinsics значение preconditioned_params[:, 0 : self.num_intrinsics, 0]
232 Записывает в intrinsics[:, 0:2] значение self.intrinsics_init[:, 0:2] * torch.exp(intrinsics[:, 0:2])
236 Записывает в intrinsics[:, 2:] значение (self.intrinsics_init[:, 2:] + self.intrinsics_init[:, 0:2] * intrinsics[:, 2:])
238 Возвращает intrinsics
```

<a id="sym-2112671"></a>

## rotations_from_cam_params

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/cam_group.py, строка 240 · function

```
rotations_from_cam_params(self, cam_params: Tensor)
```

AST · строки 240–245

```
242 Записывает в preconditioned_params значение self.precondition(cam_params)
244 Записывает в Rt значение se3_to_SE3(self.se3_init + preconditioned_params[:, self.num_intrinsics :, 0])
245 Возвращает Rt[:, :, :3]
```

<a id="sym-2112672"></a>

## translations_from_cam_params

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/cam_group.py, строка 247 · function

```
Tensor translations_from_cam_params(self, cam_params: Tensor)
```

AST · строки 247–252

```
249 Записывает в preconditioned_params значение self.precondition(cam_params)
251 Записывает в Rt значение se3_to_SE3(self.se3_init + preconditioned_params[:, self.num_intrinsics :, 0])
252 Возвращает Rt[:, :, 3]
```

<a id="sym-2112673"></a>

## intrinsics

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/cam_group.py, строка 255 · function

```
intrinsics(self)
```

AST · строки 255–256

```
256 Возвращает self.intrinsics_from_cam_params(self.cam_params)
```

<a id="sym-2112674"></a>

## rotations

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/cam_group.py, строка 259 · function

```
rotations(self)
```

AST · строки 259–260

```
260 Возвращает self.rotations_from_cam_params(self.cam_params)
```

<a id="sym-2112675"></a>

## translations

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/cam_group.py, строка 263 · function

```
translations(self)
```

AST · строки 263–264

```
264 Возвращает self.translations_from_cam_params(self.cam_params)
```

<a id="sym-2112676"></a>

## avg_intrinsics

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/cam_group.py, строка 266 · function

```
avg_intrinsics(self)
```

AST · строки 266–267

```
267 Возвращает self.intrinsics.mean(dim=0)
```

<a id="sym-2112677"></a>

## intrinsic_variance

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/cam_group.py, строка 269 · function

```
intrinsic_variance(self, fxfy_weight: float, cxcy_weight: float)
```

AST · строки 269–274

```
271 Записывает в fx_var, fy_var, cx_var, cy_var значение torch.var(self.intrinsics, dim=0)
274 Возвращает fxfy_weight * (fx_var + fy_var) + cxcy_weight * (cx_var + cy_var)
```

<a id="sym-2112678"></a>

## project_points

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/cam_group.py, строка 276 · function

```
Tensor project_points( self, points_3d: Tensor, frame_inds: Tensor, cam_params: Optional[Tensor] = None, )
```

AST · строки 276–319

```
283 Если cam_params is None
284   Записывает в cam_params значение self.cam_params
287 Записывает в rotations значение self.rotations_from_cam_params(cam_params)[frame_inds, :, :]
288 Записывает в translations значение self.translations_from_cam_params(cam_params)[frame_inds, :]
291 Записывает в points_frustum значение (torch.einsum("ij,ikj->ik", points_3d, rotations) + translations)
294 Записывает в lens_coords значение torch.stack( ( points_frustum[:, 0] / points_frustum[:, 2], # X / Z points_frustum[:, 1] / points_frustum[:, 2] # Y / Z ), dim=-1)
301 Если self.distortion is not None
302   Записывает в lens_coords значение self.distortion.forward(lens_coords, sensor_to_frustum=False)
305 Записывает в intrinsics значение self.intrinsics_from_cam_params(cam_params)[frame_inds, :]
307 Записывает в fx значение intrinsics[:, 0]
308 Записывает в fy значение intrinsics[:, 1]
309 Записывает в cx значение intrinsics[:, 2]
310 Записывает в cy значение intrinsics[:, 3]
313 Записывает в pixel_coords значение torch.stack( ( lens_coords[:, 0] * fx + cx, lens_coords[:, 1] * fy + cy, ), dim=-1)
319 Возвращает pixel_coords
```

<a id="sym-2112679"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/dataset.py, строка 13 · function

```
__init__( self, pixels: Tensor, frame_inds: Tensor, resolution_wh: Tuple[int, int] )
```

AST · строки 13–50

```
25 Операция — assert len(pixels.shape) == 3 and pixels.shape[-1] == 2
27 Записывает в n_frames, n_pts, _ значение pixels.shape
30 Операция — assert frame_inds.shape[0] == n_frames
33 Записывает в frame_inds значение frame_inds.reshape(n_frames, 1).repeat(1, n_pts)
36 Записывает в pt_inds значение torch.arange(n_pts).unsqueeze(0).repeat(n_frames, 1)
39 Записывает в pixels значение pixels.reshape(-1, 2)
40 Записывает в valid_mask значение ( (pixels[..., 0] >= 0) .logical_and(pixels[..., 0] <= resolution_wh[0] - 1) .logical_and(pixels[..., 1] >= 0) .logical_and(pixels[..., 1] <= resolution_wh[1] - 1) ).flatten()
47 Записывает в self.pixels значение pixels[valid_mask, :]
49 Записывает в self.frame_inds значение frame_inds.flatten()[valid_mask]
50 Записывает в self.pt_inds значение pt_inds.flatten()[valid_mask]
```

<a id="sym-2112680"></a>

## __len__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/dataset.py, строка 52 · function

```
__len__(self)
```

AST · строки 52–53

```
53 Возвращает self.pixels.shape[0]
```

<a id="sym-2112681"></a>

## __getitem__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/dataset.py, строка 55 · function

```
__getitem__(self, idx)
```

AST · строки 55–56

```
56 Возвращает (self.pixels[idx, :], self.frame_inds[idx], self.pt_inds[idx])
```

<a id="sym-2112682"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/distortion.py, строка 16 · function

```
__init__(self)
```

AST · строки 16–17

```
17 Вызывает super().__init__()
```

<a id="sym-2112683"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/distortion.py, строка 19 · function

```
Tensor forward(self, uv: Tensor, sensor_to_frustum: bool = True)
```

AST · строки 19–20

```
20 Возвращает uv
```

<a id="sym-2112684"></a>

## __str__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/distortion.py, строка 22 · function

```
__str__(self)
```

AST · строки 22–23

```
23 Возвращает "NoLensDistortion"
```

<a id="sym-2112685"></a>

## is_optimizable

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/distortion.py, строка 25 · function

```
is_optimizable(self)
```

AST · строки 25–26

```
26 Возвращает False
```

<a id="sym-2112686"></a>

## st_map

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/distortion.py, строка 28 · function

```
Tuple[Tensor,Tensor] st_map( self, stmap_resolution: Tuple[int, int], image_resolution: Tuple[int, int], intrinsics: Tuple[float, float], uv_range: Optional[Tuple[float, float, float, float]] = None, sensor_to_frustum: bool = True, )
```

AST · строки 28–75

```
37 Записывает в stmap_width, stmap_height значение stmap_resolution
38 Записывает в image_width, image_height значение image_resolution
40 Записывает в umin_in, umax_in, vmin_in, vmax_in значение uv_range
42 Записывает в u_in, v_in значение torch.meshgrid( torch.linspace(umin_in, umax_in, stmap_width), torch.linspace(vmin_in, vmax_in, stmap_height), indexing='ij' )
48 Записывает в uv_in значение torch.stack((u_in, v_in), dim=2)
52 Записывает в uv_out значение self.forward(uv=uv_in, sensor_to_frustum=sensor_to_frustum)
55 Записывает в uv_diff значение uv_out - uv_in
57 Записывает в fx значение intrinsics[0] / image_width
58 Записывает в fy значение intrinsics[1] / image_height
61 Записывает в xs, ys значение torch.meshgrid( torch.linspace(0.0, ((stmap_width - 1) / stmap_width), stmap_width), torch.linspace(0.0, ((stmap_height - 1) / stmap_height), stmap_height), indexing='ij' )
69 Записывает в st_map значение torch.stack( ( (uv_diff[:, :, 0] * fx) + xs, (uv_diff[:, :, 1] * fy) + ys ), dim=2)
75 Возвращает st_map
```

<a id="sym-2112687"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/distortion.py, строка 78 · function

```
__init__(self, params: List[float] = [0.0])
```

AST · строки 78–89

```
79 Вызывает super().__init__()
81 Записывает в params_tensor значение torch.tensor(params)
84 Если params_tensor.shape[-1] < 8
85   Записывает в params_tensor значение torch.nn.functional.pad(params_tensor, (0, 8 - params_tensor.shape[-1]), "constant", 0.0)
87 Записывает в self.params значение params_tensor.flatten()
88 Записывает в self.undistort_eps значение 1e-6
89 Записывает в self.undistort_iters значение 10
```

<a id="sym-2112688"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/distortion.py, строка 91 · function

```
Tensor forward(self, uv: Tensor, sensor_to_frustum: bool = True)
```

AST · строки 91–97

```
92 Если sensor_to_frustum
93   Записывает в result значение _opencv_lens_undistortion(uv, self.params, self.undistort_eps, self.undistort_iters)
94 Иначе
95   Записывает в result значение _opencv_lens_distortion(uv, self.params)
97 Возвращает result
```

<a id="sym-2112689"></a>

## init_weights_zero

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/distortion.py, строка 99 · function

```
init_weights_zero(m)
```

AST · строки 99–102

```
100 Если isinstance(m, torch.nn.Linear)
101   Вызывает m.weight.data.fill_(0.0)
102   Вызывает m.bias.data.fill_(0.0)
```

<a id="sym-2112690"></a>

## __init__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/distortion.py, строка 106 · function

```
__init__( self, num_nodes: int = 2, internal_size: int = 256, num_internal_layers: int = 4, inp_size_linear: int = 2, )
```

AST · строки 106–145

```
113 Вызывает super().__init__()
115 Записывает в self.num_nodes значение num_nodes
116 Записывает в self.internal_size значение internal_size
117 Записывает в self.num_internal_layers значение num_internal_layers
118 Записывает в self.inp_size_linear значение inp_size_linear
120 Вызывает torch.manual_seed(0)
121 Записывает в nodes значение [FrEIA.framework.graph_inn.InputNode(self.inp_size_linear, name="input")]
123 Цикл — for i in range(num_nodes)
124   Вызывает nodes.append( FrEIA.framework.graph_inn.Node( nodes[-1], FrEIA.modules.IResNetLayer, { "hutchinson_samples": 1, "internal_size": internal_size, "n_internal_layers": num_internal_layers, }, conditions=[], name=f"i_resnet_{i}", ) )
138 Вызывает nodes.append(FrEIA.framework.graph_inn.OutputNode(nodes[-1], name="output"))
140 Записывает в self.i_resnet_linear значение FrEIA.framework.GraphINN(nodes, verbose=False)
142 Цикл — for node in self.i_resnet_linear.node_list
143   Если isinstance(node.module, FrEIA.modules.IResNetLayer)
144     Вызывает node.module.lipschitz_correction()
145     Вызывает init_weights_zero(node.module._modules["residual"][-1])
```

<a id="sym-2112691"></a>

## __str__

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/distortion.py, строка 147 · function

```
__str__(self)
```

AST · строки 147–151

```
148 Возвращает ( f"NeuralLensDistortion of {self.num_nodes} nodes" f" {self.num_internal_layers} internal layers of stmap_width {self.internal_size}." )
```

<a id="sym-2112692"></a>

## is_optimizable

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/distortion.py, строка 153 · function

```
is_optimizable(self)
```

AST · строки 153–154

```
154 Возвращает True
```

<a id="sym-2112693"></a>

## forward

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/distortion.py, строка 156 · function

```
Tensor forward(self, uv: Tensor, sensor_to_frustum: bool = True)
```

AST · строки 156–160

```
157 Если sensor_to_frustum
158   Возвращает self.i_resnet_linear(uv, jac=False)[0]
159 Иначе
160   Возвращает self.i_resnet_linear(uv, rev=True, jac=False)[0]
```

<a id="sym-2112694"></a>

## test_inverse

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/distortion.py, строка 162 · function

```
test_inverse(self, batch_size=16, tol=1e-6)
```

AST · строки 162–171

```
163 Записывает в x значение torch.randn(batch_size, self.inp_size_linear)
164 Записывает в x значение x * torch.randn_like(x)
165 Записывает в x значение x + torch.randn_like(x)
167 Записывает в y значение self.i_resnet_linear(x, jac=False)[0]
168 Записывает в x_hat значение self.i_resnet_linear(y, rev=True, jac=False)[0]
170 Вызывает print("Checking that inverse is close to input")
171 Операция — assert torch.allclose(x, x_hat, atol=tol)
```

<a id="sym-2112695"></a>

## pretrain

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/distortion.py, строка 173 · function

```
pretrain( self, distort_gt: Callable = lambda x, b: x, input_range: Tuple[float, float, float, float] = (-1, 1, -1, 1), focal_length: float = 1.0, )
```

AST · строки 173–256

```
180 Записывает в num_iterations значение 1
181 Записывает в pretraining_lr значение 1e-4
183 Записывает в pretraining_optimizer значение torch.optim.Adam(self.i_resnet_linear.parameters(), lr=pretraining_lr)
185 Записывает в pretraining_scheduler значение torch.optim.lr_scheduler.OneCycleLR( pretraining_optimizer, max_lr=pretraining_lr, total_steps=num_iterations, )
192 Записывает в u_min, u_max, v_min, v_max значение input_range
194 Записывает в scales значение torch.tensor([[u_max - u_min, v_max - v_min]], dtype=torch.float32)
195 Записывает в offsets значение torch.tensor([[u_min, v_min]], dtype=torch.float32)
198 Записывает в grid_size_x, grid_size_y значение (11, 11)
199 Записывает в eval_x, eval_y значение torch.meshgrid( torch.linspace(u_min, u_max, grid_size_x), torch.linspace(v_min, v_max, grid_size_y), indexing='ij' )
205 Записывает в eval_points значение torch.stack((eval_x.flatten(), eval_y.flatten()), dim=1)
207 Записывает в batch_size значение 512
208 Записывает в eval_every_n_steps значение 100
209 Цикл — for index in range(num_iterations): # Generate random 2D points in range
211   Записывает в pts_frustum значение torch.rand(batch_size, self.inp_size_linear)
212   Записывает в pts_frustum значение pts_frustum * scales + offsets
215   Записывает в pts_sensor значение distort_gt(pts_frustum)
218   Записывает в noise_ratio значение 0
219   Записывает в noise значение torch.rand_like(pts_sensor) * scales * noise_ratio
220   Записывает в pts_sensor_w_noise значение pts_sensor + noise
223   Вызывает pretraining_optimizer.zero_grad()
226   Записывает в pts_frustum_pred значение self.forward(pts_sensor_w_noise, sensor_to_frustum=True)
229   Записывает в loss значение torch.nn.functional.smooth_l1_loss(pts_frustum_pred, pts_frustum) * focal_length
232   Вызывает loss.backward()
235   Записывает в grad_max_norm значение 0.5
236   Вызывает torch.nn.utils.clip_grad_norm_(self.i_resnet_linear.parameters(), max_norm=grad_max_norm)
239   Вызывает pretraining_optimizer.step()
242   Вызывает pretraining_scheduler.step()
245   Если (index == 0 or (index + 1) % eval_every_n_steps == 0)
247     Записывает в eval_pts_sensor значение distort_gt(eval_points)
250     Записывает в eval_pts_sensor_pred значение self.forward(eval_points, sensor_to_frustum=False)
253     Записывает в mse значение torch.nn.functional.mse_loss(eval_pts_sensor, eval_pts_sensor_pred) * (focal_length**2)
254     Записывает в rmse значение torch.sqrt(mse)
256     Вызывает print(f"pretrain iter={index:04d} loss={loss.item():0.4e} " f"eval_rmse={rmse.item():0.4f}")
```

<a id="sym-2112696"></a>

## solve

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/init_unreal.py, строка 23 · function

```
solve(self, object_points_array, image_points_array, image_size, focal_length, image_center, init_distortion, camera_poses, target_poses, lens_model, pixel_aspect, solver_flags)
```

AST · строки 23–30

```
24 Вызывает reload(calibration_utils)
25 Вызывает reload(dataset)
26 Вызывает reload(distortion)
27 Вызывает reload(cam_group)
28 Вызывает reload(calib_funcs)
29 Вызывает reload(calibration)
30 Возвращает calibration.solve(self, object_points_array, image_points_array, image_size, focal_length, image_center, init_distortion, camera_poses)
```

<a id="sym-2112697"></a>

## get_display_name

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/init_unreal.py, строка 33 · function

```
get_display_name(override=True)
```

AST · строки 33–34

```
34 Возвращает unreal.Text("Neural Network Solver")
```

<a id="sym-2112698"></a>

## is_enabled

Plugins/VirtualProduction/CameraCalibrationML/Content/Python/init_unreal.py, строка 37 · function

```
is_enabled(override=True)
```

AST · строки 37–39

```
38 Вызывает reload(calibration)
39 Возвращает calibration.is_enabled()
```

<a id="sym-2112699"></a>

## __init__

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/devices.py, строка 15 · function

```
__init__(self, device: unreal.LiveLinkHubCaptureDevice, start_timeout: int)
```

AST · строки 15–17

```
16 Записывает в self._device значение device
17 Записывает в self._start_timeout значение start_timeout
```

<a id="sym-2112700"></a>

## name

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/devices.py, строка 20 · function

```
name(self)
```

AST · строки 20–21

```
21 Возвращает self._device.name
```

<a id="sym-2112701"></a>

## fetch_takes

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/devices.py, строка 23 · function

```
typing.List[unreal.LiveLinkHubTakeMetadata] fetch_takes(self)
```

AST · строки 23–28

```
24 Операция — """ Fetch a list of the available takes from the device """
25 Записывает в result значение self._device.fetch_takes()
26 Если result.status.is_error()
27   Выбрасывает исключение — raise RuntimeError(result.status.message)
28 Возвращает result.takes
```

<a id="sym-2112702"></a>

## ingest_take

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/devices.py, строка 30 · function

```
ingest_take(self, take: unreal.LiveLinkHubTakeMetadata, conversion_settings: unreal.IngestCapability_Options)
```

AST · строки 30–34

```
31 Операция — """ Ingest the specified take to the ingest client """
32 Записывает в status значение self._device.ingest_take(take, conversion_settings)
33 Если status.is_error()
34   Выбрасывает исключение — raise RuntimeError(status.message)
```

<a id="sym-2112703"></a>

## download_take

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/devices.py, строка 36 · function

```
download_take(self, take: unreal.LiveLinkHubTakeMetadata, download_directory: str)
```

AST · строки 36–40

```
37 Операция — """ Download the specified take """
38 Записывает в status значение self._device.download_take(take, download_directory)
39 Если status.is_error()
40   Выбрасывает исключение — raise RuntimeError(status.message)
```

<a id="sym-2112704"></a>

## __enter__

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/devices.py, строка 42 · function

```
__enter__(self)
```

AST · строки 42–46

```
43 Записывает в status значение self._device.start(self._start_timeout)
44 Если status.is_error()
45   Выбрасывает исключение — raise RuntimeError(status.message)
46 Возвращает self
```

<a id="sym-2112705"></a>

## __exit__

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/devices.py, строка 48 · function

```
__exit__(self, exc_type, exc_val, exc_tb)
```

AST · строки 48–51

```
49 Записывает в status значение self._device.stop()
50 Если status.is_error()
51   Выбрасывает исключение — raise RuntimeError(status.message)
```

<a id="sym-2112706"></a>

## __init_subclass__

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/devices.py, строка 60 · function

```
__init_subclass__(cls, **kwargs)
```

AST · строки 60–62

```
61 Вызывает super().__init_subclass__(**kwargs)
62 Записывает в cls._num_instances_by_class[cls] значение count(1)
```

<a id="sym-2112707"></a>

## _default_name

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/devices.py, строка 65 · function

```
_default_name(cls)
```

AST · строки 65–66

```
66 Возвращает '{}_{}'.format(cls.__name__, next(cls._num_instances_by_class[cls]))
```

<a id="sym-2112708"></a>

## __init__

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/devices.py, строка 68 · function

```
__init__(self, ip_address: str, port: int, *, name: str = None, start_timeout: int = _DEFAULT_NETWORK_TIMEOUT)
```

AST · строки 68–86

```
69 Операция — """
    :param ip_address: IP address of the device
    :param port: Port the device is using
    :param name: Device name
    :param start_timeout: Start timeout (in seconds)
    """
76 Записывает в device_name значение name if name is not None else self._default_name()
78 Записывает в settings значение unreal.LiveLinkFaceDeviceSettings()
79 Записывает в settings.display_name значение device_name
80 Записывает в settings.ip_address.ip_address_string значение ip_address
81 Записывает в settings.port значение port
83 Записывает в factory значение unreal.LiveLinkHubCaptureDeviceFactory()
84 Записывает в device значение factory.create_device_by_class(device_name, unreal.LiveLinkFaceDevice.static_class(), settings)
86 Вызывает super().__init__(device, start_timeout)
```

<a id="sym-2112709"></a>

## __init_subclass__

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/devices.py, строка 95 · function

```
__init_subclass__(cls, **kwargs)
```

AST · строки 95–97

```
96 Вызывает super().__init_subclass__(**kwargs)
97 Записывает в cls._num_instances_by_class[cls] значение count(1)
```

<a id="sym-2112710"></a>

## _default_name

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/devices.py, строка 100 · function

```
_default_name(cls)
```

AST · строки 100–101

```
101 Возвращает '{}_{}'.format(cls.__name__, next(cls._num_instances_by_class[cls]))
```

<a id="sym-2112711"></a>

## __init__

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/devices.py, строка 103 · function

```
__init__(self, archive_path: str, *, name: str = None, start_timeout: int = _DEFAULT_ARCHIVE_TIMEOUT)
```

AST · строки 103–118

```
104 Операция — """
    :param archive_path: Path to the archive
    :param name: Device name
    :param start_timeout: Start timeout (in seconds)
    """
109 Записывает в device_name значение name if name is not None else self._default_name()
111 Записывает в settings значение unreal.TakeArchiveIngestDeviceSettings()
112 Записывает в settings.display_name значение device_name
113 Записывает в settings.take_directory.path значение archive_path
115 Записывает в factory значение unreal.LiveLinkHubCaptureDeviceFactory()
116 Записывает в device значение factory.create_device_by_class(device_name, unreal.TakeArchiveIngestDevice.static_class(), settings)
118 Вызывает super().__init__(device, start_timeout)
```

<a id="sym-2112712"></a>

## __init_subclass__

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/devices.py, строка 127 · function

```
__init_subclass__(cls, **kwargs)
```

AST · строки 127–129

```
128 Вызывает super().__init_subclass__(**kwargs)
129 Записывает в cls._num_instances_by_class[cls] значение count(1)
```

<a id="sym-2112713"></a>

## _default_name

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/devices.py, строка 132 · function

```
_default_name(cls)
```

AST · строки 132–133

```
133 Возвращает '{}_{}'.format(cls.__name__, next(cls._num_instances_by_class[cls]))
```

<a id="sym-2112714"></a>

## __init__

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/devices.py, строка 135 · function

```
__init__(self, archive_path: str, video_discovery_expression: str, *, name: str = None, start_timeout: int = _DEFAULT_ARCHIVE_TIMEOUT)
```

AST · строки 135–152

```
136 Операция — """
    :param archive_path: Path to the mono video
    :param video_discovery_expression: Video file discovery expression
    :param name: Device name
    :param start_timeout: Start timeout (in seconds)
    """
142 Записывает в device_name значение name if name is not None else self._default_name()
144 Записывает в settings значение unreal.MonoVideoIngestDeviceSettings()
145 Записывает в settings.display_name значение device_name
146 Записывает в settings.video_discovery_expression.value значение video_discovery_expression
147 Записывает в settings.take_directory.path значение archive_path
149 Записывает в factory значение unreal.LiveLinkHubCaptureDeviceFactory()
150 Записывает в device значение factory.create_device_by_class(device_name, unreal.MonoVideoIngestDevice.static_class(), settings)
152 Вызывает super().__init__(device, start_timeout)
```

<a id="sym-2112715"></a>

## __init_subclass__

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/devices.py, строка 161 · function

```
__init_subclass__(cls, **kwargs)
```

AST · строки 161–163

```
162 Вызывает super().__init_subclass__(**kwargs)
163 Записывает в cls._num_instances_by_class[cls] значение count(1)
```

<a id="sym-2112716"></a>

## _default_name

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/devices.py, строка 166 · function

```
_default_name(cls)
```

AST · строки 166–167

```
167 Возвращает '{}_{}'.format(cls.__name__, next(cls._num_instances_by_class[cls]))
```

<a id="sym-2112717"></a>

## __init__

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/devices.py, строка 169 · function

```
__init__(self, archive_path: str, video_discovery_expression: str, audio_discovery_expression: str, *, name: str = None, start_timeout: int = _DEFAULT_ARCHIVE_TIMEOUT)
```

AST · строки 169–188

```
170 Операция — """
    :param archive_path: Path to the stereo take
    :param video_discovery_expression: Video file discovery expression
    :param audio_discovery_expression: Audio file discovery expression
    :param name: Device name
    :param start_timeout: Start timeout (in seconds)
    """
177 Записывает в device_name значение name if name is not None else self._default_name()
179 Записывает в settings значение unreal.StereoVideoIngestDeviceSettings()
180 Записывает в settings.display_name значение device_name
181 Записывает в settings.video_discovery_expression.value значение video_discovery_expression
182 Записывает в settings.audio_discovery_expression.value значение audio_discovery_expression
183 Записывает в settings.take_directory.path значение archive_path
185 Записывает в factory значение unreal.LiveLinkHubCaptureDeviceFactory()
186 Записывает в device значение factory.create_device_by_class(device_name, unreal.StereoVideoIngestDevice.static_class(), settings)
188 Вызывает super().__init__(device, start_timeout)
```

<a id="sym-2112718"></a>

## __init__

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/devices.py, строка 194 · function

```
__init__(self, archive_path: str, *, name: str = None, start_timeout: int = _DEFAULT_ARCHIVE_TIMEOUT)
```

AST · строки 194–200

```
195 Операция — """
    :param archive_path: Path to the take archive
    :param name: Device name
    :param start_timeout: Start timeout (in seconds)
    """
200 Вызывает super().__init__(archive_path, name=name, start_timeout=start_timeout)
```

<a id="sym-2112719"></a>

## __init__

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/devices.py, строка 206 · function

```
__init__(self, ip_address: str, port: int, *, name: str = None, start_timeout: int = _DEFAULT_NETWORK_TIMEOUT)
```

AST · строки 206–213

```
207 Операция — """
    :param ip_address: IP address of the device
    :param port: Port the device is using
    :param name: Device name
    :param start_timeout: Start timeout (in seconds)
    """
213 Вызывает super().__init__(ip_address, port, name=name, start_timeout=start_timeout)
```

<a id="sym-2112720"></a>

## __init__

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/devices.py, строка 219 · function

```
__init__(self, archive_path: str, video_discovery_expression: str, *, name: str = None, start_timeout: int = _DEFAULT_ARCHIVE_TIMEOUT)
```

AST · строки 219–226

```
220 Операция — """
    :param archive_path: Path to the archive
    :param video_discovery_expression: Video file discovery expression
    :param name: Device name
    :param start_timeout: Start timeout (in seconds)
    """
226 Вызывает super().__init__(archive_path, video_discovery_expression, name=name, start_timeout=start_timeout)
```

<a id="sym-2112721"></a>

## __init__

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/devices.py, строка 232 · function

```
__init__(self, archive_path: str, video_discovery_expression: str, audio_discovery_expression: str, *, name: str = None, start_timeout: int = _DEFAULT_ARCHIVE_TIMEOUT)
```

AST файла · строки 232–240

```
233 Операция — """
        :param archive_path: Path to the archive
        :param video_discovery_expression: Video file discovery expression
        :param audio_discovery_expression: Audio file discovery expression
        :param name: Device name
        :param start_timeout: Start timeout (in seconds)
        """
240 Вызывает super().__init__(archive_path, video_discovery_expression, audio_discovery_expression, name=name, start_timeout=start_timeout)
```

<a id="sym-2112722"></a>

## is_from_today

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/ingest.py, строка 12 · function

```
bool is_from_today(take: unreal.LiveLinkHubTakeMetadata)
```

AST · строки 12–20

```
13 Записывает в date_time_string значение take.metadata.get_date_time_string()
14 Защищённый блок — try
15   Записывает в take_date значение datetime.fromisoformat(date_time_string).date()
16   Возвращает take_date == datetime.utcnow().date()
18   Обработчик исключения — except ValueError
19     Вызывает unreal.log_error('Failed to parse take date as ISO format: {}'.format(date_time_string))
20     Возвращает False
```

<a id="sym-2112723"></a>

## is_from_yesterday

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/ingest.py, строка 23 · function

```
bool is_from_yesterday(take: unreal.LiveLinkHubTakeMetadata)
```

AST · строки 23–31

```
24 Записывает в date_time_string значение take.metadata.get_date_time_string()
25 Защищённый блок — try
26   Записывает в take_date значение datetime.fromisoformat(date_time_string).date()
27   Возвращает take_date == (datetime.utcnow().date() - timedelta(days=1))
29   Обработчик исключения — except ValueError
30     Вызывает unreal.log_error('Failed to parse take date as ISO format: {}'.format(date_time_string))
31     Возвращает False
```

<a id="sym-2112724"></a>

## _any_take

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/ingest.py, строка 34 · function

```
bool _any_take(_: unreal.LiveLinkHubTakeMetadata)
```

AST · строки 34–35

```
35 Возвращает True
```

<a id="sym-2112725"></a>

## _filter_takes

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/ingest.py, строка 38 · function

```
List[unreal.LiveLinkHubTakeMetadata] _filter_takes( takes: List[unreal.LiveLinkHubTakeMetadata], take_filter: Callable[[unreal.LiveLinkHubTakeMetadata], bool] )
```

AST · строки 38–63

```
42 Записывает в included значение []
43 Записывает в excluded значение []
45 Цикл — for take in takes
46   Если take_filter(take)
47     Вызывает included.append(take)
48   Иначе
49     Вызывает excluded.append(take)
51 Если len(included) > 0
52   Вызывает unreal.log('Takes to be ingested:')
54   Цикл — for take in included
55     Вызывает unreal.log('  {} #{}'.format(take.metadata.slate_name, take.metadata.take_number))
57 Если len(excluded) > 0
58   Вызывает unreal.log('Takes excluded by filter:')
60   Цикл — for take in excluded
61     Вызывает unreal.log('  {} #{}'.format(take.metadata.slate_name, take.metadata.take_number))
63 Возвращает included
```

<a id="sym-2112726"></a>

## _do_ingest

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/ingest.py, строка 66 · function

```
List[unreal.LiveLinkHubTakeMetadata] _do_ingest( device: LiveLinkHubCaptureDevice, settings: unreal.IngestCapability_Options, takes: List[unreal.LiveLinkHubTakeMetadata], )
```

AST · строки 66–92

```
71 Записывает в failed_takes значение []
72 Записывает в max_digits значение int(math.log10(len(takes))) + 1
74 Цикл — for take_num, take in enumerate(takes, start=1)
75   Вызывает unreal.log( 'Ingesting {:{width}d}/{:{width}d}: {} #{}'.format( take_num, len(takes), take.metadata.slate_name, take.metadata.take_number, width=max_digits ) )
85   Защищённый блок — try
86     Вызывает device.ingest_take(take, settings)
88     Обработчик исключения — except Exception as ex
89       Вызывает unreal.log_error('Ingest failed: {}'.format(ex))
90       Вызывает failed_takes.append(take)
92 Возвращает failed_takes
```

<a id="sym-2112727"></a>

## _do_download

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/ingest.py, строка 95 · function

```
List[unreal.LiveLinkHubTakeMetadata] _do_download( device: LiveLinkHubCaptureDevice, download_directory: str, takes: List[unreal.LiveLinkHubTakeMetadata], )
```

AST · строки 95–122

```
100 Записывает в failed_takes значение []
101 Записывает в max_digits значение int(math.log10(len(takes))) + 1
103 Цикл — for take_num, take in enumerate(takes, start=1)
104   Вызывает unreal.log( 'Downloading {:{width}d}/{:{width}d}: {} #{}'.format( take_num, len(takes), take.metadata.slate_name, take.metadata.take_number, width=max_digits ) )
114   Защищённый блок — try
115     Вызывает device.download_take(take, download_directory)
117     Обработчик исключения — except Exception as ex: # Conversion and import are currently one step, so we report "ingest failure" rather than "import failure"
119       Вызывает unreal.log_error('Ingest failed: {}'.format(ex))
120       Вызывает failed_takes.append(take)
122 Возвращает failed_takes
```

<a id="sym-2112728"></a>

## ingest_takes

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/ingest.py, строка 125 · function

```
List[unreal.LiveLinkHubTakeMetadata] ingest_takes( device: LiveLinkHubCaptureDevice, conversion_settings: unreal.IngestCapability_Options, *, take_filter: Optional[Callable[[unreal.LiveLinkHubTakeMetadata], bool]] = None, )
```

AST · строки 125–168

```
131 Операция — """
    :param device: Capture device instance
    :param conversion_settings: Conversion settings
    :param take_filter: Optional predicate to filter the take list. If not 
        specified all takes will be ingested.

    :return: List of takes which failed to ingest
    """
139 Вызывает unreal.log('Ingesting takes from {}'.format(device.name))
141 Вызывает unreal.log('Fetching take list...')
142 Записывает в takes значение device.fetch_takes()
144 Если len(takes) == 0
145   Вызывает unreal.log_warning('No takes found')
146   Возвращает []
148 Если take_filter is None
149   Записывает в take_filter значение _any_take
151 Записывает в filtered_takes значение _filter_takes(takes, take_filter)
153 Если len(filtered_takes) == 0
154   Вызывает unreal.log_warning('No takes left to ingest after filtering the list')
155   Возвращает []
157 Записывает в failed_takes значение _do_ingest(device, conversion_settings, filtered_takes)
159 Если len(failed_takes) == 0
160   Вызывает unreal.log('Ingest complete')
162 Иначе
163   Вызывает unreal.log('Ingest complete, failed to ingest the following takes:')
165   Цикл — for failed_take in failed_takes
166     Вызывает unreal.log('{} #{}'.format(failed_take.metadata.slate_name, failed_take.metadata.take_number))
168 Возвращает failed_takes
```

<a id="sym-2112729"></a>

## download_takes

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/ingest.py, строка 171 · function

```
List[unreal.LiveLinkHubTakeMetadata] download_takes( device: LiveLinkHubCaptureDevice, download_directory: str, *, take_filter: Optional[Callable[[unreal.LiveLinkHubTakeMetadata], bool]] = None, )
```

AST файла · строки 171–214

```
177 Операция — """
    :param device: Capture device instance
    :param conversion_settings: Conversion settings
    :param take_filter: Optional predicate to filter the take list. If not 
        specified all takes will be ingested.
    
    :return: List of takes which failed to ingest
    """
185 Вызывает unreal.log('Ingesting takes from {}'.format(device.name))
187 Вызывает unreal.log('Fetching take list...')
188 Записывает в takes значение device.fetch_takes()
190 Если len(takes) == 0
191   Вызывает unreal.log_warning('No takes found')
192   Возвращает []
194 Если take_filter is None
195   Записывает в take_filter значение _any_take
197 Записывает в filtered_takes значение _filter_takes(takes, take_filter)
199 Если len(filtered_takes) == 0
200   Вызывает unreal.log_warning('No takes left to ingest after filtering the list')
201   Возвращает []
203 Записывает в failed_takes значение _do_download(device, download_directory, filtered_takes)
205 Если len(failed_takes) == 0
206   Вызывает unreal.log('Ingest complete')
208 Иначе
209   Вызывает unreal.log('Ingest complete, failed to ingest the following takes:')
211   Цикл — for failed_take in failed_takes
212     Вызывает unreal.log('{} #{}'.format(failed_take.metadata.slate_name, failed_take.metadata.take_number))
214 Возвращает failed_takes
```

<a id="sym-2112730"></a>

## __init__

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/unreal_endpoint_manager.py, строка 9 · function

```
__init__(self, *, connect_timeout: int = 120)
```

AST · строки 9–16

```
10 Операция — """
    Creates an Unreal Endpoint Manager - used to discover Unreal clients.

    :param connect_timeout: Timeout (in seconds) for an individual connection attempt
    """
15 Записывает в self._connect_timeout значение connect_timeout
16 Записывает в self._endpoint_manager значение unreal.CaptureManagerUnrealEndpointManager()
```

<a id="sym-2112731"></a>

## wait_for_endpoint_by_host_name

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/unreal_endpoint_manager.py, строка 18 · function

```
wait_for_endpoint_by_host_name( self, host_name : str, *, discovery_timeout: int = 120 )
```

AST · строки 18–39

```
24 Операция — """
    Blocks until a connection is made to the requested Unreal endpoint or 
    the timeout is reached. 

    :param host_name: The host name of the Unreal endpoint
    :param discovery_timeout: Timeout (in seconds)
    :raises TimeoutError
    """
32 Обновляет discovery_timeout_ms операцией : int = с discovery_timeout * 1_000
33 Записывает в success значение self._endpoint_manager.wait_for_endpoint_by_host_name( host_name, discovery_timeout_ms )
38 Если not success
39   Выбрасывает исключение — raise TimeoutError(f'Timed out waiting for endpoint: {host_name}')
```

<a id="sym-2112732"></a>

## get_endpoints

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/unreal_endpoint_manager.py, строка 41 · function

```
get_endpoints(self)
```

AST · строки 41–47

```
42 Операция — """
    Gets the list of already discovered endpoints.

    :return: A list of unreal.CaptureManagerUnrealEndpointInfo
    """
47 Возвращает self._endpoint_manager.get_endpoints()
```

<a id="sym-2112733"></a>

## __enter__

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/unreal_endpoint_manager.py, строка 49 · function

```
__enter__(self)
```

AST · строки 49–51

```
50 Вызывает self._endpoint_manager.start()
51 Возвращает self
```

<a id="sym-2112734"></a>

## __exit__

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/capture/unreal_endpoint_manager.py, строка 53 · function

```
__exit__(self, exc_type, exc_val, exc_tb)
```

AST · строки 53–54

```
54 Вызывает self._endpoint_manager.stop()
```

<a id="sym-2112735"></a>

## print_diagnostic_info

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/examples/live_link_face.py, строка 16 · function

```
print_diagnostic_info()
```

AST · строки 16–30

```
17 Записывает в banner_width значение 120
19 Вызывает unreal.log('-' * banner_width)
20 Вызывает unreal.log('Python diagnostic information')
21 Вызывает unreal.log('-' * banner_width)
23 Вызывает unreal.log('Script: {}'.format(sys.argv[0]))
24 Вызывает unreal.log('Executing from {}'.format(os.getcwd()))
25 Вызывает unreal.log('Module search paths:')
27 Цикл — for path in sys.path
28   Вызывает unreal.log(os.path.abspath(path))
30 Вызывает unreal.log('-' * banner_width)
```

<a id="sym-2112736"></a>

## main

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/examples/live_link_face.py, строка 33 · function

```
main()
```

AST · строки 33–64

```
34 Записывает в parser значение argparse.ArgumentParser(description='Example Live Link Face device ingest', formatter_class=argparse.ArgumentDefaultsHelpFormatter)
35 Вызывает parser.add_argument('--ip-address', required=True, type=str, help='Address of the Live Link Face device')
36 Вызывает parser.add_argument('--port', type=int, default=14785, help='Port used by the Live Link Face device')
37 Записывает в args значение parser.parse_args()
39 Вызывает print_diagnostic_info()
42 Записывает в unreal_hostname значение socket.gethostname()
45 В контексте — with UnrealEndpointManager(connect_timeout=10) as endpoint_manager: # Wait here until we have discovered the unreal client (or the discovery times out)
47   Вызывает endpoint_manager.wait_for_endpoint_by_host_name( unreal_hostname, discovery_timeout=120 )
52   Вызывает unreal.log(f'Discovered {unreal_hostname}')
54   Записывает в settings значение unreal.IngestCapability_Options()
55   Записывает в settings.working_directory значение os.path.join(tempfile.gettempdir(), 'ScriptedIngestConversion')
56   Записывает в settings.download_directory значение os.path.join(tempfile.gettempdir(), 'ScriptedIngestDownload')
57   Записывает в settings.audio.format значение 'wav'
58   Записывает в settings.audio.file_name_prefix значение 'audio'
59   Записывает в settings.video.format значение 'jpeg'
60   Записывает в settings.video.file_name_prefix значение 'frame'
61   Записывает в settings.upload_host_name значение unreal_hostname
63   В контексте — with LiveLinkFaceDevice(args.ip_address, args.port, start_timeout=10) as app
64     Вызывает ingest_takes(app, settings)
```

<a id="sym-2112737"></a>

## print_diagnostic_info

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/examples/live_link_face_download_only.py, строка 16 · function

```
print_diagnostic_info()
```

AST · строки 16–30

```
17 Записывает в banner_width значение 120
19 Вызывает unreal.log('-' * banner_width)
20 Вызывает unreal.log('Python diagnostic information')
21 Вызывает unreal.log('-' * banner_width)
23 Вызывает unreal.log('Script: {}'.format(sys.argv[0]))
24 Вызывает unreal.log('Executing from {}'.format(os.getcwd()))
25 Вызывает unreal.log('Module search paths:')
27 Цикл — for path in sys.path
28   Вызывает unreal.log(os.path.abspath(path))
30 Вызывает unreal.log('-' * banner_width)
```

<a id="sym-2112738"></a>

## main

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/examples/live_link_face_download_only.py, строка 33 · function

```
main()
```

AST · строки 33–43

```
34 Записывает в parser значение argparse.ArgumentParser(description='Example Live Link Face device download', formatter_class=argparse.ArgumentDefaultsHelpFormatter)
35 Вызывает parser.add_argument('--ip-address', required=True, type=str, help='Address of the Live Link Face device')
36 Вызывает parser.add_argument('--port', type=int, default=14785, help='Port used by the Live Link Face device')
37 Записывает в args значение parser.parse_args()
39 Вызывает print_diagnostic_info()
41 В контексте — with LiveLinkFaceDevice(args.ip_address, args.port, start_timeout=10) as app
42   Записывает в download_directory значение os.path.join(tempfile.gettempdir(), 'ScriptedIngestDownload')
43   Вызывает download_takes(app, download_directory)
```

<a id="sym-2112739"></a>

## print_diagnostic_info

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/examples/mono_video_ingest.py, строка 16 · function

```
print_diagnostic_info()
```

AST · строки 16–30

```
17 Записывает в banner_width значение 120
19 Вызывает unreal.log('-' * banner_width)
20 Вызывает unreal.log('Python diagnostic information')
21 Вызывает unreal.log('-' * banner_width)
23 Вызывает unreal.log('Script: {}'.format(sys.argv[0]))
24 Вызывает unreal.log('Executing from {}'.format(os.getcwd()))
25 Вызывает unreal.log('Module search paths:')
27 Цикл — for path in sys.path
28   Вызывает unreal.log(os.path.abspath(path))
30 Вызывает unreal.log('-' * banner_width)
```

<a id="sym-2112740"></a>

## main

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/examples/mono_video_ingest.py, строка 33 · function

```
main()
```

AST · строки 33–64

```
34 Записывает в parser значение argparse.ArgumentParser(description='Example Mono Video Ingest device')
35 Вызывает parser.add_argument('--archive-path', required=True, type=str, help='Path to the mono video')
36 Вызывает parser.add_argument('--video-discovery-expression', type=str, default='<Auto>', help='Format of the video files')
38 Записывает в args значение parser.parse_args()
40 Вызывает print_diagnostic_info()
43 Записывает в unreal_hostname значение socket.gethostname()
46 В контексте — with UnrealEndpointManager(connect_timeout=10) as endpoint_manager: # Wait here until we have discovered the unreal client (or the discovery times out)
48   Вызывает endpoint_manager.wait_for_endpoint_by_host_name( unreal_hostname, discovery_timeout=120 )
53   Вызывает unreal.log(f'Discovered {unreal_hostname}')
55   Записывает в settings значение unreal.IngestCapability_Options()
56   Записывает в settings.working_directory значение os.path.join(tempfile.gettempdir(), 'ScriptedIngestConversion')
57   Записывает в settings.audio.format значение 'wav'
58   Записывает в settings.audio.file_name_prefix значение 'audio'
59   Записывает в settings.video.format значение 'jpeg'
60   Записывает в settings.video.file_name_prefix значение 'frame'
61   Записывает в settings.upload_host_name значение unreal_hostname
63   В контексте — with MonoVideoIngestDevice(args.archive_path, args.video_discovery_expression) as mono_video
64     Вызывает ingest_takes(mono_video, settings)
```

<a id="sym-2112741"></a>

## print_diagnostic_info

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/examples/stereo_video_ingest.py, строка 16 · function

```
print_diagnostic_info()
```

AST · строки 16–30

```
17 Записывает в banner_width значение 120
19 Вызывает unreal.log('-' * banner_width)
20 Вызывает unreal.log('Python diagnostic information')
21 Вызывает unreal.log('-' * banner_width)
23 Вызывает unreal.log('Script: {}'.format(sys.argv[0]))
24 Вызывает unreal.log('Executing from {}'.format(os.getcwd()))
25 Вызывает unreal.log('Module search paths:')
27 Цикл — for path in sys.path
28   Вызывает unreal.log(os.path.abspath(path))
30 Вызывает unreal.log('-' * banner_width)
```

<a id="sym-2112742"></a>

## main

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/examples/stereo_video_ingest.py, строка 33 · function

```
main()
```

AST · строки 33–65

```
34 Записывает в parser значение argparse.ArgumentParser(description='Example Stereo Video Ingest device')
35 Вызывает parser.add_argument('--archive-path', required=True, type=str, help='Path to the stereo take')
36 Вызывает parser.add_argument('--video-discovery-expression', type=str, default='<Auto>', help='Format of the video files')
37 Вызывает parser.add_argument('--audio-discovery-expression', type=str, default='<Auto>', help='Format of the audio files')
39 Записывает в args значение parser.parse_args()
41 Вызывает print_diagnostic_info()
44 Записывает в unreal_hostname значение socket.gethostname()
47 В контексте — with UnrealEndpointManager(connect_timeout=10) as endpoint_manager: # Wait here until we have discovered the unreal client (or the discovery times out)
49   Вызывает endpoint_manager.wait_for_endpoint_by_host_name( unreal_hostname, discovery_timeout=120 )
54   Вызывает unreal.log(f'Discovered {unreal_hostname}')
56   Записывает в settings значение unreal.IngestCapability_Options()
57   Записывает в settings.working_directory значение os.path.join(tempfile.gettempdir(), 'ScriptedIngestConversion')
58   Записывает в settings.audio.format значение 'wav'
59   Записывает в settings.audio.file_name_prefix значение 'audio'
60   Записывает в settings.video.format значение 'jpeg'
61   Записывает в settings.video.file_name_prefix значение 'frame'
62   Записывает в settings.upload_host_name значение unreal_hostname
64   В контексте — with StereoVideoIngestDevice(args.archive_path, args.video_discovery_expression, args.audio_discovery_expression) as stereo_video
65     Вызывает ingest_takes(stereo_video, settings)
```

<a id="sym-2112743"></a>

## print_diagnostic_info

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/examples/take_archive_ingest.py, строка 16 · function

```
print_diagnostic_info()
```

AST · строки 16–30

```
17 Записывает в banner_width значение 120
19 Вызывает unreal.log('-' * banner_width)
20 Вызывает unreal.log('Python diagnostic information')
21 Вызывает unreal.log('-' * banner_width)
23 Вызывает unreal.log('Script: {}'.format(sys.argv[0]))
24 Вызывает unreal.log('Executing from {}'.format(os.getcwd()))
25 Вызывает unreal.log('Module search paths:')
27 Цикл — for path in sys.path
28   Вызывает unreal.log(os.path.abspath(path))
30 Вызывает unreal.log('-' * banner_width)
```

<a id="sym-2112744"></a>

## main

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Content/Python/examples/take_archive_ingest.py, строка 33 · function

```
main()
```

AST · строки 33–62

```
34 Записывает в parser значение argparse.ArgumentParser(description='Example Take Archive Ingest device')
35 Вызывает parser.add_argument('--archive-path', required=True, type=str, help='Path to the take archive')
36 Записывает в args значение parser.parse_args()
38 Вызывает print_diagnostic_info()
41 Записывает в unreal_hostname значение socket.gethostname()
44 В контексте — with UnrealEndpointManager(connect_timeout=10) as endpoint_manager: # Wait here until we have discovered the unreal client (or the discovery times out)
46   Вызывает endpoint_manager.wait_for_endpoint_by_host_name( unreal_hostname, discovery_timeout=10 )
51   Вызывает unreal.log(f'Discovered {unreal_hostname}')
53   Записывает в settings значение unreal.IngestCapability_Options()
54   Записывает в settings.working_directory значение os.path.join(tempfile.gettempdir(), 'ScriptedIngestConversion')
55   Записывает в settings.audio.format значение 'wav'
56   Записывает в settings.audio.file_name_prefix значение 'audio'
57   Записывает в settings.video.format значение 'jpeg'
58   Записывает в settings.video.file_name_prefix значение 'frame'
59   Записывает в settings.upload_host_name значение unreal_hostname
61   В контексте — with TakeArchiveIngestDevice(args.archive_path) as archive
62     Вызывает ingest_takes(archive, settings)
```

<a id="sym-2112745"></a>

## run

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Content/Python/example_device_download.py, строка 28 · function

```
run()
```

AST · строки 28–73

```
29 Записывает в cm значение unreal.CaptureManagerDeviceBlueprintLibrary
32 Вызывает unreal.log("Connecting to {}:{}...".format(DEVICE_IP, DEVICE_PORT))
33 Записывает в session, error_code, error_msg значение cm.connect_to_device_sync( DEVICE_NAME, DEVICE_IP, DEVICE_PORT, CONNECT_TIMEOUT)
36 Если not session
37   Вызывает unreal.log_error("Connect failed: {} ({})".format(error_msg, error_code))
38   Завершает вызов без значения
40 Вызывает unreal.log("Connected to {}".format(session.name))
43 Записывает в takes, error_code, error_msg значение cm.get_device_takes_sync(session)
45 Если error_code != unreal.CaptureManagerDeviceError.NO_ERROR
46   Вызывает unreal.log_error("Failed to list takes: {} ({})".format(error_msg, error_code))
47   Вызывает cm.disconnect_device_sync(session)
48   Завершает вызов без значения
50 Вызывает unreal.log("Found {} take{} on device".format(len(takes), "" if len(takes) == 1 else "s"))
52 Если not takes
53   Вызывает cm.disconnect_device_sync(session)
54   Завершает вызов без значения
57 Записывает в results значение unreal.CaptureManagerDeviceBatchDownloadLibrary.download_device_takes_batch_sync( session, takes, DOWNLOAD_DIR)
60 Записывает в succeeded значение 0
61 Цикл — for r in results
62   Если r.success
63     Обновляет succeeded операцией += с 1
64     Вызывает unreal.log("  OK: {} -> {}".format(r.take_name, r.take_directory_path))
65   Иначе
66     Вызывает unreal.log_error("  FAILED: {} -> {} ({})".format( r.take_name, r.error_message, r.error_code))
69 Вызывает unreal.log("Downloaded {}/{} takes".format(succeeded, len(results)))
72 Вызывает cm.disconnect_device_sync(session)
73 Вызывает unreal.log("Disconnected")
```

<a id="sym-2112746"></a>

## run

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Content/Python/example_device_filtered_download.py, строка 31 · function

```
run()
```

AST · строки 31–98

```
32 Записывает в cm значение unreal.CaptureManagerDeviceBlueprintLibrary
35 Вызывает unreal.log("Connecting to {}:{}...".format(DEVICE_IP, DEVICE_PORT))
36 Записывает в session, error_code, error_msg значение cm.connect_to_device_sync( DEVICE_NAME, DEVICE_IP, DEVICE_PORT, CONNECT_TIMEOUT)
39 Если not session
40   Вызывает unreal.log_error("Connect failed: {} ({})".format(error_msg, error_code))
41   Завершает вызов без значения
43 Вызывает unreal.log("Connected to {}".format(session.name))
46 Записывает в takes, error_code, error_msg значение cm.get_device_takes_sync(session)
48 Если error_code != unreal.CaptureManagerDeviceError.NO_ERROR
49   Вызывает unreal.log_error("Failed to list takes: {} ({})".format(error_msg, error_code))
50   Вызывает cm.disconnect_device_sync(session)
51   Завершает вызов без значения
53 Вызывает unreal.log("Found {} take{} on device".format(len(takes), "" if len(takes) == 1 else "s"))
56 Если SLATE_FILTER and takes
57   Записывает в takes значение [t for t in takes if SLATE_FILTER.lower() in t.slate.lower()]
58   Вызывает unreal.log("  After slate filter '{}': {}".format(SLATE_FILTER, len(takes)))
61 Если AFTER_DATE and takes
62   Записывает в cutoff значение unreal.DateTime(*AFTER_DATE, 0, 0, 0, 0)
63   Записывает в takes значение [t for t in takes if t.date_time >= cutoff]
64   Вызывает unreal.log("  After date >= {}: {}".format(AFTER_DATE, len(takes)))
66 Если BEFORE_DATE and takes
67   Записывает в cutoff значение unreal.DateTime(*BEFORE_DATE, 0, 0, 0, 0)
68   Записывает в takes значение [t for t in takes if t.date_time < cutoff]
69   Вызывает unreal.log("  After date < {}: {}".format(BEFORE_DATE, len(takes)))
72 Если LATEST_COUNT > 0 and takes
73   Записывает в takes значение sorted(takes, key=lambda t: t.date_time, reverse=True)[:LATEST_COUNT]
74   Вызывает unreal.log("  After latest-{}: {}".format(LATEST_COUNT, len(takes)))
76 Если not takes
77   Вызывает unreal.log("Nothing to download after filtering")
78   Вызывает cm.disconnect_device_sync(session)
79   Завершает вызов без значения
82 Записывает в results значение unreal.CaptureManagerDeviceBatchDownloadLibrary.download_device_takes_batch_sync( session, takes, DOWNLOAD_DIR)
85 Записывает в succeeded значение 0
86 Цикл — for r in results
87   Если r.success
88     Обновляет succeeded операцией += с 1
89     Вызывает unreal.log("  OK: {} -> {}".format(r.take_name, r.take_directory_path))
90   Иначе
91     Вызывает unreal.log_error("  FAILED: {} -> {} ({})".format( r.take_name, r.error_message, r.error_code))
94 Вызывает unreal.log("Downloaded {}/{} takes".format(succeeded, len(results)))
97 Вызывает cm.disconnect_device_sync(session)
98 Вызывает unreal.log("Disconnected")
```

<a id="sym-2112747"></a>

## _on_success

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Content/Python/example_ingest_async.py, строка 30 · function

```
_on_success(ingest_id, ingest_type, footage_capture_data)
```

AST · строки 30–33

```
31 Записывает в path значение _PENDING.pop(ingest_id, "?")
32 Вызывает unreal.log("Ingest {} OK: {} -> {}".format( ingest_id, path, footage_capture_data.get_name()))
```

<a id="sym-2112748"></a>

## _on_failure

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Content/Python/example_ingest_async.py, строка 36 · function

```
_on_failure(ingest_id, ingest_type, error_message)
```

AST · строки 36–39

```
37 Записывает в path значение _PENDING.pop(ingest_id, "?")
38 Вызывает unreal.log_error("Ingest {} FAILED: {} -> {}".format( ingest_id, path, error_message))
```

<a id="sym-2112749"></a>

## run

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Content/Python/example_ingest_async.py, строка 42 · function

```
run()
```

AST · строки 42–64

```
43 Операция — global _PENDING, _DELEGATES
44 Записывает в _PENDING, _DELEGATES значение {}, []
46 Записывает в cm значение unreal.CaptureManagerIngestBlueprintLibrary
47 Записывает в params значение unreal.CaptureManagerConversionParams()
49 Цикл — for take_num, path in enumerate(VIDEO_PATHS, start=1)
50   Если not os.path.isfile(path)
51     Вызывает unreal.log_error("Skipping (not a file): " + path)
52     Переходит к следующей итерации — continue
54   Записывает в ok, fail значение unreal.CaptureManagerIngestSuccess(), unreal.CaptureManagerIngestFailed()
55   Вызывает ok.bind_callable(_on_success)
56   Вызывает fail.bind_callable(_on_failure)
57   Обновляет _DELEGATES операцией += с [ok, fail]
59   Записывает в iid значение cm.ingest_mono_video(path, "", SLATE, take_num, params, ok, fail)
60   Записывает в _PENDING[iid] значение path
61   Вызывает unreal.log("Queued ingest {}: {}".format(iid, path))
63 Вызывает unreal.log("Queued {} ingests".format(len(_PENDING)) if _PENDING else "Nothing queued - edit VIDEO_PATHS")
```

<a id="sym-2112750"></a>

## _slate_from_dir

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Content/Python/example_ingest_scan.py, строка 21 · function

```
_slate_from_dir(dir_path)
```

AST · строки 21–23

```
22 Операция — """Derive a slate name from the leaf directory name."""
23 Возвращает os.path.basename(dir_path) or SLATE
```

<a id="sym-2112751"></a>

## run

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Content/Python/example_ingest_scan.py, строка 26 · function

```
run()
```

AST · строки 26–93

```
27 Записывает в cm значение unreal.CaptureManagerIngestBlueprintLibrary
28 Записывает в params значение unreal.CaptureManagerConversionParams()
30 Если not os.path.isdir(SEARCH_ROOT)
31   Вызывает unreal.log_error("Search root does not exist: " + SEARCH_ROOT)
32   Завершает вызов без значения
34 Записывает в dirs значение cm.find_take_directories(SEARCH_ROOT, recursive=True)
35 Вызывает unreal.log("Found {} take director{} under {}".format(len(dirs), "y" if len(dirs) == 1 else "ies", SEARCH_ROOT))
37 Если not dirs
38   Завершает вызов без значения
40 Цикл — for take_num, info in enumerate(dirs, start=1)
41   Записывает в path значение info.path
42   Записывает в slate значение _slate_from_dir(path)
43   Вызывает unreal.log("--- [{}/{}] {} ---".format(take_num, len(dirs), path))
45   Записывает в capture_data значение None
46   Записывает в error значение ""
51   Если info.is_take_archive
52     Вызывает unreal.log("  Type: Take Archive")
53     Записывает в capture_data, error значение cm.ingest_take_archive_sync(path, params)
56   Иначе, если info.is_live_link_face
57     Вызывает unreal.log("  Type: LiveLink Face")
58     Записывает в capture_data, error значение cm.ingest_live_link_face_sync(path, params)
61   Иначе, если len(info.video_files) == 2
62     Записывает в audio значение info.audio_files[0] if info.audio_files else ""
63     Записывает в calib значение info.calibration_files[0] if info.calibration_files else ""
64     Вызывает unreal.log("  Type: Stereo Video  A={}, B={}".format(info.video_files[0], info.video_files[1]))
65     Записывает в capture_data, error значение cm.ingest_stereo_video_sync(info.video_files[0], info.video_files[1], audio, calib, slate, take_num, params)
67   Иначе, если len(info.image_seq_dirs) == 2
68     Записывает в audio значение info.audio_files[0] if info.audio_files else ""
69     Записывает в calib значение info.calibration_files[0] if info.calibration_files else ""
70     Вызывает unreal.log("  Type: Stereo Image Sequence  A={}, B={}".format(info.image_seq_dirs[0], info.image_seq_dirs[1]))
71     Записывает в capture_data, error значение cm.ingest_stereo_video_sync(info.image_seq_dirs[0], info.image_seq_dirs[1], audio, calib, slate, take_num, params)
74   Иначе, если len(info.video_files) == 1
75     Записывает в audio значение info.audio_files[0] if info.audio_files else ""
76     Вызывает unreal.log("  Type: Mono Video  {}".format(info.video_files[0]))
77     Записывает в capture_data, error значение cm.ingest_mono_video_sync(info.video_files[0], audio, slate, take_num, params)
80   Иначе, если info.calibration_files
81     Записывает в calib_path значение info.calibration_files[0]
82     Записывает в calib_name значение _slate_from_dir(path)
83     Вызывает unreal.log("  Type: Calibration  {}".format(calib_path))
84     Записывает в capture_data, error значение cm.ingest_calibration_sync(calib_path, calib_name)
86   Иначе
87     Вызывает unreal.log_warning("  Skipped - could not determine ingest type")
88     Переходит к следующей итерации — continue
90   Если capture_data
91     Вызывает unreal.log("  OK -> {}".format(capture_data.get_name()))
92   Иначе
93     Вызывает unreal.log_error("  FAILED -> {}".format(error))
```

<a id="sym-2112752"></a>

## run

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Content/Python/example_ingest_sync.py, строка 19 · function

```
run()
```

AST · строки 19–34

```
20 Записывает в cm значение unreal.CaptureManagerIngestBlueprintLibrary
21 Записывает в params значение unreal.CaptureManagerConversionParams()
23 Цикл — for take_num, path in enumerate(VIDEO_PATHS, start=1)
24   Если not os.path.isfile(path)
25     Вызывает unreal.log_error("Skipping (not a file): " + path)
26     Переходит к следующей итерации — continue
28   Вызывает unreal.log("Ingesting {}/{}:  {}".format(take_num, len(VIDEO_PATHS), path))
29   Записывает в capture_data, error значение cm.ingest_mono_video_sync(path, "", SLATE, take_num, params)
31   Если capture_data
32     Вызывает unreal.log("  OK -> {}".format(capture_data.get_name()))
33   Иначе
34     Вызывает unreal.log_error("  FAILED -> {}".format(error))
```

<a id="sym-2112753"></a>

## __init__

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/Scripts/mock_kipro_device.py, строка 26 · function

```
__init__(self)
```

AST · строки 26–97

```
27 Записывает в self.lock значение Lock()
30 Записывает в self.firmware_version значение "4.2.0.1"
31 Записывает в self.transport_state значение "Idle"
32 Записывает в self.media_state значение "Record - Play"
33 Записывает в self.custom_clip_name значение "DefaultClip"
34 Записывает в self.custom_take значение "1"
35 Записывает в self.current_clip значение ""
38 Записывает в self.state_transitions значение { "Idle": ["Recording", "Playing Forward"], "Recording": ["Idle"], "Playing Forward": ["Idle"], }
48 Записывает в self.parameters значение { "eParamID_SWVersion": { "value": "67239937", "text": "67239937", # Encoded: 4.2.0.1 -> 0x04020001 -> 67239937 "options": [{"value": "67239937", "text": "67239937", "selected": "true"}] }, "eParamID_TransportState": { "value": "0", "text": "Idle", "options": [ {"value": "0", "text": "Idle", "selected": "true"}, {"value": "1", "text": "Recording", "selected": "false"}, {"value": "2", "text": "Playing Forward", "selected": "false"}, ] }, "eParamID_MediaState": { "value": "0", "text": "Record - Play", "options": [ {"value": "0", "text": "Record - Play", "selected": "true"}, {"value": "1", "text": "Data - LAN", "selected": "false"}, ] }, "eParamID_TransportCommand": { "value": "0", "text": "No Command", "options": [ {"value": "0", "text": "No Command", "selected": "true"}, {"value": "1", "text": "Stop Command", "selected": "false"}, {"value": "2", "text": "Play Reverse Command", "selected": "false"}, {"value": "3", "text": "Play Command", "selected": "false"}, {"value": "4", "text": "Record Command", "selected": "false"}, ] }, "eParamID_CustomClipName": { "value": "DefaultClip", "text": "DefaultClip", "options": [{"value": "DefaultClip", "text": "DefaultClip", "selected": "true"}] }, "eParamID_CustomTake": { "value": "1", "text": "1", "options": [{"value": "1", "text": "1", "selected": "true"}] }, "eParamID_CurrentClip": { "value": "", "text": "", "options": [{"value": "", "text": "", "selected": "true"}] }, }
```

<a id="sym-2112754"></a>

## get_parameter

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/Scripts/mock_kipro_device.py, строка 99 · function

```
get_parameter(self, param_id)
```

AST · строки 99–104

```
100 Операция — """Get parameter value and options"""
101 В контексте — with self.lock
102   Если param_id in self.parameters
103     Возвращает self.parameters[param_id]
104   Возвращает None
```

<a id="sym-2112755"></a>

## set_parameter

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/Scripts/mock_kipro_device.py, строка 106 · function

```
set_parameter(self, param_id, value)
```

AST · строки 106–119

```
107 Операция — """Set parameter value"""
108 В контексте — with self.lock
109   Если param_id == "eParamID_TransportCommand"
110     Возвращает self._handle_transport_command(value)
111   Иначе, если param_id == "eParamID_MediaState"
112     Возвращает self._set_media_state(value)
113   Иначе, если param_id == "eParamID_CustomClipName"
114     Возвращает self._set_custom_clip_name(value)
115   Иначе, если param_id == "eParamID_CustomTake"
116     Возвращает self._set_custom_take(value)
117   Иначе
118     Вызывает print(f"Warning: Unhandled set parameter: {param_id} = {value}")
119     Возвращает True
```

<a id="sym-2112756"></a>

## _handle_transport_command

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/Scripts/mock_kipro_device.py, строка 121 · function

```
_handle_transport_command(self, value)
```

AST · строки 121–161

```
122 Операция — """Handle transport command"""
123 Записывает в command_map значение { "1": "Stop Command", "3": "Play Command", "4": "Record Command", }
129 Записывает в command значение command_map.get(value, "Unknown")
130 Вызывает print(f"\n[TRANSPORT COMMAND] {command} (value={value})")
132 Если value == "4"
133   Если self.transport_state == "Idle"
134     Записывает в self.transport_state значение "Recording"
135     Вызывает self._update_transport_state_param()
137     Записывает в clip_name значение f"{self.custom_clip_name}_Take{self.custom_take}"
138     Записывает в self.current_clip значение clip_name
139     Вызывает self._update_current_clip_param(clip_name)
140     Вызывает print(f"  -> Recording started: {clip_name}")
141   Иначе
142     Вызывает print(f"  -> Cannot record from state: {self.transport_state}")
144 Иначе, если value == "1"
145   Если self.transport_state in ["Recording", "Playing Forward"]
146     Записывает в prev_state значение self.transport_state
147     Записывает в self.transport_state значение "Idle"
148     Вызывает self._update_transport_state_param()
149     Вызывает print(f"  -> Stopped (was {prev_state})")
150   Иначе
151     Вызывает print(f"  -> Already in state: {self.transport_state}")
153 Иначе, если value == "3"
154   Если self.transport_state == "Idle"
155     Записывает в self.transport_state значение "Playing Forward"
156     Вызывает self._update_transport_state_param()
157     Вызывает print(f"  -> Playback started")
158   Иначе
159     Вызывает print(f"  -> Cannot play from state: {self.transport_state}")
161 Возвращает True
```

<a id="sym-2112757"></a>

## _set_media_state

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/Scripts/mock_kipro_device.py, строка 163 · function

```
_set_media_state(self, value)
```

AST · строки 163–183

```
164 Операция — """Set media state (Record-Play vs Data-LAN)"""
165 Если value == "0"
166   Записывает в self.media_state значение "Record - Play"
167   Записывает в text значение "Record - Play"
168 Иначе, если value == "1"
169   Записывает в self.media_state значение "Data - LAN"
170   Записывает в text значение "Data - LAN"
171 Иначе
172   Возвращает False
174 Вызывает print(f"[MEDIA STATE] Changed to: {text}")
177 Записывает в param значение self.parameters["eParamID_MediaState"]
178 Записывает в param["value"] значение value
179 Записывает в param["text"] значение text
180 Цикл — for opt in param["options"]
181   Записывает в opt["selected"] значение "true" if opt["value"] == value else "false"
183 Возвращает True
```

<a id="sym-2112758"></a>

## _set_custom_clip_name

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/Scripts/mock_kipro_device.py, строка 185 · function

```
_set_custom_clip_name(self, value)
```

AST · строки 185–196

```
186 Операция — """Set custom clip name (slate)"""
187 Записывает в self.custom_clip_name значение value
188 Вызывает print(f"[SLATE] Set to: {value}")
191 Записывает в param значение self.parameters["eParamID_CustomClipName"]
192 Записывает в param["value"] значение value
193 Записывает в param["text"] значение value
194 Записывает в param["options"] значение [{"value": value, "text": value, "selected": "true"}]
196 Возвращает True
```

<a id="sym-2112759"></a>

## _set_custom_take

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/Scripts/mock_kipro_device.py, строка 198 · function

```
_set_custom_take(self, value)
```

AST · строки 198–209

```
199 Операция — """Set custom take number"""
200 Записывает в self.custom_take значение value
201 Вызывает print(f"[TAKE] Set to: {value}")
204 Записывает в param значение self.parameters["eParamID_CustomTake"]
205 Записывает в param["value"] значение value
206 Записывает в param["text"] значение value
207 Записывает в param["options"] значение [{"value": value, "text": value, "selected": "true"}]
209 Возвращает True
```

<a id="sym-2112760"></a>

## _update_transport_state_param

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/Scripts/mock_kipro_device.py, строка 211 · function

```
_update_transport_state_param(self)
```

AST · строки 211–226

```
212 Операция — """Update transport state parameter"""
213 Записывает в state_map значение { "Idle": "0", "Recording": "1", "Playing Forward": "2", }
219 Записывает в value значение state_map.get(self.transport_state, "0")
220 Записывает в param значение self.parameters["eParamID_TransportState"]
221 Записывает в param["value"] значение value
222 Записывает в param["text"] значение self.transport_state
225 Цикл — for opt in param["options"]
226   Записывает в opt["selected"] значение "true" if opt["text"] == self.transport_state else "false"
```

<a id="sym-2112761"></a>

## _update_current_clip_param

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/Scripts/mock_kipro_device.py, строка 228 · function

```
_update_current_clip_param(self, clip_name)
```

AST · строки 228–233

```
229 Операция — """Update current clip parameter"""
230 Записывает в param значение self.parameters["eParamID_CurrentClip"]
231 Записывает в param["value"] значение clip_name
232 Записывает в param["text"] значение clip_name
233 Записывает в param["options"] значение [{"value": clip_name, "text": clip_name, "selected": "true"}]
```

<a id="sym-2112762"></a>

## log_message

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/Scripts/mock_kipro_device.py, строка 242 · function

```
log_message(self, format, *args)
```

AST · строки 242–245

```
243 Операция — """Override to customize logging"""
245 Операция — pass
```

<a id="sym-2112763"></a>

## do_GET

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/Scripts/mock_kipro_device.py, строка 247 · function

```
do_GET(self)
```

AST · строки 247–259

```
248 Операция — """Handle GET requests"""
249 Записывает в parsed_url значение urlparse(self.path)
250 Записывает в query_params значение parse_qs(parsed_url.query)
252 Если parsed_url.path == '/options'
253   Вызывает self._handle_get_options(query_params)
254 Иначе, если parsed_url.path == '/config'
255   Вызывает self._handle_set_config(query_params)
256 Иначе, если parsed_url.path == '/descriptors'
257   Вызывает self._handle_get_descriptors(query_params)
258 Иначе
259   Вызывает self.send_error(404, "Not Found")
```

<a id="sym-2112764"></a>

## _handle_get_options

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/Scripts/mock_kipro_device.py, строка 261 · function

```
_handle_get_options(self, query_params)
```

AST · строки 261–282

```
262 Операция — """Handle /options?<param_id> requests"""
265 Записывает в param_id значение self.path.split('?')[1] if '?' in self.path else None
267 Если not param_id
268   Вызывает self.send_error(400, "Missing parameter ID")
269   Завершает вызов без значения
271 Записывает в param_data значение self.device_state.get_parameter(param_id)
273 Если param_data
274   Вызывает print(f"[GET] {param_id} -> {param_data['text']}")
277   Записывает в response значение param_data["options"]
279   Вызывает self._send_json_response(response)
280 Иначе
281   Вызывает print(f"[GET] Unknown parameter: {param_id}")
282   Вызывает self.send_error(404, f"Parameter not found: {param_id}")
```

<a id="sym-2112765"></a>

## _handle_set_config

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/Scripts/mock_kipro_device.py, строка 284 · function

```
_handle_set_config(self, query_params)
```

AST · строки 284–315

```
285 Операция — """Handle /config?action=set&paramid=<id>&value=<val> requests"""
287 Записывает в parts значение self.path.split('?')[1] if '?' in self.path else ""
288 Записывает в params значение {}
289 Цикл — for part in parts.split('&')
290   Если '=' in part
291     Записывает в key, val значение part.split('=', 1)
292     Записывает в params[key] значение val
294 Записывает в action значение params.get('action')
295 Записывает в param_id значение params.get('paramid')
296 Записывает в value значение params.get('value')
298 Если action != 'set' or not param_id or value is None
299   Вызывает self.send_error(400, "Invalid config request")
300   Завершает вызов без значения
303 Операция — import urllib.parse
304 Записывает в value значение urllib.parse.unquote(value)
306 Вызывает print(f"[SET] {param_id} = {value}")
308 Записывает в success значение self.device_state.set_parameter(param_id, value)
310 Если success
312   Записывает в response значение {"status": "ok"}
313   Вызывает self._send_json_response(response)
314 Иначе
315   Вызывает self.send_error(400, "Failed to set parameter")
```

<a id="sym-2112766"></a>

## _handle_get_descriptors

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/Scripts/mock_kipro_device.py, строка 317 · function

```
_handle_get_descriptors(self, query_params)
```

AST · строки 317–323

```
318 Операция — """Handle /descriptors?paramid=* requests (used for caching)"""
321 Вызывает print("[DESCRIPTORS] Requested (returning empty - client will query individually)")
322 Записывает в response значение []
323 Вызывает self._send_json_response(response)
```

<a id="sym-2112767"></a>

## _send_json_response

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/Scripts/mock_kipro_device.py, строка 325 · function

```
_send_json_response(self, data)
```

AST · строки 325–352

```
326 Операция — """Send JavaScript notation response (mimics real AJA Ki Pro format)

    Real AJA Ki Pro devices return JavaScript notation, NOT valid JSON:
    - Property names are unquoted: {value: "text"} instead of {"value": "text"}
    - Trailing semicolon after arrays: [...];

    This format requires sanitization on the client side.
    """
335 Записывает в json_data значение json.dumps(data)
340 Записывает в js_data значение json_data.replace('{"value":', '{value:')
341 Записывает в js_data значение js_data.replace(', "text":', ', text:')
342 Записывает в js_data значение js_data.replace(', "selected":', ', selected:')
345 Если js_data.startswith('[')
346   Обновляет js_data операцией += с ';'
348 Вызывает self.send_response(200)
349 Вызывает self.send_header('Content-Type', 'application/json')
350 Вызывает self.send_header('Content-Length', len(js_data))
351 Вызывает self.end_headers()
352 Вызывает self.wfile.write(js_data.encode('utf-8'))
```

<a id="sym-2112768"></a>

## main

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/Scripts/mock_kipro_device.py, строка 355 · function

```
main()
```

AST · строки 355–383

```
356 Записывает в parser значение argparse.ArgumentParser(description='Mock AJA Ki Pro Device Simulator')
357 Вызывает parser.add_argument('--port', type=int, default=80, help='Port to listen on (default: 80)')
358 Вызывает parser.add_argument('--ip', type=str, default='0.0.0.0', help='IP address to bind to (default: 0.0.0.0)')
359 Записывает в args значение parser.parse_args()
362 Записывает в KiProRequestHandler.device_state значение KiProState()
365 Записывает в server_address значение (args.ip, args.port)
366 Записывает в httpd значение HTTPServer(server_address, KiProRequestHandler)
368 Вызывает print("=" * 60)
369 Вызывает print(f"Mock Ki Pro Device Simulator")
370 Вызывает print("=" * 60)
371 Вызывает print(f"Listening on: http://{args.ip}:{args.port}")
372 Вызывает print(f"Firmware Version: {KiProRequestHandler.device_state.firmware_version}")
373 Вызывает print()
374 Вызывает print("Waiting for connections from Live Link Hub...")
375 Вызывает print("Press Ctrl+C to stop")
376 Вызывает print("=" * 60)
377 Вызывает print()
379 Защищённый блок — try
380   Вызывает httpd.serve_forever()
381   Обработчик исключения — except KeyboardInterrupt
382     Вызывает print("\n\nShutting down server...")
383     Вызывает httpd.shutdown()
```

<a id="sym-2112769"></a>

## test_response_format

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/Scripts/test_mock_format.py, строка 16 · function

```
test_response_format()
```

AST · строки 16–89

```
17 Операция — """Test that the mock returns JavaScript notation, not JSON"""
20 Записывает в state значение KiProState()
23 Записывает в param_data значение state.get_parameter("eParamID_SWVersion")
25 Если not param_data
26   Вызывает print("ERROR: Failed to get parameter data")
27   Возвращает False
30 Операция — import json
31 Записывает в json_data значение json.dumps(param_data["options"])
34 Записывает в js_data значение json_data.replace('{"value":', '{value:')
35 Записывает в js_data значение js_data.replace(', "text":', ', text:')
36 Записывает в js_data значение js_data.replace(', "selected":', ', selected:')
38 Если js_data.startswith('[')
39   Обновляет js_data операцией += с ';'
41 Вызывает print("Generated response format:")
42 Вызывает print(js_data)
43 Вызывает print()
46 Записывает в expected_issues значение [ ('Property names should be unquoted', 'value:' in js_data or '{value:' in js_data), ('Should have trailing semicolon', js_data.endswith(';')), ('Should NOT be valid JSON', '{"value":' not in js_data) ]
52 Записывает в all_passed значение True
53 Цикл — for description, condition in expected_issues
54   Записывает в status значение "[PASS]" if condition else "[FAIL]"
55   Вызывает print(f"{status} {description}")
56   Если not condition
57     Записывает в all_passed значение False
59 Вызывает print()
62 Вызывает print("After sanitization (what C++ will parse):")
63 Записывает в sanitized значение js_data.strip()
64 Если sanitized.endswith(';')
65   Записывает в sanitized значение sanitized[:-1].strip()
68 Операция — import re
69 Записывает в pattern значение r'([,{]\s*)([a-zA-Z_][a-zA-Z0-9_]*)\s*:'
70 Записывает в sanitized значение re.sub(pattern, r'\1"\2":', sanitized)
72 Вызывает print(sanitized)
73 Вызывает print()
76 Защищённый блок — try
77   Записывает в parsed значение json.loads(sanitized)
78   Вызывает print("[PASS] Sanitized format is valid JSON")
79   Вызывает print(f"[PASS] Parsed {len(parsed)} item(s)")
80   Если parsed and len(parsed) > 0
81     Записывает в item значение parsed[0]
82     Вызывает print(f"  - value: {item.get('value')}")
83     Вызывает print(f"  - text: {item.get('text')}")
84     Вызывает print(f"  - selected: {item.get('selected')}")
85   Обработчик исключения — except json.JSONDecodeError as e
86     Вызывает print(f"[FAIL] Sanitized format is NOT valid JSON: {e}")
87     Записывает в all_passed значение False
89 Возвращает all_passed
```

<a id="sym-2112770"></a>

## __init__

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/Scripts/mock_sounddevice_device.py, строка 29 · function

```
__init__(self)
```

AST · строки 29–49

```
30 Записывает в self.lock значение Lock()
33 Записывает в self.transport_state значение "stop"
34 Записывает в self.scene_name значение "DefaultScene"
35 Записывает в self.take_number значение "1"
36 Записывает в self.reel_name значение "20260101"
37 Записывает в self.file_name_format значение "Scene-Take"
38 Записывает в self.current_recording_path значение ""
41 Записывает в self.drive_modes значение { 1: "Record", 2: "Record", 3: "Record", 4: "Record" }
49 Записывает в self.recordings значение {}
```

<a id="sym-2112771"></a>

## start_recording

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/Scripts/mock_sounddevice_device.py, строка 51 · function

```
start_recording(self)
```

AST · строки 51–79

```
52 Операция — """Start recording"""
53 В контексте — with self.lock
54   Если self.transport_state == "stop"
55     Записывает в self.transport_state значение "rec"
58     Если self.file_name_format == "Scene-Take"
59       Записывает в filename значение f"{self.scene_name}_Take{self.take_number}.mov"
60     Иначе
61       Записывает в filename значение f"recording_{int(time.time())}.mov"
64     Записывает в drive_num значение 1
65     Цикл — for d, mode in self.drive_modes.items()
66       Если mode == "Record"
67         Записывает в drive_num значение d
68         Выходит из ближайшего цикла или switch — break
70     Записывает в self.current_recording_path значение f"/HD{drive_num}/{self.reel_name}/{filename}"
72     Вызывает print(f"\n[RECORDING STARTED]")
73     Вызывает print(f"  Path: {self.current_recording_path}")
74     Вызывает print(f"  Scene: {self.scene_name}")
75     Вызывает print(f"  Take: {self.take_number}")
76     Вызывает sys.stdout.flush()
78     Возвращает True
79   Возвращает False
```

<a id="sym-2112772"></a>

## stop_recording

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/Scripts/mock_sounddevice_device.py, строка 81 · function

```
stop_recording(self)
```

AST · строки 81–101

```
82 Операция — """Stop recording"""
83 В контексте — with self.lock
84   Если self.transport_state == "rec"
85     Записывает в self.transport_state значение "stop"
88     Если self.current_recording_path
89       Записывает в self.recordings[self.current_recording_path] значение { "timecodeStart": "01:00:00:00", "duration": 123.45, "sampleRate": 48000, "bitDepth": 24 }
96     Вызывает print(f"\n[RECORDING STOPPED]")
97     Вызывает print(f"  Path: {self.current_recording_path}")
98     Вызывает sys.stdout.flush()
100     Возвращает True
101   Возвращает False
```

<a id="sym-2112773"></a>

## set_setting

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/Scripts/mock_sounddevice_device.py, строка 103 · function

```
set_setting(self, key, value)
```

AST · строки 103–129

```
104 Операция — """Set a device setting"""
105 В контексте — with self.lock
106   Если key == "FileNameFormat"
107     Записывает в self.file_name_format значение value
108     Вызывает print(f"[SETTING] FileNameFormat = {value}")
109     Вызывает sys.stdout.flush()
110   Иначе, если key == "ReelName"
111     Записывает в self.reel_name значение value
112     Вызывает print(f"[SETTING] ReelName = {value}")
113     Вызывает sys.stdout.flush()
114   Иначе, если key == "SceneName"
115     Записывает в self.scene_name значение value
116     Вызывает print(f"[SETTING] SceneName = {value}")
117     Вызывает sys.stdout.flush()
118   Иначе, если key == "TakeNumber"
119     Записывает в self.take_number значение value
120     Вызывает print(f"[SETTING] TakeNumber = {value}")
121     Вызывает sys.stdout.flush()
122   Иначе, если key.startswith("RecordToDrive")
123     Записывает в drive_num значение int(key[-1])
124     Записывает в self.drive_modes[drive_num] значение value
125     Вызывает print(f"[SETTING] Drive {drive_num} = {value}")
126     Вызывает sys.stdout.flush()
127   Иначе
128     Вызывает print(f"[SETTING] {key} = {value} (unhandled)")
129     Вызывает sys.stdout.flush()
```

<a id="sym-2112774"></a>

## __init__

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/Scripts/mock_sounddevice_device.py, строка 135 · function

```
__init__(self, username="guest", password="guest")
```

AST · строки 135–140

```
136 Записывает в self.username значение username
137 Записывает в self.password значение password
138 Записывает в self.realm значение "Sound Devices API"
139 Записывает в self.nonce значение secrets.token_hex(16)
140 Записывает в self.opaque значение secrets.token_hex(16)
```

<a id="sym-2112775"></a>

## generate_challenge

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/Scripts/mock_sounddevice_device.py, строка 142 · function

```
generate_challenge(self)
```

AST · строки 142–144

```
143 Операция — """Generate WWW-Authenticate header"""
144 Возвращает f'Digest realm="{self.realm}", nonce="{self.nonce}", qop="auth", opaque="{self.opaque}"'
```

<a id="sym-2112776"></a>

## verify_response

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/Scripts/mock_sounddevice_device.py, строка 146 · function

```
verify_response(self, auth_header, method, uri)
```

AST · строки 146–189

```
147 Операция — """Verify Authorization header"""
148 Если not auth_header or not auth_header.startswith("Digest ")
149   Возвращает False
152 Записывает в auth_str значение auth_header[7:]
153 Записывает в parts значение {}
156 Цикл — for part in auth_str.split(",")
157   Записывает в part значение part.strip()
158   Если "=" in part
159     Записывает в key, value значение part.split("=", 1)
160     Записывает в key значение key.strip()
161     Записывает в value значение value.strip().strip('"')
162     Записывает в parts[key] значение value
165 Если "response" not in parts or "nonce" not in parts
166   Возвращает False
170 Записывает в ha1_input значение f"{self.username}:{self.realm}:{self.password}"
171 Записывает в ha1 значение hashlib.md5(ha1_input.encode()).hexdigest()
174 Записывает в ha2_input значение f"{method}:{uri}"
175 Записывает в ha2 значение hashlib.md5(ha2_input.encode()).hexdigest()
178 Если "qop" in parts and parts["qop"] == "auth"
180   Записывает в nc значение parts.get("nc", "00000001")
181   Записывает в cnonce значение parts.get("cnonce", "")
182   Записывает в response_input значение f"{ha1}:{parts['nonce']}:{nc}:{cnonce}:{parts['qop']}:{ha2}"
183 Иначе
185   Записывает в response_input значение f"{ha1}:{parts['nonce']}:{ha2}"
187 Записывает в expected_response значение hashlib.md5(response_input.encode()).hexdigest()
189 Возвращает parts["response"] == expected_response
```

<a id="sym-2112777"></a>

## log_message

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/Scripts/mock_sounddevice_device.py, строка 199 · function

```
log_message(self, format, *args)
```

AST · строки 199–201

```
200 Операция — """Suppress default logging"""
201 Операция — pass
```

<a id="sym-2112778"></a>

## do_GET

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/Scripts/mock_sounddevice_device.py, строка 203 · function

```
do_GET(self)
```

AST · строки 203–230

```
204 Операция — """Handle GET requests"""
206 Записывает в auth_header значение self.headers.get("Authorization")
208 Если not auth_header
210   Вызывает self.send_response(401)
211   Вызывает self.send_header("WWW-Authenticate", self.auth_handler.generate_challenge())
212   Вызывает self.send_header("Content-Length", "0")
213   Вызывает self.end_headers()
214   Завершает вызов без значения
217 Если not self.auth_handler.verify_response(auth_header, "GET", self.path)
218   Вызывает self.send_error(401, "Unauthorized")
219   Завершает вызов без значения
222 Записывает в parsed значение urlparse(self.path)
223 Записывает в path_parts значение parsed.path.split("/")
225 Если len(path_parts) >= 2 and path_parts[1] == "sounddevices"
227   Записывает в command значение "/".join(path_parts[2:])
228   Вызывает self.handle_command(command)
229 Иначе
230   Вызывает self.send_error(404, "Not Found")
```

<a id="sym-2112779"></a>

## handle_command

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/Scripts/mock_sounddevice_device.py, строка 232 · function

```
handle_command(self, command)
```

AST · строки 232–283

```
233 Операция — """Route command to appropriate handler"""
235 Если command == "tmcode"
236   Вызывает self.send_text_response("01:00:00:00")
239 Иначе, если command == "transport"
240   Вызывает self.send_json_response({"Transport": self.device_state.transport_state})
243 Иначе, если command == "settransport/rec"
244   Вызывает self.device_state.start_recording()
245   Вызывает self.send_text_response("OK")
247 Иначе, если command == "settransport/stop"
248   Вызывает self.device_state.stop_recording()
249   Вызывает self.send_text_response("OK")
252 Иначе, если command.startswith("setsetting/")
253   Записывает в param значение command[11:]
254   Если "=" in param
255     Записывает в key, value значение param.split("=", 1)
256     Записывает в value значение unquote(value)
257     Вызывает self.device_state.set_setting(key, value)
258   Вызывает self.send_text_response("OK")
261 Иначе, если command == "invoke/RemoteApi/currentRecordTake()"
262   Записывает в path значение self.device_state.current_recording_path or "/HD1/default.mov"
263   Вызывает self.send_json_response({"String": path})
266 Иначе, если command.startswith("filedetails/")
267   Записывает в file_path значение command[12:]
268   Если file_path in self.device_state.recordings
269     Записывает в metadata значение self.device_state.recordings[file_path]
270     Вызывает self.send_json_response({"FileDetails": metadata})
271   Иначе
273     Вызывает self.send_json_response({ "FileDetails": { "timecodeStart": "01:00:00:00", "duration": 60.0, "sampleRate": 48000, "bitDepth": 24 } })
282 Иначе
283   Вызывает self.send_error(404, f"Unknown command: {command}")
```

<a id="sym-2112780"></a>

## send_text_response

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/Scripts/mock_sounddevice_device.py, строка 285 · function

```
send_text_response(self, text)
```

AST · строки 285–292

```
286 Операция — """Send plain text response"""
287 Записывает в response значение text.encode()
288 Вызывает self.send_response(200)
289 Вызывает self.send_header("Content-Type", "text/plain")
290 Вызывает self.send_header("Content-Length", str(len(response)))
291 Вызывает self.end_headers()
292 Вызывает self.wfile.write(response)
```

<a id="sym-2112781"></a>

## send_json_response

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/Scripts/mock_sounddevice_device.py, строка 294 · function

```
send_json_response(self, data)
```

AST · строки 294–301

```
295 Операция — """Send JSON response"""
296 Записывает в response значение json.dumps(data).encode()
297 Вызывает self.send_response(200)
298 Вызывает self.send_header("Content-Type", "application/json")
299 Вызывает self.send_header("Content-Length", str(len(response)))
300 Вызывает self.end_headers()
301 Вызывает self.wfile.write(response)
```

<a id="sym-2112782"></a>

## main

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/Scripts/mock_sounddevice_device.py, строка 304 · function

```
main()
```

AST · строки 304–343

```
305 Записывает в parser значение argparse.ArgumentParser(description="Mock Sound Devices Recorder Simulator")
306 Вызывает parser.add_argument("--port", type=int, default=8080, help="HTTP port (default: 8080)")
307 Вызывает parser.add_argument("--ip", type=str, default="0.0.0.0", help="Bind IP address (default: 0.0.0.0)")
308 Вызывает parser.add_argument("--username", type=str, default="guest", help="Auth username (default: guest)")
309 Вызывает parser.add_argument("--password", type=str, default="guest", help="Auth password (default: guest)")
310 Записывает в args значение parser.parse_args()
313 Вызывает sys.stdout.reconfigure(line_buffering=True)
314 Вызывает sys.stderr.reconfigure(line_buffering=True)
317 Записывает в device_state значение SoundDeviceState()
318 Записывает в auth_handler значение DigestAuthHandler(username=args.username, password=args.password)
321 Записывает в SoundDeviceRequestHandler.device_state значение device_state
322 Записывает в SoundDeviceRequestHandler.auth_handler значение auth_handler
325 Записывает в server значение HTTPServer((args.ip, args.port), SoundDeviceRequestHandler)
327 Вызывает print("=" * 60)
328 Вызывает print("Mock Sound Devices Recorder Simulator")
329 Вызывает print("=" * 60)
330 Вызывает print(f"Listening on: http://{args.ip}:{args.port}")
331 Вызывает print(f"Authentication: {args.username} / {args.password}")
332 Вызывает print(f"Realm: {auth_handler.realm}")
333 Вызывает print()
334 Вызывает print("Waiting for connections from Live Link Hub...")
335 Вызывает print("Press Ctrl+C to stop")
336 Вызывает print("=" * 60)
337 Вызывает print()
339 Защищённый блок — try
340   Вызывает server.serve_forever()
341   Обработчик исключения — except KeyboardInterrupt
342     Вызывает print("\n\nShutting down...")
343     Вызывает server.shutdown()
```

<a id="sym-2112783"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Content/Python/sb_script_new_config.py, строка 18 · function

```
__init__(self, scriptargs)
```

AST · строки 18–29

```
19 Вызывает super().__init__(scriptargs)
22 Записывает в self.params значение json.load(open(scriptargs))
25 Если self.params['bAutoDeleteScriptArgsFile']
26   Защищённый блок — try
27     Вызывает os.remove(scriptargs)
28     Обработчик исключения — except Exception as exc
29       Вызывает LOGGER.warning(f"Could not delete temporary script arguments file '{scriptargs}'", exc_info=exc)
```

<a id="sym-2112784"></a>

## on_preinit

Plugins/VirtualProduction/Switchboard/Content/Python/sb_script_new_config.py, строка 31 · function

```
on_preinit(self)
```

AST · строки 31–32

```
32 Вызывает super().on_preinit()
```

<a id="sym-2112785"></a>

## on_postinit

Plugins/VirtualProduction/Switchboard/Content/Python/sb_script_new_config.py, строка 34 · function

```
on_postinit(self, app: SwitchboardDialog)
```

AST · строки 34–114

```
35 Вызывает super().on_postinit(app)
38 Вызывает app.listener_launcher.launch()
42 Записывает в p4_settings значение { 'p4_enabled': False, 'source_control_workspace': None, 'p4_sync_path': None, 'p4_engine_path': None }
49 Записывает в config_name значение self.params['configName']
51 Если not config_name
52   Записывает в config_name значение CONFIG_MGR.config_dir / 'auto' / f'auto_{uuid.uuid4().hex}{CONFIG_SUFFIX}'
54 Вызывает app.create_new_config( file_path=config_name, uproject=str(Path(self.params['projectPath'])), engine_dir=self.params['engineDir'], p4_settings=p4_settings )
61 Записывает в devices значение {}
64 Если self.params['bUseLocalhost']
65   Вызывает SETTINGS.ADDRESS.update_value('127.0.0.1')
68 Записывает в devices['Unreal'] значение [ { 'name': f'Editor_{i+1}', 'address': SETTINGS.ADDRESS.get_value(), 'kwargs': {} } for i in range(self.params['numEditorDevices']) ]
78 Если self.params['displayClusterConfigPath']
79   Вызывает DevicenDisplay.csettings['ndisplay_config_file'].update_value(self.params['displayClusterConfigPath'])
80   Записывает в devices['nDisplay'] значение DevicenDisplay.parse_config(self.params['displayClusterConfigPath']).nodes
83 Если self.params['bUseLocalhost']
84   Цикл — for devicearray in devices.values()
85     Цикл — for device in devicearray
86       Записывает в device['address'] значение SETTINGS.ADDRESS.get_value()
89 Вызывает app.device_manager.add_devices(devices)
96 Вызывает CONFIG.add_single_level(self.params['map'])
97 Вызывает app.refresh_levels(CONFIG.get_levels())
98 Записывает в app.level значение self.params['map']
101 Если self.params['bAutoConnect']
102   Цикл — for device in app.device_manager.devices(): # When forcing localhost, we're usually interested in launching a single node
104     Если self.params['bUseLocalhost'] and isinstance(device, DevicenDisplay)
105       Если device.name == DevicenDisplay.csettings['primary_device_name'].get_value()
106         Вызывает device.connect_listener()
107     Иначе
108       Вызывает device.connect_listener()
111 Вызывает app.set_multiuser_session_name(f"MU_{Path(config_name).stem}_1")
114 Вызывает CONFIG.save()
```

<a id="sym-2112786"></a>

## on_exit

Plugins/VirtualProduction/Switchboard/Content/Python/sb_script_new_config.py, строка 116 · function

```
on_exit(self)
```

AST · строки 116–117

```
117 Вызывает super().on_exit()
```

<a id="sym-2112787"></a>

## find_engine_ancestor_dir

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sb_setup.py, строка 24 · function

```
pathlib.Path find_engine_ancestor_dir(start: pathlib.Path)
```

AST · строки 24–36

```
25 Операция — ''' Searches parent directories recursively for SB prerequisites. '''
26 Записывает в search значение start
27 Цикл с условием — while search != search.parent
28   Записывает в sb_thirdparty_subdir значение ( search / 'Extras/ThirdPartyNotUE/SwitchboardThirdParty')
31   Если sb_thirdparty_subdir.is_dir()
32     Возвращает search
33   Иначе
34     Записывает в search значение search.parent
36 Выбрасывает исключение — raise RuntimeError("Couldn't find prerequisites in ancestor directories")
```

<a id="sym-2112788"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sb_setup.py, строка 56 · function

```
__init__(self, *args, **kwargs)
```

AST · строки 56–58

```
57 Записывает в self.post_setup_succeeded значение False
58 Вызывает super().__init__(*args, **kwargs)
```

<a id="sym-2112789"></a>

## post_setup

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sb_setup.py, строка 60 · function

```
post_setup(self, context)
```

AST · строки 60–81

```
61 Защищённый блок — try
62   Вызывает logging.info('post_setup() - calling install_scripts()')
63   Вызывает self.install_scripts(context, str( SWITCHBOARD_PATH / 'venv_install_scripts'))
66   Вызывает logging.info('post_setup() - invoking pip install')
67   Записывает в args значение [context.env_exe, '-m', 'pip', 'install', '-r', str(SB_THIRDPARTY_PATH / 'requirements.txt')]
69   В контексте — with subprocess.Popen(args, stdout=subprocess.PIPE, stderr=subprocess.STDOUT) as proc
71     Цикл — for line in proc.stdout
72       Вызывает logging.info(f'pip> {line.decode().rstrip()}')
74     Записывает в exit_code значение proc.wait()
76     Вызывает logging.info(f'pip install exited with code {exit_code}')
78     Если exit_code == 0
79       Записывает в self.post_setup_succeeded значение True
80   Обработчик исключения — except Exception as exc
81     Вызывает logging.error('SbEnvBuilder.post_setup() failed', exc_info=exc)
```

<a id="sym-2112790"></a>

## build_parser

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sb_setup.py, строка 86 · function

```
argparse.ArgumentParser build_parser(cls)
```

AST · строки 86–109

```
87 Записывает в parser значение argparse.ArgumentParser()
90 Вызывает parser.add_argument( '--log-level', default='INFO', help='DEBUG, INFO (default), WARNING, ERROR, CRITICAL')
94 Записывает в subparsers значение parser.add_subparsers(dest='action')
95 Записывает в subparsers.required значение True
98 Записывает в install_parser значение subparsers.add_parser('install')
99 Вызывает install_parser.add_argument( '--venv-dir', type=pathlib.Path, required=True, help='Path to virtual environment directory')
104 Записывает в verify_parser значение subparsers.add_parser('verify')
105 Вызывает verify_parser.add_argument( '--output-json', action='store_true', help='All output is returned in the form of a JSON object')
109 Возвращает parser
```

<a id="sym-2112791"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sb_setup.py, строка 111 · function

```
__init__(self)
```

AST · строки 111–112

```
112 Записывает в self.parser значение self.build_parser()
```

<a id="sym-2112792"></a>

## ensure_rsync_copied

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sb_setup.py, строка 114 · function

```
ensure_rsync_copied(self)
```

AST · строки 114–126

```
115 Если not sys.platform.startswith('win')
116   Завершает вызов без значения
118 Если not (CWRSYNC_DEST_DIR / 'bin/rsync.exe').exists()
119   Вызывает logging.info('Copying cwrsync')
120   Вызывает shutil.copytree(CWRSYNC_SRC_DIR, CWRSYNC_DEST_DIR, dirs_exist_ok=True)
123 Если not (CWRSYNC_FSTAB_PATH).exists()
124   Вызывает logging.info('Writing cwrsync fstab')
125   В контексте — with open(CWRSYNC_FSTAB_PATH, 'wt', encoding='utf-8') as fstab
126     Вызывает fstab.write(CWRSYNC_FSTAB_CONTENTS)
```

<a id="sym-2112793"></a>

## is_venv

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sb_setup.py, строка 129 · function

```
bool is_venv(checkdir: pathlib.Path)
```

AST · строки 129–166

```
130 Операция — ''' Conservative estimate of whether `dir` contains a Python venv. '''
131 Если not checkdir.is_dir()
132   Возвращает False
136 Обновляет expected_files операцией : Set[str] = с {'pyvenv.cfg', 'provision.log'}
137 Обновляет expected_dirs операцией : Set[str] = с {'include', 'lib'}
138 Если sys.platform.startswith('win')
139   Вызывает expected_dirs.update(['scripts'])
140 Иначе
141   Вызывает expected_dirs.update(['bin', 'lib64'])
143 Обновляет existing_files операцией : Set[str] = с set()
144 Обновляет existing_dirs операцией : Set[str] = с set()
146 В контексте — with os.scandir(checkdir) as scan
147   Цикл — for entry in scan
148     Обновляет name операцией : str = с entry.name
149     Если sys.platform.startswith('win')
150       Записывает в name значение name.lower()
152     Если entry.is_dir()
153       Вызывает existing_dirs.add(name)
154     Иначе, если entry.is_file()
155       Вызывает existing_files.add(name)
157 Записывает в unexpected_files значение existing_files - expected_files
158 Записывает в unexpected_dirs значение existing_dirs - expected_dirs
160 Если len(unexpected_files) or len(unexpected_dirs)
161   Записывает в unexpected значение unexpected_dirs | unexpected_files
162   Вызывает logging.warning( f'is_venv(): Unexpected files/directories: {unexpected}')
164   Возвращает False
166 Возвращает True
```

<a id="sym-2112794"></a>

## run_install

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sb_setup.py, строка 168 · function

```
int run_install(self, options: argparse.Namespace)
```

AST · строки 168–222

```
169 Если sys.platform.startswith('win')
170   Вызывает self.ensure_rsync_copied()
172 Обновляет venv_dir операцией : pathlib.Path = с options.venv_dir
175 Записывает в venv_dir значение pathlib.Path(os.path.abspath(venv_dir.resolve()))
177 Вызывает logging.info(f'VENV_DIR: {venv_dir}')
179 Записывает в dest_not_empty значение False
180 Если venv_dir.exists()
181   В контексте — with os.scandir(venv_dir) as scan
182     Если next(scan, None)
183       Записывает в dest_not_empty значение True
185 Если dest_not_empty
186   Если self.is_venv(venv_dir)
187     Вызывает logging.info('Removing existing venv')
190     Вложенное определение — def rmtree_on_error(func, path, exc_info):
204     Вызывает shutil.rmtree(venv_dir, onerror=rmtree_on_error)
205   Иначе
206     Вызывает logging.error( 'Refusing to (re)install into VENV_DIR ' 'which does not appear to be a venv')
209     Возвращает 1
211 Записывает в builder значение SbEnvBuilder( with_pip=True, symlinks=(os.name == 'posix'), prompt='switchboard_venv')
216 Вызывает logging.info('Creating virtual environment')
217 Вызывает builder.create(venv_dir)
219 Если builder.post_setup_succeeded
220   Возвращает 0
221 Иначе
222   Возвращает 1
```

<a id="sym-2112795"></a>

## run_install::rmtree_on_error

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sb_setup.py, строка 190 · function

```
run_install::rmtree_on_error(func, path, exc_info)
```

AST · строки 190–202

```
191 Если sys.platform.startswith('win')
192   Записывает в stat_result значение os.stat(path)
193   Записывает в attrs значение stat_result.st_file_attributes
194   Если attrs & stat.FILE_ATTRIBUTE_READONLY
195     Записывает в mode значение stat_result.st_mode
196     Вызывает logging.debug(f'Removing read-only: {path}')
197     Вызывает os.chmod(path, mode | stat.S_IWRITE)
198     Вызывает os.unlink(path)
199     Если not os.path.exists(path)
200       Завершает вызов без значения
202 Выбрасывает исключение — raise exc_info[1]
```

<a id="sym-2112796"></a>

## run_verify

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sb_setup.py, строка 224 · function

```
Dict[str,Any] run_verify(self, options: argparse.Namespace)
```

AST · строки 224–246

```
225 Записывает в result значение {}
226 Записывает в result['imports'] значение { 'aioquic': False, 'PySide6': False, 'pythonosc.osc_server': False, 'requests': False, 'six': False, }
234 Записывает в result['success'] значение True
235 Цикл — for package in result['imports'].keys()
236   Записывает в stmt значение f'import {package}'
237   Защищённый блок — try
238     Вызывает importlib.import_module(package)
239     Вызывает logging.info(f'Third-party import succeeded: `{stmt}`')
240     Записывает в result['imports'][package] значение True
241     Обработчик исключения — except Exception as exc
242       Вызывает logging.error(f'Third-party import failed: `{stmt}`', exc_info=exc)
244       Записывает в result['success'] значение False
246 Возвращает result
```

<a id="sym-2112797"></a>

## run

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sb_setup.py, строка 248 · function

```
int run(self, args: Optional[Sequence[str]] = None)
```

AST · строки 248–291

```
249 Записывает в options значение self.parser.parse_args(args)
251 Записывает в root_logger значение logging.getLogger()
252 Вызывает root_logger.setLevel(options.log_level)
254 Записывает в shortfmt значение logging.Formatter('(%(levelname)s) %(message)s')
255 Записывает в longfmt значение logging.Formatter('%(asctime)s %(levelname)-8s %(message)s')
256 Записывает в longfmt.default_msec_format значение '%s.%03d'
258 Записывает в stderr_handler значение logging.StreamHandler()
259 Записывает в stderr_handler.formatter значение shortfmt
261 Записывает в log_buffer значение io.StringIO()
262 Записывает в buffer_handler значение logging.StreamHandler(log_buffer)
263 Записывает в buffer_handler.formatter значение longfmt
265 Вызывает logging.basicConfig(handlers=[stderr_handler, buffer_handler])
267 Если options.action == 'install'
268   Записывает в install_result значение self.run_install(options)
269   В контексте — with open(options.venv_dir / 'provision.log', 'wt+', encoding='utf-8') as logfile
271     Вызывает logfile.write(log_buffer.getvalue())
272   Возвращает install_result
273 Иначе, если options.action == 'verify'
274   Если options.output_json
276     Вызывает root_logger.removeHandler(stderr_handler)
279   Записывает в verify_result значение self.run_verify(options)
281   Если options.output_json
283     Записывает в verify_result['log'] значение log_buffer.getvalue()
286     Вызывает print(json.dumps(verify_result, indent=4))
288   Возвращает 0
289 Иначе
291   Операция — assert False
```

<a id="sym-2112798"></a>

## main

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sb_setup.py, строка 294 · function

```
int main()
```

AST · строки 294–298

```
295 Записывает в app значение SbSetup()
296 Записывает в result значение app.run()
297 Вызывает logging.info(f'Finished with return code {result}')
298 Возвращает result
```

<a id="sym-2112799"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 41 · function

```
__init__( self, depot_path: str, client_path: Optional[str], rev: int, size: int, action: str )
```

AST · строки 41–53

```
45 Записывает в self.depot_path значение depot_path
46 Записывает в self.client_path значение client_path
47 Записывает в self.rev значение rev
48 Записывает в self.size значение size
49 Записывает в self.action значение action
53 Записывает в self.clobber значение False
```

<a id="sym-2112800"></a>

## spec

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 56 · function

```
str spec(self)
```

AST · строки 56–60

```
57 Операция — '''
    Returns the full path + rev spec (compatible with `p4 sync -L`).
    '''
60 Возвращает f'{self.depot_path}#{self.rev}'
```

<a id="sym-2112801"></a>

## __str__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 62 · function

```
str __str__(self)
```

AST · строки 62–63

```
63 Возвращает f'{self.spec} ({friendly_bytes(self.size)}) ({self.action})'
```

<a id="sym-2112802"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 70 · function

```
__init__(self)
```

AST · строки 70–73

```
71 Обновляет self.sync_files операцией : dict[str, SyncFile] = с {}
72 Записывает в self.workload_size значение 0
73 Обновляет self.client_path_to_depot_path операцией : dict[str, str] = с {}
```

<a id="sym-2112803"></a>

## add_or_replace

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 75 · function

```
add_or_replace(self, new_file: SyncFile)
```

AST · строки 75–82

```
76 Если new_file.depot_path in self.sync_files
77   Вызывает self.remove(new_file.depot_path)
78 Записывает в self.sync_files[new_file.depot_path] значение new_file
79 Обновляет self.workload_size операцией += с new_file.size
80 Если new_file.client_path
81   Записывает в self.client_path_to_depot_path[ new_file.client_path] значение new_file.depot_path
```

<a id="sym-2112804"></a>

## add

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 84 · function

```
add(self, new_file: SyncFile)
```

AST · строки 84–86

```
85 Операция — assert new_file.depot_path not in self.sync_files
86 Вызывает self.add_or_replace(new_file)
```

<a id="sym-2112805"></a>

## remove

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 88 · function

```
remove(self, depot_path: str)
```

AST · строки 88–94

```
89 Записывает в remove_file значение self.sync_files[depot_path]
90 Обновляет self.workload_size операцией -= с remove_file.size
91 Операция — del self.sync_files[depot_path]
92 Если remove_file.client_path is not None
93   Если remove_file.client_path in self.client_path_to_depot_path
94     Операция — del self.client_path_to_depot_path[remove_file.client_path]
```

<a id="sym-2112806"></a>

## get_by_client_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 96 · function

```
Optional[SyncFile] get_by_client_path(self, client_path: str)
```

AST · строки 96–99

```
97 Если client_path in self.client_path_to_depot_path
98   Записывает в depot_path значение self.client_path_to_depot_path[client_path]
99   Возвращает self.sync_files.get(depot_path)
```

<a id="sym-2112807"></a>

## p4_sync_worker

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 102 · function

```
p4_sync_worker( sync_workload: SyncWorkload, *, completion_queue: Optional[Queue[SyncFile]] = None, clobber_queue: Optional[Queue[SyncFile]] = None, dry_run: bool = False, force: bool = False, port: Optional[str] = None, user: Optional[str] = None, client: Optional[str] = None, )
```

AST · строки 102–203

```
113 Операция — '''
    Performs a sync (subset), and reports file sync completions via
    `completion_queue`.
    '''
117 Записывает в gopts значение []
118 Записывает в opts значение ['--parallel=0']
123 Записывает в workload_has_deletes значение any( x.rev == 0 for x in sync_workload.sync_files.values())
125 Если not workload_has_deletes
126   Вызывает opts.append('-L')
128 Если dry_run
129   Вызывает opts.append('-n')
131 Если force
132   Вызывает opts.append('-f')
134 Записывает в argfile значение tempfile.NamedTemporaryFile( prefix=f'{SCRIPT_NAME}-', suffix='.txt', mode='wt', delete=False)
136 Вызывает gopts.extend(['-x', argfile.name])
138 Цикл — for item in sync_workload.sync_files.values()
139   Вызывает argfile.write(f'{item.spec}\n')
140 Вызывает argfile.close()
142 Обновляет p4kwargs операцией : dict[str, Any] = с {'port': port, 'user': user, 'client': client}
144 Записывает в proc значение p4_utils.p4('sync', opts, gopts, **p4kwargs)
146 Записывает в remaining_work значение copy.deepcopy(sync_workload)
148 Вложенное определение — def complete_item(depot_path: str):
154 Записывает в CLOBBER_PREFIX значение b"Can't clobber writable file "
156 Цикл с условием — while True
157   Защищённый блок — try
158     Записывает в record значение marshal.load(proc.stdout)
159     Обработчик исключения — except EOFError
160       Выходит из ближайшего цикла или switch — break
162   Если record[b'code'] == b'stat'
163     Записывает в depot_path значение record[b'depotFile'].decode()
164     Вызывает complete_item(depot_path)
165     Переходит к следующей итерации — continue
166   Иначе, если record[b'code'] == b'error'
167     Обновляет data операцией : bytes = с record[b'data']
172     Если data.startswith(CLOBBER_PREFIX)
174       Записывает в clobber_client_path значение data[len(CLOBBER_PREFIX):-1].decode()
175       Записывает в clobber_file значение sync_workload.get_by_client_path( clobber_client_path)
177       Если clobber_file
178         Если clobber_queue
179           Вызывает clobber_queue.put(copy.deepcopy(clobber_file))
180         Иначе
183           Вызывает logging.error(record[b'data'].decode())
184       Иначе
186         Вызывает logging.error('Unable to map clobber file to depot path: ' f'{clobber_client_path}')
188       Переходит к следующей итерации — continue
192   Вызывает logging.warning(f'p4_sync_worker(): Unhandled record: {record}')
194 Вызывает proc.stdout.close()
195 Вызывает os.unlink(argfile.name)
199 Если len(remaining_work.sync_files)
200   Цикл — for depot_path, item in remaining_work.sync_files.copy().items()
201     Вызывает logging.warning('p4_sync_worker(): Flushing item not explicitly ' f'completed: {item}')
203     Вызывает complete_item(depot_path)
```

<a id="sym-2112808"></a>

## p4_sync_worker::complete_item

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 148 · function

```
p4_sync_worker::complete_item(depot_path: str)
```

AST · строки 148–152

```
149 Записывает в completed_file значение remaining_work.sync_files[depot_path]
150 Вызывает remaining_work.remove(depot_path)
151 Если completion_queue is not None
152   Вызывает completion_queue.put(completed_file)
```

<a id="sym-2112809"></a>

## p4_get_preview_sync_files

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 206 · function

```
SyncWorkload p4_get_preview_sync_files( input_specs: list[str], *, port: Optional[str] = None, user: Optional[str] = None, client: Optional[str] = None, )
```

AST · строки 206–258

```
213 Операция — ''' Runs a preview sync to generate a list of files and revisions. '''
214 Записывает в result_workload значение SyncWorkload()
216 Обновляет p4kwargs операцией : dict[str, Any] = с {'port': port, 'user': user, 'client': client}
217 Записывает в records значение p4_utils.p4_get_records( 'sync', ['-n', *input_specs], include_info=True, include_error=True, **p4kwargs)
221 Цикл — for record in records
222   Если record[b'code'] == b'stat'
223     Записывает в depot_path значение record[b'depotFile'].decode()
224     Записывает в action значение record[b'action'].decode()
225     Записывает в client_path значение None
226     Если b'clientFile' in record
227       Записывает в client_path значение record[b'clientFile'].decode()
229     Если action == 'deleted'
232       Записывает в rev значение 0
233       Записывает в size значение 0
234     Иначе
235       Записывает в rev значение int(record[b'rev'])
236       Записывает в size значение int(record[b'fileSize'])
238     Вызывает result_workload.add_or_replace(SyncFile(depot_path, client_path, rev, size, action))
240     Переходит к следующей итерации — continue
241   Иначе, если record[b'code'] == b'info'
242     Записывает в msg значение f'{record[b"data"].decode()}'
243     Если record[b'level'] > 0
244       Вызывает logging.warning(msg)
245     Иначе
246       Вызывает logging.info(msg)
247     Переходит к следующей итерации — continue
248   Иначе, если record[b'code'] == b'error'
249     Если record[b'data'].endswith(b'up-to-date.\n')
250       Вызывает logging.info(record[b'data'].decode().rstrip())
251       Переходит к следующей итерации — continue
252     Иначе, если record[b'data'].endswith(b'no such file(s).\n')
253       Переходит к следующей итерации — continue
255   Вызывает logging.warning('p4_get_preview_sync_files(): Unhandled record: ' f'{record}')
258 Возвращает result_workload
```

<a id="sym-2112810"></a>

## friendly_bytes

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 261 · function

```
str friendly_bytes(size: float)
```

AST · строки 261–267

```
262 Записывает в suffixes значение ['bytes', 'KiB', 'MiB', 'GiB', 'TiB']
263 Записывает в mag значение 0
264 Цикл с условием — while size >= 1000
265   Обновляет size операцией /= с 1024
266   Обновляет mag операцией += с 1
267 Возвращает f'{size:.{2 if mag>0 else 0}f} {suffixes[mag]}'
```

<a id="sym-2112811"></a>

## p4_sync

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 270 · function

```
Optional[int] p4_sync( total_work: SyncWorkload, num_workers: int = MAX_PARALLEL_WORKERS, *, clobber_filter_fn: Optional[Callable[[SyncWorkload], None]] = None, progress_fn: Optional[Callable[[int, int, int, int], None]] = None, dry_run: bool = False, port: Optional[str] = None, user: Optional[str] = None, client: Optional[str] = None, )
```

AST · строки 270–382

```
282 Вызывает logging.info('Determining files to be synced')
284 Обновляет p4kwargs операцией : dict[str, Any] = с {'port': port, 'user': user, 'client': client}
286 Если len(total_work.sync_files) < 1
287   Вызывает logging.info('Nothing to do')
288   Возвращает None
294 Записывает в nondelete_work значение SyncWorkload()
295 Записывает в delete_work значение SyncWorkload()
296 Цикл — for item in total_work.sync_files.copy().values()
297   Если item.rev == 0
298     Вызывает delete_work.add(item)
299   Иначе
300     Вызывает nondelete_work.add(item)
303 Записывает в total_delete_files значение len(delete_work.sync_files)
304 Если total_delete_files > 0
305   Вызывает logging.info(f'Removing {total_delete_files} files from workspace...')
307   Обновляет clobber_queue операцией : Optional[Queue[SyncFile]] = с None
308   Если clobber_filter_fn
309     Записывает в clobber_queue значение Queue()
311   Вызывает p4_sync_worker(delete_work, clobber_queue=clobber_queue, dry_run=dry_run, **p4kwargs)
315   Если clobber_queue and (clobber_queue.qsize() > 0)
316     Записывает в clobber_work значение SyncWorkload()
317     Цикл с условием — while clobber_queue.qsize() > 0
318       Вызывает clobber_work.add(clobber_queue.get())
320     Вызывает clobber_filter_fn(clobber_work)
322     Цикл — for depot_path, file in clobber_work.sync_files.copy().items()
323       Если not file.clobber
324         Вызывает logging.error('NOT clobbering writable file: ' f'{file.client_path or file.depot_path}')
326         Вызывает clobber_work.remove(depot_path)
327       Иначе
328         Вызывает logging.warning('Forcing clobber of writable file: ' f'{file.client_path}')
331     Записывает в num_files_to_clobber значение len(clobber_work.sync_files)
332     Если num_files_to_clobber
333       Вызывает logging.info(f'Clobbering {num_files_to_clobber} files')
334       Вызывает p4_sync_worker(clobber_work, force=True, dry_run=dry_run, **p4kwargs)
336   Вызывает logging.info('Done removing files from workspace')
340 Обновляет clobber_queue операцией : Optional[Queue[SyncFile]] = с None
341 Если clobber_filter_fn
342   Записывает в clobber_queue значение Queue()
344 Вызывает dispatch_sync_workers( nondelete_work, num_workers, dry_run=dry_run, clobber_queue=clobber_queue, progress_fn=progress_fn, **p4kwargs)
354 Если clobber_queue and (clobber_queue.qsize() > 0)
355   Записывает в clobber_work значение SyncWorkload()
356   Цикл с условием — while clobber_queue.qsize() > 0
357     Вызывает clobber_work.add(clobber_queue.get())
359   Вызывает clobber_filter_fn(clobber_work)
361   Цикл — for depot_path, file in clobber_work.sync_files.copy().items()
362     Если not file.clobber
363       Вызывает logging.error('NOT clobbering writable file: ' f'{file.client_path or file.depot_path}')
365       Вызывает clobber_work.remove(depot_path)
366     Иначе
367       Вызывает logging.warning('Forcing clobber of writable file: ' f'{file.client_path}')
370   Записывает в num_files_to_clobber значение len(clobber_work.sync_files)
371   Если num_files_to_clobber
372     Вызывает logging.info(f'Clobbering {num_files_to_clobber} files')
373     Вызывает dispatch_sync_workers( clobber_work, num_workers, dry_run=dry_run, force=True, progress_fn=progress_fn, **p4kwargs)
381 Вызывает logging.info('Sync complete')
382 Возвращает 0
```

<a id="sym-2112812"></a>

## dispatch_sync_workers

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 385 · function

```
int dispatch_sync_workers( work: SyncWorkload, num_workers: int, *, dry_run: bool = False, force: bool = False, clobber_queue: Optional[Queue[SyncFile]] = None, progress_fn: Optional[Callable[[int, int, int, int], None]] = None, port: Optional[str] = None, user: Optional[str] = None, client: Optional[str] = None, )
```

AST · строки 385–472

```
397 Операция — ''' Divides `work` evenly among up to `num_workers` sync subprocesses. '''
399 Записывает в total_sync_bytes значение work.workload_size
400 Записывает в total_sync_files значение len(work.sync_files)
401 Вызывает logging.info(f'Syncing {friendly_bytes(total_sync_bytes)} ' f'in {total_sync_files:,} files')
406 Записывает в num_workers значение min(filter(None, [num_workers, (os.cpu_count() or 1) - 1, total_sync_files, MAX_PARALLEL_WORKERS]))
410 Записывает в worker_loads значение [SyncWorkload() for _ in range(num_workers)]
411 Записывает в work.sync_files значение dict(sorted(work.sync_files.items(), key=lambda x: x[1].size, reverse=True))
413 Цикл — for sync_item in work.sync_files.values()
414   Записывает в lightest_load значение min(worker_loads, key=lambda x: (x.workload_size, len(x.sync_files)))
416   Вызывает lightest_load.add_or_replace(sync_item)
418 Вызывает logging.info(f'Using {num_workers} parallel workers')
421 Обновляет completion_queue операцией : Queue[SyncFile] = с Queue()
424 Обновляет workers операцией : list[threading.Thread] = с []
425 Цикл — for i in range(num_workers)
426   Записывает в worker_name значение f'Worker {i}'
427   Записывает в load значение worker_loads[i]
428   Если num_workers > 1
429     Вызывает logging.info( f'    {worker_name} - {friendly_bytes(load.workload_size)} ' f'in {len(load.sync_files):,} files')
433   Записывает в worker значение threading.Thread( name=worker_name, target=p4_sync_worker, args=(load,), kwargs={'completion_queue': completion_queue, 'clobber_queue': clobber_queue, 'force': force, 'dry_run': dry_run, 'port': port, 'user': user, 'client': client} )
441   Вызывает workers.append(worker)
442   Вызывает worker.start()
447 Записывает в remaining_load значение copy.deepcopy(work)
448 Записывает в remaining_num_files значение len(remaining_load.sync_files)
449 Цикл с условием — while remaining_num_files
450   Защищённый блок — try
451     Записывает в completed_file значение completion_queue.get(timeout=1.0)
452     Обработчик исключения — except Empty
453       Если any(worker.is_alive() for worker in workers)
454         Переходит к следующей итерации — continue
455       Иначе
456         Вызывает logging.error(f'{remaining_num_files} unsynced files ' 'remaining, but all workers have exited')
458         Возвращает 1
460   Вызывает remaining_load.remove(completed_file.depot_path)
461   Записывает в remaining_num_files значение len(remaining_load.sync_files)
463   Если progress_fn is not None
464     Записывает в completed_bytes значение total_sync_bytes - remaining_load.workload_size
465     Записывает в completed_files значение total_sync_files - remaining_num_files
466     Вызывает progress_fn(completed_bytes, total_sync_bytes, completed_files, total_sync_files)
469 Цикл — for worker in workers
470   Вызывает worker.join()
472 Возвращает 0
```

<a id="sym-2112813"></a>

## path_is_relative_to

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 475 · function

```
bool path_is_relative_to( root: Union[str, os.PathLike[str]], other: Union[str, os.PathLike[str]] )
```

AST · строки 475–483

```
479 Защищённый блок — try
480   Вызывает pathlib.PurePath(other).relative_to(root)
481   Возвращает True
482   Обработчик исключения — except ValueError
483     Возвращает False
```

<a id="sym-2112814"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 487 · function

```
__init__(self)
```

AST · строки 487–522

```
488 Записывает в self.parser значение self.build_parser()
489 Записывает в self.log_string значение io.StringIO()
491 Обновляет self.uproj_path операцией : Optional[pathlib.Path] = с None
492 Обновляет self.project_dir операцией : Optional[pathlib.Path] = с None
493 Обновляет self.engine_dir операцией : Optional[pathlib.Path] = с None
494 Обновляет self.additional_paths_to_sync операцией : list[str] = с []
495 Обновляет self.sync_engine_cl операцией : Optional[int] = с None
496 Обновляет self.sync_project_cl операцией : Optional[int] = с None
497 Обновляет self.clobber_engine операцией : bool = с False
498 Обновляет self.clobber_project операцией : bool = с False
499 Обновляет self.generate_after_sync операцией : bool = с False
500 Обновляет self.ugs_versioning операцией : bool = с False
501 Обновляет self.no_fast_sync операцией : bool = с False
504 Обновляет self.use_ugs операцией : bool = с False
505 Обновляет self.sync_pcbs операцией : bool = с False
506 Обновляет self.ugs_lib_dir операцией : Optional[pathlib.Path] = с None
508 Обновляет self.dry_run операцией : bool = с False
509 Обновляет self.p4port операцией : Optional[str] = с None
510 Обновляет self.p4user операцией : Optional[str] = с None
511 Обновляет self.p4client операцией : Optional[str] = с None
512 Обновляет self.p4client_project операцией : Optional[str] = с None
513 Обновляет self.p4kwargs операцией : dict[str, Any] = с {}
514 Обновляет self.p4clientspec операцией : dict[str, str] = с {}
516 Обновляет self.engine_state операцией : Optional[SbListenerHelper.EngineSyncState] = с None
517 Обновляет self.project_state операцией : Optional[SbListenerHelper.SyncState] = с None
519 Если UGS.SyncFilters.supported()
520   Записывает в self.ugs_filters значение UGS.SyncFilters()
521 Иначе
522   Записывает в self.ugs_filters значение None
```

<a id="sym-2112815"></a>

## build_parser

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 525 · function

```
build_parser(cls)
```

AST · строки 525–569

```
526 Записывает в parser значение argparse.ArgumentParser()
529 Вызывает parser.add_argument('--log-level', default='INFO', help='Sets the minimum severity of log messages before appearing on stderr.', choices=list(filter(lambda n: n != 'NOTSET', [n for n, _ in logging.getLevelNamesMapping().items()] + ['NONE'])))
534 Записывает в subparsers значение parser.add_subparsers(dest='action')
535 Записывает в subparsers.required значение True
538 Записывает в p4_parser значение argparse.ArgumentParser(add_help=False)
539 Вызывает p4_parser.add_argument('-p', '--p4port', type=str, help='Override Perforce P4UPORT')
541 Вызывает p4_parser.add_argument('-u', '--p4user', type=str, help='Override Perforce P4USER')
543 Вызывает p4_parser.add_argument('-c', '--p4client', type=str, help='Override Perforce P4CLIENT')
545 Вызывает p4_parser.add_argument('--p4client-project', type=str, help='Override Perforce P4CLIENT just for project operations')
547 Вызывает p4_parser.add_argument('--project', type=pathlib.Path, metavar='UPROJECT', help='Path to .uproject file')
549 Вызывает p4_parser.add_argument('--engine-dir', type=pathlib.Path, help='Path to Engine directory. If omitted, the ancestors of the ' 'project directory will be searched')
552 Вызывает p4_parser.add_argument('--engine-cl', type=int, help='Changelist to sync engine to (requires UPROJECT)')
554 Вызывает p4_parser.add_argument('--project-cl', type=int, help='Changelist to sync project to (requires UPROJECT)')
558 Вызывает p4_parser.add_argument('--include-categories', type=str, help='List of UGS SyncCategory UUIDs to include in sync')
560 Вызывает p4_parser.add_argument('--custom-view', type=str, help='Comma-separated Perforce wildcards to exclude from sync')
562 Вызывает p4_parser.add_argument('--remove-excluded-workspace-files', action='store_true', help='Scan workspace to remove all files excluded by sync filter')
566 Вызывает cls.build_sync_parser(subparsers.add_parser(Subcommands.Sync, parents=[p4_parser]))
567 Вызывает cls.build_syncstatus_parser(subparsers.add_parser(Subcommands.SyncStatus, parents=[p4_parser]))
569 Возвращает parser
```

<a id="sym-2112816"></a>

## build_sync_parser

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 572 · function

```
build_sync_parser(cls, sync_parser: argparse.ArgumentParser)
```

AST · строки 572–603

```
573 Операция — ''' Configures subparser arguments specific to the `sync` subcommand. '''
575 Вызывает sync_parser.add_argument('--generate', action='store_true', help='Run GenerateProjectFiles after syncing')
577 Вызывает sync_parser.add_argument('--clobber-engine', action='store_true', help='Override noclobber for engine files')
579 Вызывает sync_parser.add_argument('--clobber-project', action='store_true', help='Override noclobber for project files')
581 Вызывает sync_parser.add_argument('--ugs-versioning', action='store_true', help='Maintain depot CompatibleChangelist (e.g. hotfix stream)')
583 Вызывает sync_parser.add_argument('--no-fast-sync', action='store_true', help='Disable "fast sync" (revision range) optimization')
586 Вызывает sync_parser.add_argument('-n', '--dry-run', action='store_true', help='Preview sync; do not update files')
590 Вызывает sync_parser.add_argument('--use-ugs', action='store_true', help='Specifies that UnrealGameSync should be used to sync the ' 'project and engine together.')
593 Вызывает sync_parser.add_argument('--use-pcbs', action='store_true', help='Specifies that precompiled binaries should be synced along ' 'with the project (requires syncing via UnrealGameSync).')
596 Вызывает sync_parser.add_argument('--ugs-lib-dir', type=pathlib.Path, help='Directory path specifying where to find the UnrealGameSync ' 'library (ugs.dll).')
601 Вызывает sync_parser.add_argument('--dump-sync', type=argparse.FileType('wt'), metavar='SYNC_WORKLOAD_TEXT_FILE', help='Write the complete list of depot paths and revisions that ' 'would be synced, but exit without syncing')
```

<a id="sym-2112817"></a>

## build_syncstatus_parser

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 606 · function

```
build_syncstatus_parser(cls, syncstatus_parser: argparse.ArgumentParser)
```

AST · строки 606–608

```
607 Операция — ''' Configures subparser arguments specific to the `syncstatus` subcommand. '''
608 Операция — pass
```

<a id="sym-2112818"></a>

## run

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 610 · function

```
int run(self, args: Optional[Sequence[str]] = None)
```

AST · строки 610–666

```
611 Записывает в options значение self.parser.parse_args(args)
613 Записывает в file_handler значение logging.FileHandler('sbl_helper.log', mode='w', encoding='utf-8')
614 Обновляет handlers операцией : list[logging.Handler] = с [file_handler]
615 Обновляет string_handler операцией : logging.StreamHandler | None = с None
616 Обновляет stderr_handler операцией : logging.StreamHandler | None = с None
619 Если options.log_level.lower() != 'none'
620   Записывает в stderr_handler значение logging.StreamHandler()
621   Вызывает stderr_handler.setLevel(options.log_level)
622   Вызывает stderr_handler.setFormatter(logging.Formatter('%(relativeCreated)06dms %(levelname)-8s %(message)s'))
623   Вызывает handlers.append(stderr_handler)
625   Записывает в string_handler значение logging.StreamHandler(self.log_string)
626   Вызывает string_handler.setLevel(options.log_level)
627   Вызывает handlers.append(string_handler)
629 Вызывает logging.basicConfig( level=logging.NOTSET, format='%(asctime)s [%(levelname)-8s] <%(name)s>: %(message)s', handlers=handlers )
635 Вызывает logging.debug(f'Options: {options}')
637 Если options.project
638   Защищённый блок — try
639     Записывает в self.uproj_path значение options.project.resolve(strict=True)
640     Обработчик исключения — except FileNotFoundError
641       Вызывает self.parser.error('argument --project: FileNotFoundError: ' f'{options.project}')
644   Защищённый блок — try
645     Записывает в _ значение json.load(self.uproj_path.open())
646     Обработчик исключения — except json.JSONDecodeError
647       Вызывает self.parser.error('argument --project: unable to parse JSON' f'\n\n{traceback.format_exc()}')
650 Записывает в self.engine_dir значение self.find_engine_dir(options)
652 Если not self.engine_dir and not self.uproj_path
653   Вызывает self.parser.error('Neither engine nor project path were provided')
655 Записывает в self.project_dir значение self.uproj_path.parent if self.uproj_path else None
658 Записывает в self.engine_state значение self.read_engine_sync_state()
659 Записывает в self.project_state значение self.read_project_sync_state()
661 Если options.action == Subcommands.Sync
662   Возвращает self.run_sync(options)
663 Иначе, если options.action == Subcommands.SyncStatus
664   Возвращает self.run_syncstatus(options)
666 Операция — assert False
```

<a id="sym-2112819"></a>

## _get_sync_workload

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 668 · function

```
tuple[SyncWorkload,BuildVerInfo] _get_sync_workload( self, options: argparse.Namespace, *, engine_dir: pathlib.Path | None = None, prev_engine_cl: Optional[int] = None, sync_engine_cl: Optional[int] = None, project_dir: pathlib.Path | None = None, prev_project_cl: Optional[int] = None, sync_project_cl: Optional[int] = None, port: Optional[str] = None, user: Optional[str] = None, client: Optional[str] = None, )
```

AST · строки 668–821

```
682 Операция — assert engine_dir or project_dir
684 Обновляет p4kwargs операцией : dict[str, Any] = с {'port': port, 'user': user, 'client': client}
686 Обновляет engine_paths операцией : list[str] = с []
687 Обновляет project_paths операцией : list[str] = с []
688 Обновляет pathspecs операцией : list[str] = с []
690 Записывает в ugs_config значение UGS.parse_depot_ugs_configs(engine_dir=engine_dir, project_dir=project_dir, **p4kwargs)
694 Записывает в self.additional_paths_to_sync значение ugs_config.try_get('Perforce', 'AdditionalPathsToSync') or []
697 Если options.include_categories or options.custom_view
698   Если not self.ugs_filters
699     Вызывает self.parser.error('Sync filters were specified, but filtering is unavailable (missing P4Python?)')
701   Если options.include_categories
702     Записывает в include_ids значение set( uuid.UUID(id) for id in options.include_categories.split(','))
705     Вызывает self.ugs_filters.read_categories_from_ini_parser(ugs_config)
706     Цикл — for cat in self.ugs_filters.categories.values()
707       Если cat.catid not in include_ids
708         Вызывает logging.debug(f'Excluding sync filter "{cat.name}"')
709         Вызывает self.ugs_filters.exclude_category(cat.catid)
710       Иначе
711         Вызывает include_ids.remove(cat.catid)
714     Если len(include_ids)
715       Записывает в unknown значение ', '.join(str(id) for id in include_ids)
716       Вызывает self.parser.error( f'Unknown --include-categories: {unknown}')
719   Если options.custom_view
720     Обновляет custom_views операцией : list[str] = с options.custom_view.split(',')
721     Цикл — for view in custom_views
722       Вызывает self.ugs_filters.map.insert(view)
724   Вызывает logging.debug(f'Sync filter: {self.ugs_filters.map.as_array()}')
726 Если sync_engine_cl
727   Операция — assert engine_dir
728   Вызывает engine_paths.append(f'{engine_dir.parent / "*"}')
729   Вызывает engine_paths.append(f'{engine_dir / "..."}')
731   Записывает в revspec значение f'@{sync_engine_cl}'
732   Если prev_engine_cl and prev_engine_cl <= sync_engine_cl
733     Записывает в revspec значение f'@{prev_engine_cl},{sync_engine_cl}'
735   Вызывает pathspecs.extend( [f'{path}{revspec}' for path in engine_paths])
738 Если sync_project_cl
739   Операция — assert project_dir
740   Вызывает project_paths.append(f'{project_dir / "..."}')
742   Цикл — for path in self.additional_paths_to_sync
743     Вызывает project_paths.append(f'//{self.p4client}{path}')
745   Записывает в revspec значение f'@{sync_project_cl}'
746   Если prev_project_cl and prev_project_cl <= sync_project_cl
747     Записывает в revspec значение f'@{prev_project_cl},{sync_project_cl}'
749   Вызывает pathspecs.extend( [f'{path}{revspec}' for path in project_paths])
752 Если len(pathspecs) < 1
753   Вызывает self.parser.error('Nothing specified to sync')
754 Иначе
755   Вызывает logging.info('Scheduled for sync:')
756   Цикл — for pathspec in pathspecs
757     Вызывает logging.info(f' - {pathspec}')
759 Вызывает logging.info('Determining CompatibleChangelist')
762 Записывает в buildver_info значение self.get_buildver_info(engine_paths, project_paths[:1])
764 Если sync_engine_cl
766   Если buildver_info.local_path and buildver_info.have_rev
767     Вызывает pathspecs.append(f"{buildver_info.local_path}#0")
769 Записывает в remove_excluded_workload значение SyncWorkload()
770 Если options.remove_excluded_workspace_files and self.ugs_filters
771   Вызывает logging.info('Finding files in workspace that need to be removed.')
772   Записывает в haves значение p4_utils.p4_have([*engine_paths, *project_paths], **p4kwargs)
773   Если stream := self.p4clientspec.get('Stream')
774     Записывает в stream_path значение pathlib.PurePosixPath(stream)
775     Записывает в num_exclusions значение 0
776     Цикл — for have in haves
777       Записывает в client_str значение have['path']
778       Записывает в depot_str значение have['depotFile']
779       Записывает в depot_path значение pathlib.PurePosixPath(depot_str)
780       Записывает в rel_path значение f'/{depot_path.relative_to(stream_path)}'
781       Если not self.ugs_filters.includes_path(rel_path)
782         Обновляет num_exclusions операцией += с 1
783         Вызывает remove_excluded_workload.add( SyncFile(depot_str, client_str, 0, 0, 'deleted'))
785     Вызывает logging.info(f'Found {num_exclusions:,} excluded files')
786   Иначе
787     Вызывает logging.error('Unable to determine stream from client spec')
789 Вложенное определение — def sync_filter(workload: SyncWorkload):
818 Записывает в sync_workload значение p4_get_preview_sync_files(pathspecs, **p4kwargs)
819 Вызывает sync_filter(sync_workload)
821 Возвращает sync_workload, buildver_info
```

<a id="sym-2112820"></a>

## _get_sync_workload::sync_filter

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 789 · function

```
_get_sync_workload::sync_filter(workload: SyncWorkload)
```

AST · строки 789–816

```
791 Записывает в buildver_path значение buildver_info.depot_path
792 Если buildver_path and (buildver_path in workload.sync_files)
793   Если workload.sync_files[buildver_path].rev != 0
794     Вызывает workload.remove(buildver_path)
796 Если self.ugs_filters and self.ugs_filters.excluded_categories
797   Записывает в num_files значение len(workload.sync_files)
798   Вызывает logging.info(f'Applying sync filters... ({num_files:,} files)')
799   Если stream := self.p4clientspec.get('Stream')
800     Записывает в stream_path значение pathlib.PurePosixPath(stream)
801     Обновляет excluded_files операцией : set[str] = с set()
802     Цикл — for depot_str, syncfile in workload.sync_files.items()
803       Записывает в depot_path значение pathlib.PurePosixPath(depot_str)
804       Записывает в depot_rel_path значение f'/{depot_path.relative_to(stream_path)}'
805       Если not self.ugs_filters.includes_path(depot_rel_path)
806         Вызывает excluded_files.add(depot_str)
808     Записывает в num_exclusions значение len(excluded_files)
809     Вызывает logging.info(f'Filter excluded {num_exclusions:,} files')
810     Цикл — for exclusion in excluded_files
811       Вызывает workload.sync_files.pop(exclusion)
812   Иначе
813     Вызывает logging.error('Unable to determine stream from client spec')
815 Цикл — for removal in remove_excluded_workload.sync_files.values()
816   Вызывает workload.add_or_replace(removal)
```

<a id="sym-2112821"></a>

## run_sync

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 823 · function

```
int run_sync(self, options: argparse.Namespace)
```

AST · строки 823–938

```
824 Вызывает self.check_sync_options(options)
826 Записывает в sync_result значение None
827 Если self.use_ugs
828   Записывает в sync_result значение UGS.sync( self.uproj_path, sync_cl=self.sync_project_cl, sync_pcbs=self.sync_pcbs, ugs_bin_dir=self.ugs_lib_dir, user=self.p4user, client=self.p4client )
836 Иначе
837   Записывает в prev_engine_cl значение self.engine_state.changelist if self.engine_state else None
838   Записывает в prev_project_cl значение self.project_state.changelist if self.project_state else None
841   Если self.engine_dir
842     Записывает в ugs_state_path значение self.engine_dir.parent / '.ugs' / 'state.json'
843     Если ugs_state_path.exists()
844       В контексте — with open(ugs_state_path, 'rt', encoding='utf-8') as f
845         Защищённый блок — try
846           Записывает в ugs_state значение json.load(f)
847           Записывает в ugs_last_sync_time значение ugs_state['LastSyncTime']
848           Записывает в ugs_last_sync_datetime значение datetime.datetime.fromisoformat(ugs_last_sync_time)
849           Если self.engine_state and self.engine_state.sync_time < ugs_last_sync_datetime
850             Вызывает logging.warning('Disabling fast sync because UGS last synced the workspace')
851             Записывает в self.no_fast_sync значение True
852           Обработчик исключения — except Exception
853             Вызывает logging.warning('Error comparing .ugs/state.json LastSyncTime')
855   Если self.no_fast_sync
856     Вызывает logging.info('Fast sync is disabled')
857     Записывает в prev_engine_cl значение None
858     Записывает в prev_project_cl значение None
859   Иначе
860     Если (not self.engine_state or not self.engine_state.last_synced_project or self.engine_state.last_synced_project != self.uproj_path )
864       Вызывает logging.warning('Project fast sync disabled because last synced project differs')
865       Если self.engine_state
866         Вызывает logging.warning(f'({self.engine_state.last_synced_project})')
867       Записывает в prev_project_cl значение None
869   Записывает в sync_workload, buildver_info значение self._get_sync_workload(options, engine_dir=self.engine_dir, prev_engine_cl=prev_engine_cl, sync_engine_cl=self.sync_engine_cl, project_dir=self.project_dir, prev_project_cl=prev_project_cl, sync_project_cl=self.sync_project_cl, **self.p4kwargs)
880   Обновляет write_workload_file операцией : io.TextIOWrapper | None = с options.dump_sync
881   Если write_workload_file is not None
882     Цикл — for item in sync_workload.sync_files.values()
883       Вызывает write_workload_file.write(f'{item.spec}\n')
884     Возвращает 0
886   Вложенное определение — def clobber_filter(clobber: SyncWorkload):
903   Если not self.dry_run
904     Вызывает self.write_sync_state()
906   Записывает в sync_result значение p4_sync( sync_workload, clobber_filter_fn=clobber_filter, progress_fn=self.on_sync_progress, dry_run=self.dry_run, port=self.p4port, user=self.p4user, client=self.p4client, )
916   Если sync_result is None or self.dry_run
917     Возвращает 0
920   Если buildver_info.local_path and buildver_info.updated_text
921     Вызывает logging.info('Updating Build.version')
922     Защищённый блок — try
923       В контексте — with open(buildver_info.local_path, 'wt', encoding='utf-8') as buildver_file
924         Вызывает buildver_file.write(buildver_info.updated_text)
925       Обработчик исключения — except Exception as exc
926         Вызывает logging.error('Exception writing to Build.version', exc_info=exc)
929 Если self.generate_after_sync
930   Вызывает logging.info('Generating project files...')
931   Записывает в gpf_result значение self.generate_project_files()
932   Если gpf_result == 0
933     Вызывает logging.info('Done generating project files')
934   Иначе
935     Вызывает logging.error(f'GenerateProjectFiles failed with code {gpf_result}')
936     Возвращает gpf_result
938 Возвращает sync_result
```

<a id="sym-2112822"></a>

## run_sync::clobber_filter

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 886 · function

```
run_sync::clobber_filter(clobber: SyncWorkload)
```

AST · строки 886–901

```
887 Записывает в clobber.sync_files значение dict(sorted(clobber.sync_files.items()))
889 Цикл — for depot_path, clobber_file in clobber.sync_files.items()
890   Если clobber_file.client_path is not None
891     Если self.clobber_engine and self.engine_dir
892       Если path_is_relative_to(self.engine_dir, clobber_file.client_path)
893         Записывает в clobber_file.clobber значение True
895     Если self.clobber_project and self.uproj_path
896       Если path_is_relative_to(self.uproj_path.parent, clobber_file.client_path)
897         Записывает в clobber_file.clobber значение True
898   Иначе
900     Вызывает logging.error(f'clobber_filter(): Missing client path for clobber file: {depot_path}')
901     Переходит к следующей итерации — continue
```

<a id="sym-2112823"></a>

## engine_sync_state_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 943 · function

```
pathlib.Path|None engine_sync_state_path(self)
```

AST · строки 943–947

```
944 Если self.engine_dir
945   Возвращает self.engine_dir.parent / self.STATE_FILE
946 Иначе
947   Возвращает None
```

<a id="sym-2112824"></a>

## project_sync_state_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 950 · function

```
pathlib.Path|None project_sync_state_path(self)
```

AST · строки 950–954

```
951 Если self.uproj_path
952   Возвращает self.uproj_path.parent / self.STATE_FILE
953 Иначе
954   Возвращает None
```

<a id="sym-2112825"></a>

## save_to_file

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 961 · function

```
save_to_file(self, path: pathlib.Path)
```

AST · строки 961–971

```
962 Записывает в data значение self._get_fields()
964 Защищённый блок — try
965   В контексте — with open(path, 'wt', encoding='utf-8') as f
966     Вызывает json.dump(data, f, indent=4)
967   Обработчик исключения — except Exception as exc
968     Вызывает logging.error(f'Unable to write sync state to {path}', exc_info=exc)
969     Завершает вызов без значения
971 Вызывает logging.debug(f'Sync state written to {path}: {data}')
```

<a id="sym-2112826"></a>

## _get_fields

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 973 · function

```
dict[str,Any] _get_fields(self)
```

AST · строки 973–977

```
974 Возвращает { 'changelist': self.changelist, 'sync_time': self.sync_time.isoformat(), }
```

<a id="sym-2112827"></a>

## load_from_file

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 980 · function

```
SbListenerHelper.SyncState|None load_from_file(cls, path: pathlib.Path)
```

AST · строки 980–991

```
981 Вызывает logging.debug(f'Reading SyncState from {path}')
982 Записывает в fields значение cls._read_fields_from_file(path)
983 Вызывает logging.debug(f'SyncState: {fields}')
985 Если not fields
986   Возвращает None
988 Возвращает SbListenerHelper.SyncState( changelist=int(fields['changelist']), sync_time=datetime.datetime.fromisoformat(fields['sync_time']) )
```

<a id="sym-2112828"></a>

## _read_fields_from_file

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 994 · function

```
dict[str,Any]|None _read_fields_from_file(cls, path: pathlib.Path)
```

AST · строки 994–1005

```
995 Если not path.exists()
996   Вызывает logging.debug(f'No sync state located at {path}')
997   Возвращает None
999 Защищённый блок — try
1000   В контексте — with open(path, 'r', encoding='utf-8') as f
1001     Обновляет state_json операцией : dict = с json.load(f)
1002     Возвращает state_json
1003   Обработчик исключения — except Exception as exc
1004     Вызывает logging.error(f'Unable to read sync state from {path}', exc_info=exc)
1005     Возвращает None
```

<a id="sym-2112829"></a>

## load_from_file

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 1012 · function

```
SbListenerHelper.EngineSyncState|None load_from_file(cls, path: pathlib.Path)
```

AST · строки 1012–1025

```
1013 Вызывает logging.debug(f'Reading EngineSyncState from {path}')
1014 Записывает в fields значение cls._read_fields_from_file(path)
1015 Вызывает logging.debug(f'EngineSyncState: {fields}')
1017 Если not fields
1018   Возвращает None
1020 Возвращает SbListenerHelper.EngineSyncState( changelist=int(fields['changelist']), sync_time=datetime.datetime.fromisoformat(fields['sync_time']), last_synced_project=(pathlib.Path(fields['last_synced_project']) if 'last_synced_project' in fields else None), )
```

<a id="sym-2112830"></a>

## _get_fields

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 1027 · function

```
dict[str,Any] _get_fields(self)
```

AST · строки 1027–1031

```
1028 Возвращает { **super()._get_fields(), 'last_synced_project': str(self.last_synced_project), }
```

<a id="sym-2112831"></a>

## read_engine_sync_state

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 1033 · function

```
EngineSyncState|None read_engine_sync_state(self)
```

AST · строки 1033–1037

```
1034 Если self.engine_sync_state_path
1035   Возвращает SbListenerHelper.EngineSyncState.load_from_file(self.engine_sync_state_path)
1036 Иначе
1037   Вызывает logging.warning(f'{self.STATE_FILE} not available for {self.engine_sync_state_path}')
```

<a id="sym-2112832"></a>

## read_project_sync_state

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 1039 · function

```
SyncState|None read_project_sync_state(self)
```

AST · строки 1039–1043

```
1040 Если self.project_sync_state_path
1041   Возвращает SbListenerHelper.SyncState.load_from_file(self.project_sync_state_path)
1042 Иначе
1043   Вызывает logging.warning(f'{self.STATE_FILE} not available for {self.project_sync_state_path}')
```

<a id="sym-2112833"></a>

## write_sync_state

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 1045 · function

```
write_sync_state(self)
```

AST · строки 1045–1054

```
1046 Записывает в sync_time значение datetime.datetime.now(datetime.timezone.utc)
1048 Если self.sync_engine_cl and self.engine_sync_state_path
1049   Записывает в engine_state значение SbListenerHelper.EngineSyncState(self.sync_engine_cl, sync_time, self.uproj_path)
1050   Вызывает engine_state.save_to_file(self.engine_sync_state_path)
1052 Если self.sync_project_cl and self.project_sync_state_path
1053   Записывает в project_state значение SbListenerHelper.SyncState(self.sync_project_cl, sync_time)
1054   Вызывает project_state.save_to_file(self.project_sync_state_path)
```

<a id="sym-2112834"></a>

## run_syncstatus

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 1056 · function

```
int run_syncstatus(self, options: argparse.Namespace)
```

AST · строки 1056–1189

```
1057 Вызывает self.check_p4_options(options)
1060 Записывает в specified_engine_dir значение options.engine_dir is not None
1062 Вложенное определение — def guess_have_cl(path: pathlib.Path, client: str | None = None) -> int | None:
1088 Записывает в result значение {}
1090 Если specified_engine_dir
1091   Операция — assert self.engine_dir
1092   Если eng_detected_ws := p4_utils.p4_get_var('P4CLIENT', self.engine_dir)
1093     Записывает в result['engine_detected_ws'] значение eng_detected_ws
1095   Если self.engine_state
1096     Записывает в self.sync_engine_cl значение self.engine_state.changelist
1097     Записывает в result['engine_cl'] значение self.engine_state.changelist
1098     Записывает в result['engine_sync_time'] значение self.engine_state.sync_time.isoformat()
1099   Иначе
1100     Записывает в guess_eng_cl значение guess_have_cl(self.engine_dir)
1101     Записывает в self.sync_engine_cl значение guess_eng_cl
1102     Записывает в result['engine_cl'] значение guess_eng_cl
1103     Записывает в result['engine_sync_time'] значение '(Unknown)'
1105 Если self.project_dir
1106   Если proj_detected_ws := p4_utils.p4_get_var('P4CLIENT', self.project_dir)
1107     Записывает в result['project_detected_ws'] значение proj_detected_ws
1109   Если self.project_state
1110     Записывает в self.sync_project_cl значение self.project_state.changelist
1111     Записывает в result['project_cl'] значение self.project_state.changelist
1112     Записывает в result['project_sync_time'] значение self.project_state.sync_time.isoformat()
1113   Иначе
1114     Записывает в guess_proj_cl значение guess_have_cl(self.project_dir, self.p4client_project)
1115     Записывает в self.sync_project_cl значение guess_proj_cl
1116     Записывает в result['project_cl'] значение guess_proj_cl
1117     Записывает в result['project_sync_time'] значение '(Unknown)'
1125 Защищённый блок — try
1126   Записывает в orig_cwd значение os.getcwd()
1127   Если self.p4client_project and self.p4client_project != self.p4client
1129     Записывает в engine_dirty значение False
1130     Записывает в project_dirty значение False
1132     Если specified_engine_dir
1133       Операция — assert self.engine_dir
1134       Вызывает os.chdir(self.engine_dir)
1135       Записывает в eng_workload, _ значение self._get_sync_workload(options, engine_dir=self.engine_dir, sync_engine_cl=self.sync_engine_cl, port=self.p4port, user=self.p4user, client=self.p4client)
1139       Если len(eng_workload.sync_files) > 0
1140         Записывает в engine_dirty значение True
1141         Вызывает logging.debug('Engine would sync:')
1142         Цикл — for idx, sync_file in enumerate(eng_workload.sync_files)
1143           Вызывает logging.debug(f'\t- {sync_file}')
1144           Если idx >= 100
1145             Вызывает logging.debug(f'\t...and {len(eng_workload.sync_files) - idx} more')
1146             Выходит из ближайшего цикла или switch — break
1148     Если self.project_dir
1149       Вызывает os.chdir(self.project_dir)
1150       Записывает в proj_workload, _ значение self._get_sync_workload(options, project_dir=self.project_dir, sync_project_cl=self.sync_project_cl, port=self.p4port, user=self.p4user, client=self.p4client_project)
1154       Если len(proj_workload.sync_files) > 0
1155         Записывает в project_dirty значение True
1156         Вызывает logging.debug('Project would sync:')
1157         Цикл — for idx, sync_file in enumerate(proj_workload.sync_files)
1158           Вызывает logging.debug(f'\t- {sync_file}')
1159           Если idx >= 100
1160             Вызывает logging.debug(f'\t...and {len(proj_workload.sync_files) - idx} more')
1161             Выходит из ближайшего цикла или switch — break
1163     Записывает в result['dirty'] значение engine_dirty or project_dirty
1164   Иначе
1165     Записывает в sync_workload, _ значение self._get_sync_workload(options, engine_dir=self.engine_dir, sync_engine_cl=self.sync_engine_cl, project_dir=self.project_dir, sync_project_cl=self.sync_project_cl, **self.p4kwargs)
1172     Если len(sync_workload.sync_files) > 0
1173       Записывает в result['dirty'] значение True
1174       Вызывает logging.debug('Would sync:')
1175       Цикл — for idx, sync_file in enumerate(sync_workload.sync_files)
1176         Вызывает logging.debug(f'\t- {sync_file}')
1177         Если idx >= 100
1178           Вызывает logging.debug(f'\t...and {len(sync_workload.sync_files) - idx} more')
1179           Выходит из ближайшего цикла или switch — break
1180     Иначе
1181       Записывает в result['dirty'] значение False
1183 finally
1184   Вызывает os.chdir(orig_cwd)
1186 Записывает в result['log'] значение self.log_string.getvalue()
1187 Вызывает json.dump(result, sys.stdout, indent=4)
1189 Возвращает 0
```

<a id="sym-2112835"></a>

## run_syncstatus::guess_have_cl

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 1062 · function

```
int|None run_syncstatus::guess_have_cl(path: pathlib.Path, client: str | None = None)
```

AST · строки 1062–1086

```
1063 Вызывает logging.debug(f'Falling back to `p4 cstat #have` for {path}')
1065 Если not path.is_dir()
1066   Возвращает None
1068 Записывает в p4kwargs значение {**self.p4kwargs}
1069 Если client
1070   Записывает в p4kwargs['client'] значение client
1072 Защищённый блок — try
1073   Записывает в orig_cwd значение os.getcwd()
1074   Вызывает os.chdir(path)
1075   Записывает в have_changes значение p4_utils.p4_get_decoded_records('cstat', [f'{path / "...#have"}'], **p4kwargs)
1077 finally
1078   Вызывает os.chdir(orig_cwd)
1080 Записывает в have_changes значение sorted(have_changes, key=lambda x: int(x.get('change', -1)), reverse=True)
1082 Если have_changes
1083   Если change := have_changes[0].get('change')
1084     Возвращает int(change)
1086 Возвращает None
```

<a id="sym-2112836"></a>

## get_buildver_info

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 1199 · function

```
BuildVerInfo get_buildver_info( self, engine_paths: list[str], project_paths: list[str], )
```

AST · строки 1199–1355

```
1204 Операция — '''
    Read `Build.version` from depot and return its info, depot contents,
    and an updated version of its contents which reflects the local build.
    '''
1208 Записывает в ret_info значение SbListenerHelper.BuildVerInfo()
1210 Если not self.engine_dir
1211   Возвращает ret_info
1213 Записывает в epicint_local_path значение os.path.join( self.engine_dir, 'Restricted', 'NotForLicensees', 'Build', 'EpicInternal.txt')
1216 Записывает в buildver_local_path значение os.path.join(self.engine_dir, 'Build', 'Build.version')
1219 Записывает в ret_info.local_path значение buildver_local_path
1221 Записывает в record значение p4_utils.p4_have([buildver_local_path], **self.p4kwargs)[0]
1222 Записывает в ret_info.have_rev значение int(record['haveRev']) if ( record['code'] == 'stat') else None
1225 Если not self.sync_engine_cl
1226   Возвращает ret_info
1228 Записывает в prints значение p4_utils.p4_print( [f'{path}@{self.sync_engine_cl}' for path in (epicint_local_path, buildver_local_path)], **self.p4kwargs)
1232 Записывает в epicint_print_result значение prints[0]
1233 Записывает в buildver_print_result значение prints[1]
1235 Записывает в ret_info.depot_text значение buildver_print_result.text
1236 Записывает в buildver_meta значение buildver_print_result.stat
1238 Если not buildver_print_result.is_valid
1239   Вызывает logging.error('Unable to p4_print() Build.version ' f'({buildver_meta})')
1242   Возвращает ret_info
1244 Записывает в ret_info.depot_path значение buildver_meta[b'depotFile'].decode()
1248 Обновляет lower_bound_cl операцией : Optional[int] = с None
1249 Записывает в eng_upper_bound_cl значение self.sync_engine_cl
1250 Записывает в proj_upper_bound_cl значение self.sync_project_cl
1252 Вложенное определение — def quick_narrow_lower_cl(paths: list[str], upper_cl: int,
1272 Записывает в lower_bound_cl значение quick_narrow_lower_cl(engine_paths, eng_upper_bound_cl, lower_bound_cl)
1276 Если (lower_bound_cl or 0) < (proj_upper_bound_cl or 0)
1277   Записывает в lower_bound_cl значение quick_narrow_lower_cl(project_paths, proj_upper_bound_cl, lower_bound_cl)
1282 Записывает в eng_range значение f'<={eng_upper_bound_cl}'
1283 Записывает в proj_range значение f'<={proj_upper_bound_cl}'
1285 Если lower_bound_cl
1286   Записывает в eng_range значение f'{lower_bound_cl},{eng_upper_bound_cl}'
1287   Записывает в proj_range значение f'{lower_bound_cl},{proj_upper_bound_cl}'
1289 Если lower_bound_cl and (lower_bound_cl >= eng_upper_bound_cl)
1290   Записывает в eng_code_cl значение eng_upper_bound_cl
1291 Иначе
1292   Записывает в eng_code_cl значение p4_utils.p4_latest_code_change( engine_paths, in_range=eng_range, **self.p4kwargs)
1295 Если proj_upper_bound_cl
1296   Если lower_bound_cl and (lower_bound_cl >= proj_upper_bound_cl)
1297     Записывает в proj_code_cl значение proj_upper_bound_cl
1298   Иначе
1299     Записывает в proj_code_cl значение p4_utils.p4_latest_code_change( project_paths, in_range=proj_range, **self.p4kwargs)
1301 Иначе
1302   Записывает в proj_code_cl значение None
1305 Записывает в ver_cl значение max(filter(None, [self.sync_engine_cl, self.sync_project_cl]))
1306 Записывает в ver_compatible_cl значение max(filter(None, [eng_code_cl, proj_code_cl]))
1309 Защищённый блок — try
1310   Обновляет build_ver операцией : dict[str, Union[int, str]] = с json.loads( ret_info.depot_text)
1312   Обработчик исключения — except json.JSONDecodeError
1313     Вызывает logging.error('Unable to parse depot Build.version JSON', exc_info=sys.exc_info())
1315     Возвращает ret_info
1317 Записывает в branch_name значение ret_info.depot_path.replace( '/Engine/Build/Build.version', '')
1319 Записывает в updates значение { 'Changelist': ver_cl, 'IsLicenseeVersion': 0 if epicint_print_result.is_valid else 1, 'BranchName': branch_name.replace('/', '+'), }
1325 Если self.ugs_versioning
1328   Записывает в no_depot_compat значение build_ver['CompatibleChangelist'] == 0
1329   Записывает в licensee_changed значение (build_ver['IsLicenseeVersion'] != updates['IsLicenseeVersion'])
1331 Иначе
1333   Записывает в no_depot_compat значение True
1335 Если no_depot_compat or licensee_changed
1336   Записывает в updates['CompatibleChangelist'] значение ver_compatible_cl
1338 Вызывает build_ver.update(updates)
1341 Записывает в existing_build_ver значение None
1342 Защищённый блок — try
1343   В контексте — with open(buildver_local_path, 'r', encoding='utf-8') as f
1344     Записывает в existing_build_ver значение json.load(f)
1345   Обработчик исключения — except Exception as exc
1346     Вызывает logging.warning('Exception reading local Build.version', exc_info=exc)
1349 Если build_ver == existing_build_ver
1350   Вызывает logging.info("get_buildver_info(): contents haven't changed")
1351 Иначе
1352   Вызывает logging.info(f"get_buildver_info(): {updates}")
1353   Записывает в ret_info.updated_text значение json.dumps(build_ver, indent=2)
1355 Возвращает ret_info
```

<a id="sym-2112837"></a>

## get_buildver_info::quick_narrow_lower_cl

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 1252 · function

```
Optional[int] get_buildver_info::quick_narrow_lower_cl(paths: list[str], upper_cl: int, in_lower_cl: Optional[int])
```

AST · строки 1252–1270

```
1254 Записывает в quick_lower значение upper_cl - 1_000
1255 Если in_lower_cl and in_lower_cl > quick_lower
1256   Записывает в quick_lower значение in_lower_cl
1257 Если upper_cl <= quick_lower
1258   Возвращает upper_cl
1259 Если quick_lower > 0
1260   Записывает в quick_range значение f'{quick_lower},{upper_cl}'
1261   Записывает в check_lower значение p4_utils.p4_latest_code_change( paths, in_range=quick_range, exts=['.cpp'], **self.p4kwargs)
1264   Если check_lower
1265     Если in_lower_cl
1266       Возвращает max(in_lower_cl, check_lower)
1267     Иначе
1268       Возвращает check_lower
1270 Возвращает in_lower_cl
```

<a id="sym-2112838"></a>

## on_sync_progress

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 1357 · function

```
on_sync_progress( self, completed_bytes: int, total_bytes: int, completed_files: int, total_files: int )
```

AST · строки 1357–1386

```
1364 Если total_bytes != 0
1365   Записывает в progress_pct значение completed_bytes / total_bytes
1366 Иначе
1367   Записывает в progress_pct значение completed_files / total_files
1368 Записывает в bytes_str значение (f'{friendly_bytes(completed_bytes)} / ' f'{friendly_bytes(total_bytes)}')
1370 Записывает в files_str значение f'{completed_files:,} / {total_files:,} files'
1371 Записывает в progress_str значение (f'Progress: {progress_pct:.2%} ' f'({bytes_str}; {files_str})')
1374 Если sys.stdout.isatty()
1376   Записывает в end значение '' if progress_pct != 1.0 else None
1377   Вызывает print(f'\r{" "*70}\r{progress_str}\r', end=end, flush=True)
1378 Иначе
1380   Записывает в MAX_PROGRESS_LINES значение 5000
1381   Записывает в progress_interval значение max(1, total_files // MAX_PROGRESS_LINES)
1382   Если ( (completed_files % progress_interval == 0) or (completed_files == total_files) )
1386     Вызывает logging.info(progress_str)
```

<a id="sym-2112839"></a>

## check_p4_options

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 1388 · function

```
check_p4_options(self, options: argparse.Namespace)
```

AST · строки 1388–1407

```
1389 Записывает в self.p4port значение options.p4port
1390 Записывает в self.p4user значение options.p4user
1391 Записывает в self.p4client значение options.p4client
1392 Записывает в self.p4client_project значение options.p4client_project
1394 Если self.p4port
1395   Записывает в self.p4kwargs['port'] значение self.p4port
1397 Если self.p4user
1398   Записывает в self.p4kwargs['user'] значение self.p4user
1400 Если self.p4client
1401   Записывает в self.p4kwargs['client'] значение self.p4client
1402   Записывает в self.p4clientspec значение p4_utils.p4_get_client(self.p4client, **self.p4kwargs) or {}
1404 Если p4login := p4_utils.p4_get_login(**self.p4kwargs)
1405   Вызывает logging.info(f'Perforce: Logged in as {p4login}')
1406 Иначе
1407   Вызывает self.parser.error('No valid Perforce session found. Make sure you are logged into Perforce.')
```

<a id="sym-2112840"></a>

## check_sync_options

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 1409 · function

```
check_sync_options(self, options: argparse.Namespace)
```

AST · строки 1409–1460

```
1410 Операция — '''
    Parse `sync` options, caching their values, and ensuring consistency
    between related options.
    '''
1414 Вызывает self.check_p4_options(options)
1416 Записывает в self.dry_run значение options.dry_run
1417 Записывает в self.clobber_engine значение options.clobber_engine
1418 Записывает в self.clobber_project значение options.clobber_project
1419 Записывает в self.ugs_versioning значение options.ugs_versioning
1420 Записывает в self.no_fast_sync значение options.no_fast_sync
1423 Записывает в self.use_ugs значение options.use_ugs
1424 Записывает в self.sync_pcbs значение options.use_pcbs
1425 Записывает в self.ugs_lib_dir значение options.ugs_lib_dir
1427 Если options.project is None
1428   Если options.project_cl is not None
1429     Вызывает self.parser.error('--project-cl requires --project')
1431 Если options.engine_cl is not None and options.engine_cl <= 0
1432   Вызывает self.parser.error(f'Invalid --engine-cl {options.engine_cl}')
1433 Иначе, если options.project_cl is not None and options.project_cl <= 0
1434   Вызывает self.parser.error(f'Invalid --project-cl {options.project_cl}')
1436 Записывает в self.sync_engine_cl значение options.engine_cl
1437 Записывает в self.sync_project_cl значение options.project_cl
1440 Записывает в self.generate_after_sync значение options.generate and not self.use_ugs
1442 Если self.sync_pcbs and not self.use_ugs
1443   Вызывает self.parser.error('`--use-pcbs` requires `--use-ugs`.')
1445 Если self.use_ugs and self.sync_engine_cl
1446   Вызывает self.parser.error('`--use-ugs` was specified along with ' '`--engine-cl`; these arguments are mutally ' 'exclusive and should not be used together.')
1450 Записывает в engine_dir_required значение ((self.sync_engine_cl is not None) or (self.generate_after_sync))
1453 Если engine_dir_required
1454   Если self.engine_dir is None
1455     Если self.sync_engine_cl is not None
1456       Вызывает self.parser.error('--engine-cl was specified, but unable ' 'to determine engine directory')
1458     Иначе, если self.generate_after_sync
1459       Вызывает self.parser.error('--generate was specified, but unable ' 'to determine engine directory')
```

<a id="sym-2112841"></a>

## find_engine_dir

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 1462 · function

```
Optional[pathlib.Path] find_engine_dir( self, options: argparse.Namespace )
```

AST · строки 1462–1481

```
1466 Если options.engine_dir
1467   Возвращает options.engine_dir
1470 Если self.uproj_path
1471   Записывает в iter_dir значение self.uproj_path.parent.parent
1472   Цикл с условием — while not iter_dir.samefile(iter_dir.anchor)
1473     Записывает в candidate значение iter_dir / 'Engine'
1474     Если candidate.is_dir()
1475       Вызывает logging.debug(f'Engine directory: {candidate}')
1476       Возвращает candidate
1477     Записывает в iter_dir значение iter_dir.parent
1480 Вызывает logging.debug('Engine directory not found')
1481 Возвращает None
```

<a id="sym-2112842"></a>

## generate_project_files

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 1483 · function

```
int generate_project_files(self)
```

AST · строки 1483–1512

```
1484 Операция — '''
    Invokes GenerateProjectFiles script, streams the output to INFO
    logging, and returns the exit code.
    '''
1488 Операция — assert self.engine_dir
1490 Если sys.platform.startswith('win')
1491   Записывает в gpf_script значение os.path.join(self.engine_dir, 'Build', 'BatchFiles', 'GenerateProjectFiles.bat')
1493 Иначе
1494   Записывает в gpf_script значение os.path.join(self.engine_dir, 'Build', 'BatchFiles', 'Linux', 'GenerateProjectFiles.sh')
1497 Записывает в args значение [gpf_script]
1498 Если self.uproj_path
1499   Вызывает args.append(str(self.uproj_path))
1501 Вызывает logging.debug(f'generate_project_files(): invoking subprocess: args={args}')
1503 Защищённый блок — try
1504   В контексте — with subprocess.Popen(args, stdout=subprocess.PIPE) as proc
1505     Цикл — for line in proc.stdout
1506       Вызывает logging.info(f'gpf> {line.decode().rstrip()}')
1508     Возвращает proc.wait()
1509   Обработчик исключения — except Exception as exc
1510     Вызывает logging.error('generate_project_files(): exception during Popen', exc_info=exc)
1512     Возвращает -1
```

<a id="sym-2112843"></a>

## main

Plugins/VirtualProduction/Switchboard/Source/Switchboard/sbl_helper.py, строка 1515 · function

```
int main()
```

AST · строки 1515–1522

```
1516 Записывает в p4_utils.meta_zprog значение SCRIPT_NAME
1517 Записывает в p4_utils.meta_zversion значение __version__
1519 Записывает в app значение SbListenerHelper()
1520 Записывает в result значение app.run()
1521 Вызывает logging.info(f'Finished with exit code {result}')
1522 Возвращает result
```

<a id="sym-2112844"></a>

## parse_arguments

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/__main__.py, строка 19 · function

```
parse_arguments()
```

AST · строки 19–26

```
20 Операция — ''' Parses command line arguments and returns the populated namespace 
    '''
22 Записывает в parser значение argparse.ArgumentParser()
23 Вызывает parser.add_argument('--script' , default='', help='Path to script that contains a SwichboardScriptBase subclass')
24 Вызывает parser.add_argument('--scriptargs', default='', help='String to pass to SwichboardScriptBase subclass as arguments')
25 Записывает в args, unknown значение parser.parse_known_args()
26 Возвращает args
```

<a id="sym-2112845"></a>

## launch

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/__main__.py, строка 29 · function

```
launch()
```

AST · строки 29–101

```
30 Операция — """
    Main for running standalone or in another application.
    """
33 Если sys.platform == 'win32'
35   Операция — import ctypes
36   Записывает в app_id значение u'epicgames.virtualproduction.switchboard.0.1'
37   Вызывает ctypes.windll.shell32.SetCurrentProcessExplicitAppUserModelID(app_id)
39 Записывает в app значение QtWidgets.QApplication(sys.argv)
42 Вызывает SETTINGS.init()
43 Вызывает CONFIG.init_with_file_path(SETTINGS.CONFIG)
46 Записывает в args значение parse_arguments()
49 Записывает в script_manager значение ScriptManager()
52 Если args.script
53   Защищённый блок — try
54     Вызывает script_manager.add_script_from_path(args.script, args.scriptargs)
55     Обработчик исключения — except Exception as e
56       Вызывает LOGGER.warning(f"Could not initialize '{args.script}': {e}")
59 Вызывает script_manager.on_preinit()
62 Записывает в main_window значение SwitchboardDialog(script_manager)
64 Если not main_window.window
65   Завершает вызов без значения
68 Вложенное определение — def sigint_handler(*args):
74 Вызывает signal.signal(signal.SIGINT, sigint_handler)
76 Вызывает main_window.window.show()
79 Вызывает LOGGER.info('----==== Switchboard ====----')
80 Вызывает LOGGER.info(f'Log file: {FILE_HANDLER.baseFilename}')
83 Вложенное определение — def except_hook(exc_type: type[BaseException], exc_value: BaseException, exc_traceback):
87 Записывает в sys.excepthook значение except_hook
91 Записывает в timer значение QtCore.QTimer()
92 Вызывает timer.start(200)
93 Вызывает timer.timeout.connect(lambda: None)
96 Записывает в appresult значение app.exec()
99 Вызывает script_manager.on_exit()
101 Вызывает sys.exit(appresult)
```

<a id="sym-2112846"></a>

## launch::sigint_handler

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/__main__.py, строка 68 · function

```
launch::sigint_handler(*args)
```

AST · строки 68–71

```
69 Вызывает LOGGER.info("Received SIGINT, exiting...")
70 Вызывает main_window.on_exit()
71 Вызывает app.quit()
```

<a id="sym-2112847"></a>

## launch::except_hook

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/__main__.py, строка 83 · function

```
launch::except_hook(exc_type: type[BaseException], exc_value: BaseException, exc_traceback)
```

AST · строки 83–85

```
84 Записывает в exc_info значение (exc_type, exc_value, exc_traceback)
85 Вызывает LOGGER.critical('Unhandled exception', exc_info=exc_info)
```

<a id="sym-2112848"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/add_config_dialog.py, строка 28 · function

```
__init__(self, addConfigDialog)
```

AST · строки 28–31

```
31 Вызывает self.load(addConfigDialog)
```

<a id="sym-2112849"></a>

## load

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/add_config_dialog.py, строка 33 · function

```
load(self, addConfigDialog)
```

AST · строки 33–45

```
34 Операция — ''' Reads the relevant fields from AddConfigDialog
    Args:
        addConfigDialog(AddConfigDialog): The dialog to load the data from
    '''
38 Записывает в self.config_path_str значение addConfigDialog.config_path_line_edit.text()
39 Записывает в self.engineDir значение addConfigDialog.engine_dir_line_edit.text()
40 Записывает в self.project значение addConfigDialog.uproject_line_edit.text()
41 Записывает в self.p4Engine значение addConfigDialog.p4_engine_path_line_edit.text()
42 Записывает в self.p4Project значение addConfigDialog.p4_project_path_line_edit.text()
43 Записывает в self.p4Workspace значение addConfigDialog.p4_workspace_line_edit.text()
44 Записывает в self.p4ProjectWorkspace значение addConfigDialog.p4_project_workspace_line_edit.text()
45 Записывает в self.p4Enabled значение addConfigDialog.p4_group.isChecked()
```

<a id="sym-2112850"></a>

## dump

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/add_config_dialog.py, строка 47 · function

```
dump(self, addConfigDialog)
```

AST · строки 47–69

```
48 Операция — ''' Writes the relevant fields from AddConfigDialog
    Args:
        addConfigDialog(AddConfigDialog): The dialog to load the data from
    '''
52 Записывает в lineEdits значение [ (self.config_path_str , addConfigDialog.config_path_line_edit ), (self.engineDir , addConfigDialog.engine_dir_line_edit ), (self.project , addConfigDialog.uproject_line_edit ), (self.p4Engine , addConfigDialog.p4_engine_path_line_edit ), (self.p4Project , addConfigDialog.p4_project_path_line_edit ), (self.p4Workspace , addConfigDialog.p4_workspace_line_edit ), (self.p4ProjectWorkspace, addConfigDialog.p4_project_workspace_line_edit), ]
63 Цикл — for prop, lineEdit in lineEdits
64   Если lineEdit.text() != prop
65     Вызывает lineEdit.setText(prop)
68 Если addConfigDialog.p4_group.isChecked() != self.p4Enabled
69   Вызывает addConfigDialog.p4_group.setChecked(self.p4Enabled)
```

<a id="sym-2112851"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/add_config_dialog.py, строка 72 · function

```
__init__(self, uproject_search_path, previous_engine_dir, parent)
```

AST · строки 72–182

```
73 Вызывает super().__init__(parent=parent, f=QtCore.Qt.WindowCloseButtonHint)
75 Записывает в self.config_path значение None
76 Записывает в self.uproject значение ''
77 Записывает в self.engine_dir значение None
79 Вызывает self.setWindowTitle("Add new Switchboard Configuration")
81 Записывает в self.form_layout значение QtWidgets.QFormLayout()
85 Записывает в self.config_path_line_edit значение QtWidgets.QLineEdit()
86 Вызывает self.config_path_line_edit.setValidator(config.ConfigPathValidator())
87 Вызывает self.config_path_line_edit.textChanged.connect(self.update_button_box)
88 Записывает в self.config_path_browse_button значение QtWidgets.QPushButton("Browse")
89 Вызывает self.config_path_browse_button.clicked.connect( self.on_browse_config_path)
92 Записывает в config_path_layout значение QtWidgets.QHBoxLayout()
93 Вызывает config_path_layout.addWidget(self.config_path_line_edit)
94 Вызывает config_path_layout.addWidget(self.config_path_browse_button)
95 Вызывает self.form_layout.addRow("Config Path", config_path_layout)
99 Записывает в self.uproject_line_edit значение QtWidgets.QLineEdit()
100 Вызывает self.uproject_line_edit.textChanged.connect(self.on_uproject_changed)
101 Записывает в self.uproject_browse_button значение QtWidgets.QPushButton("Browse")
102 Вызывает self.uproject_browse_button.clicked.connect(lambda: self.on_browse_uproject_path(uproject_search_path))
104 Записывает в uproject_layout значение QtWidgets.QHBoxLayout()
105 Вызывает uproject_layout.addWidget(self.uproject_line_edit)
106 Вызывает uproject_layout.addWidget(self.uproject_browse_button)
107 Вызывает self.form_layout.addRow("uProject", uproject_layout)
111 Записывает в self.engine_dir_line_edit значение QtWidgets.QLineEdit()
112 Если os.path.exists(previous_engine_dir)
113   Записывает в normalized_previous_engine_dir значение os.path.normpath(str(Path(previous_engine_dir)))
114   Вызывает self.engine_dir_line_edit.setText(normalized_previous_engine_dir)
115   Записывает в self.engine_dir значение normalized_previous_engine_dir
116 Вызывает self.engine_dir_line_edit.textChanged.connect(self.on_engine_dir_changed)
117 Записывает в self.engine_dir_browse_button значение QtWidgets.QPushButton("Browse")
118 Вызывает self.engine_dir_browse_button.clicked.connect(self.on_browse_engine_dir)
120 Записывает в engine_dir_layout значение QtWidgets.QHBoxLayout()
121 Вызывает engine_dir_layout.addWidget(self.engine_dir_line_edit)
122 Вызывает engine_dir_layout.addWidget(self.engine_dir_browse_button)
123 Вызывает self.form_layout.addRow("Engine Dir", engine_dir_layout)
125 Записывает в layout значение QtWidgets.QVBoxLayout()
126 Вызывает layout.insertLayout(0, self.form_layout)
133 Записывает в self.p4_group значение QtWidgets.QGroupBox("Perforce")
134 Вызывает self.p4_group.setCheckable(True)
135 Вызывает self.p4_group.setChecked(bool(config.CONFIG.P4_ENABLED.get_value()))
136 Вызывает self.p4_group.toggled.connect(self.on_p4_toggled)
139 Записывает в self.p4_project_path_line_edit значение QtWidgets.QLineEdit( config.CONFIG.P4_PROJECT_PATH.get_value())
143 Записывает в self.p4_engine_path_line_edit значение QtWidgets.QLineEdit( config.CONFIG.P4_ENGINE_PATH.get_value())
147 Записывает в self.p4_workspace_line_edit значение QtWidgets.QLineEdit( config.CONFIG.SOURCE_CONTROL_WORKSPACE.get_value())
150 Записывает в self.p4_project_workspace_line_edit значение QtWidgets.QLineEdit( config.CONFIG.PROJECT_WORKSPACE.get_value())
153 Записывает в p4_layout значение QtWidgets.QFormLayout()
154 Вызывает p4_layout.addRow("P4 Project Path", self.p4_project_path_line_edit)
155 Вызывает p4_layout.addRow("P4 Engine Path", self.p4_engine_path_line_edit)
156 Вызывает p4_layout.addRow("Workspace", self.p4_workspace_line_edit)
157 Вызывает p4_layout.addRow("Project Workspace Override", self.p4_project_workspace_line_edit)
158 Вызывает self.p4_group.setLayout(p4_layout)
159 Вызывает layout.addWidget(self.p4_group)
161 Записывает в self.button_box значение QtWidgets.QDialogButtonBox(QtWidgets.QDialogButtonBox.Ok | QtWidgets.QDialogButtonBox.Cancel)
162 Вызывает self.button_box.button(QtWidgets.QDialogButtonBox.Ok).setEnabled(False)
163 Вызывает self.button_box.accepted.connect(self.accept)
164 Вызывает self.button_box.rejected.connect(self.reject)
166 Записывает в self.btnDetect значение QtWidgets.QPushButton("Detect")
167 Вызывает self.btnDetect.clicked.connect(self.on_btnDetect_clicked)
168 Вызывает self.button_box.addButton(self.btnDetect, QtWidgets.QDialogButtonBox.ActionRole)
170 Вызывает layout.addWidget(self.button_box)
172 Вызывает self.setLayout(layout)
173 Вызывает self.setMinimumWidth(450)
176 Вызывает self.signal_populate_best_p4_guess_with_progressbar.connect(self.on_populate_best_p4_guess_with_progressbar_done)
179 Вызывает self.populate_best_project_guess(overrideIfFound=False)
180 Вызывает self.populate_best_config_path(overrideIfFound=False)
181 Если self.p4_group.isChecked()
182   Вызывает self.populate_best_p4_guess_with_progressbar(overrideIfFound=False)
```

<a id="sym-2112852"></a>

## accept

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/add_config_dialog.py, строка 184 · function

```
accept(self)
```

AST · строки 184–215

```
185 Операция — '''
    Override to ensure that the config_path property is a valid, usable
    file path when the dialog is accepted.

    The validator for the config path line edit should ensure that the file
    path is valid by this point, but just in case it's not somehow, some error messages are offered about how to fix it, in which cases the dialog is *not* dismissed. '''
194 Записывает в uproject_path_str значение self.uproject_line_edit.text().strip()
195 Записывает в config_path_str значение self.config_path_line_edit.text().strip()
197 Если not uproject_path_str
198   Записывает в warning_msg значение QtWidgets.QMessageBox(self)
199   Записывает в msg_result значение warning_msg.warning(self, 'Continue without uproject?', 'Are you sure you want to continue without specifying a .uproject?', QtWidgets.QMessageBox.Yes | QtWidgets.QMessageBox.No, QtWidgets.QMessageBox.No)
203   Если msg_result != QtWidgets.QMessageBox.Yes
204     Завершает вызов без значения
206 Защищённый блок — try
207   Записывает в config_path значение config.CONFIG_MGR.get_absolute_config_path(config_path_str)
208   Обработчик исключения — except Exception as e
209     Записывает в error_msg значение QtWidgets.QErrorMessage(self)
210     Вызывает error_msg.showMessage(str(e))
211     Завершает вызов без значения
213 Записывает в self.config_path значение config_path
215 Вызывает super().accept()
```

<a id="sym-2112853"></a>

## on_btnDetect_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/add_config_dialog.py, строка 217 · function

```
on_btnDetect_clicked(self)
```

AST · строки 217–224

```
218 Операция — ''' The user has decided to override the current selections with auto-detected settings.
    '''
220 Вызывает self.populate_best_project_guess(overrideIfFound=True)
221 Вызывает self.populate_best_config_path(overrideIfFound=False)
223 Если self.p4_group.isChecked()
224   Вызывает self.populate_best_p4_guess_with_progressbar(overrideIfFound=True)
```

<a id="sym-2112854"></a>

## on_populate_best_p4_guess_with_progressbar_done

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/add_config_dialog.py, строка 230 · function

```
on_populate_best_p4_guess_with_progressbar_done(self, diagState, progressDiag)
```

AST · строки 230–240

```
231 Операция — ''' Updates the dialog fields based on the results of _populate_best_p4_guess
    Args:
        diagState(AddConfigDialogState): The new state for the dialog
        progressDiag(QtWidgets.QProgressDialog): Progress bar to close
    '''
237 Вызывает diagState.dump(self)
240 Вызывает progressDiag.close()
```

<a id="sym-2112855"></a>

## populate_best_p4_guess_with_progressbar

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/add_config_dialog.py, строка 243 · function

```
populate_best_p4_guess_with_progressbar(self, overrideIfFound)
```

AST · строки 243–268

```
244 Операция — ''' Wrapper to populate_best_p4_guess that includes a progress bar

    Args:
        overrideIfFound(bool): See populate_best_p4_guess.
    '''
251 Записывает в progressDiag значение QtWidgets.QProgressDialog('Querying Perforce...','Cancel', 0, 0, parent=self)
252 Вызывает progressDiag.setModal(True)
253 Вызывает progressDiag.setMinimumDuration(1000)
254 Вызывает progressDiag.setCancelButton(None)
255 Вызывает progressDiag.setWindowFlag(QtCore.Qt.FramelessWindowHint)
256 Вызывает progressDiag.setRange(0,0)
257 Вызывает progressDiag.setValue(0)
259 Записывает в diagState значение self.AddConfigDialogState(self)
261 Вложенное определение — def populate_p4_threadfn():
268 Вызывает threading.Thread(target=populate_p4_threadfn, args=()).start()
```

<a id="sym-2112856"></a>

## populate_best_p4_guess_with_progressbar::populate_p4_threadfn

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/add_config_dialog.py, строка 261 · function

```
populate_best_p4_guess_with_progressbar::populate_p4_threadfn()
```

AST · строки 261–265

```
262 Защищённый блок — try
263   Вызывает self._populate_best_p4_guess(diagState, overrideIfFound=overrideIfFound)
264 finally
265   Вызывает self.signal_populate_best_p4_guess_with_progressbar.emit(diagState, progressDiag)
```

<a id="sym-2112857"></a>

## _populate_best_p4_guess

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/add_config_dialog.py, строка 271 · function

```
_populate_best_p4_guess(self, diagState, overrideIfFound=False)
```

AST · строки 271–332

```
272 Операция — ''' Auto-fill the p4 fields by modifiying the given diagStatus with the new values.
    This function can be called from a worker thread.

    Args:
        diagState(AddConfigDialogState): Status of the dialog.
        overrideIfFound(bool): If true, will overwrite the exising p4 paths
    '''
281 Записывает в bUpdateEngine значение diagState.engineDir and ((not diagState.p4Engine) or overrideIfFound)
282 Записывает в bUpdateProject значение diagState.project and ((not diagState.p4Project) or overrideIfFound)
284 Если (not bUpdateEngine) and (not bUpdateProject)
285   Завершает вызов без значения
295 Защищённый блок — try
296   Записывает в hostname значение socket.gethostname().lower()
297   Записывает в workspaces значение P4.run(cmd='clients', args=['--me'])
300   Записывает в workspaces значение [ws for ws in workspaces if P4.valueForMarshalledKey(ws,'Host').lower() == hostname or not P4.valueForMarshalledKey(ws,'Host') ]
305   Обработчик исключения — except Exception as e
306     Вызывает LOGGER.warning(f'Could not query p4: {repr(e)}')
307     Завершает вызов без значения
309 Записывает в client значение diagState.p4Workspace
312 Если bUpdateEngine
313   Защищённый блок — try
314     Записывает в enginedir значение diagState.engineDir
315     Записывает в client,p4path значение P4.p4_from_localpath(localpath=enginedir, workspaces=workspaces, preferredClient=client)
317     Записывает в diagState.p4Workspace значение client
318     Записывает в diagState.p4Engine значение p4path
319     Обработчик исключения — except Exception as e
320       Вызывает LOGGER.warning(f"Could not auto-fill Engine p4 settings: {repr(e)}")
323 Если bUpdateProject
324   Защищённый блок — try
325     Записывает в projectpath значение diagState.project
326     Записывает в projectdir значение str(pathlib.PurePath(projectpath).parent)
327     Записывает в client,p4path значение P4.p4_from_localpath(localpath=projectdir, workspaces=workspaces, preferredClient=client)
329     Записывает в diagState.p4Workspace значение client
330     Записывает в diagState.p4Project значение p4path
331     Обработчик исключения — except Exception as e
332       Вызывает LOGGER.warning(f"Could not auto-fill project p4 settings: {repr(e)}")
```

<a id="sym-2112858"></a>

## on_p4_toggled

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/add_config_dialog.py, строка 335 · function

```
on_p4_toggled(self, checked)
```

AST · строки 335–344

```
336 Операция — ''' Called when the Perforce group is checked or unchecked
    If checked is true, it will try to auto-fill the p4 fields.
    '''
341 Если not checked
342   Завершает вызов без значения
344 Вызывает self.populate_best_p4_guess_with_progressbar(overrideIfFound=False)
```

<a id="sym-2112859"></a>

## find_upstream_path_with_name

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/add_config_dialog.py, строка 346 · function

```
find_upstream_path_with_name(self, path, name, includeSiblings=False)
```

AST · строки 346–374

```
347 Операция — ''' Goes up the folder chain until it finds the desired name, optionally considering sibling folders

    Args:
        path(str or pathlib.Path): The upstream path
        name(str): The directory name we're looking upstream for includeSiblings(bool): Whether or not to look at sibling folders for the name. Returns: str: The full path to the found upstream folder of the given name. '''
358 Записывает в path значение pathlib.PurePath(path)
361 Если path.name == name
362   Возвращает str(path)
365 Если includeSiblings
366   Если name in next(os.walk(path.parent))[1]
367     Возвращает str(path.parent/name)
370 Если path == path.parent
371   Выбрасывает исключение — raise FileNotFoundError(f'Could not find {name} in path')
374 Возвращает self.find_upstream_path_with_name(path.parent, name, includeSiblings)
```

<a id="sym-2112860"></a>

## populate_best_config_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/add_config_dialog.py, строка 376 · function

```
populate_best_config_path(self, overrideIfFound=False)
```

AST · строки 376–387

```
377 Операция — ''' Populates the config path with a best guess based on the project name

    Args:
        overrideIfFound(bool): If true, will overwrite existing field if found.
    '''
382 Записывает в projectpath значение self.uproject_line_edit.text()
383 Записывает в config_path_str значение self.config_path_line_edit.text().strip()
385 Если projectpath and (overrideIfFound or not config_path_str)
386   Вызывает self.config_path_line_edit.setText( pathlib.PurePath(projectpath).stem)
```

<a id="sym-2112861"></a>

## populate_best_project_guess

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/add_config_dialog.py, строка 389 · function

```
populate_best_project_guess(self, overrideIfFound=False)
```

AST · строки 389–446

```
390 Операция — ''' Populates the editor and project with a best guess based on the running processes

    Args:
        overrideIfFound(bool): If true, will overwrite existing fields if found.
    '''
396 Записывает в existingEngineDir значение self.engine_dir_line_edit.text()
397 Записывает в existingProject значение self.uproject_line_edit.text()
400 Записывает в bUpdateEngine значение overrideIfFound or not existingEngineDir
403 Записывает в bUpdateProject значение overrideIfFound or not existingProject
406 Если not (bUpdateEngine or bUpdateProject)
407   Завершает вызов без значения
410 Записывает в editors,projects значение self.detect_running_projects()
412 Записывает в editorfolder значение ''
413 Записывает в projectpath значение ''
415 Записывает в sbfolder значение ''
416 Защищённый блок — try
417   Записывает в sbpath значение os.path.abspath(__file__)
418   Записывает в sbfolder значение self.find_upstream_path_with_name(sbpath, "Engine")
419   Обработчик исключения — except FileNotFoundError
420     Операция — pass
423 Цикл — for idx, editor in enumerate(editors)
424   Защищённый блок — try
425     Записывает в editorfolder значение self.find_upstream_path_with_name(editor, "Engine")
426     Обработчик исключения — except FileNotFoundError
427       Переходит к следующей итерации — continue
429   Если sbfolder == '' or editorfolder == sbfolder
430     Записывает в projectpath значение projects[idx]
433   Если editorfolder and projectpath
434     Выходит из ближайшего цикла или switch — break
437 Если not editorfolder and sbfolder
438   Записывает в editorfolder значение sbfolder
442 Если bUpdateEngine and editorfolder
443   Вызывает self.engine_dir_line_edit.setText(str(Path(editorfolder)))
445 Если bUpdateProject and projectpath
446   Вызывает self.uproject_line_edit.setText(str(Path(projectpath)))
```

<a id="sym-2112862"></a>

## detect_running_projects

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/add_config_dialog.py, строка 448 · function

```
detect_running_projects(self)
```

AST · строки 448–510

```
449 Операция — ''' Detects a running UnrealEngine editor and its project

    Returns:
        list,list: Detected editors,projects local paths.
    '''
455 Записывает в editors значение []
456 Записывает в projects значение []
460 Записывает в UEnames значение ['UE4Editor', 'UnrealEditor']
462 Если sys.platform.startswith('win')
463   Цикл — for UEname in UEnames: # Windows UE Editors will have .exe extension
465     Обновляет UEname операцией += с '.exe'
467     Записывает в cmd значение ['powershell', '-Command', f'Get-WmiObject Win32_Process -Filter "Name=\'{UEname}\'" | Select-Object -ExpandProperty CommandLine']
469     Защищённый блок — try
470       Записывает в commandlines значение subprocess.check_output( cmd, startupinfo=sb_utils.get_hidden_sp_startupinfo() ).decode().splitlines()
473       Обработчик исключения — except Exception as exc
474         Вызывает LOGGER.error('Exception polling Unreal processes', exc_info=exc)
476         Переходит к следующей итерации — continue
478     Цикл — for line in commandlines
479       Если UEname.lower() not in line.lower()
480         Переходит к следующей итерации — continue
483       Защищённый блок — try: # Replacing \ with / will alter command line arguments in general, but is expected to be ok # because we only look at the first two arguments and only interpret them as potential paths. # This was done to work around shlex mis-parsing back-slashes on paths without double quotes.
487         Записывает в argv значение shlex.split(line.replace('\\','/'))
488         Обработчик исключения — except ValueError
489           Переходит к следующей итерации — continue
492       Если len(argv) < 2
493         Переходит к следующей итерации — continue
495       Записывает в editorpath значение str(Path(argv[0]))
496       Записывает в projectpath значение str(Path(argv[1]))
498       Если editorpath.lower().endswith(UEname.lower()) and os.path.exists(editorpath)
499         Вызывает editors.append(editorpath)
500       Иначе
501         Вызывает editors.append('')
503       Если projectpath.lower().endswith('.uproject') and os.path.exists(projectpath)
504         Вызывает projects.append(projectpath)
505       Иначе
507         Записывает в found_project значение self._find_project_by_name(editorpath, projectpath)
508         Вызывает projects.append(found_project if found_project else '')
510 Возвращает editors,projects
```

<a id="sym-2112863"></a>

## _find_project_by_name

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/add_config_dialog.py, строка 512 · function

```
_find_project_by_name(self, editorpath, project_name)
```

AST · строки 512–559

```
513 Операция — ''' Finds the .uproject path by name using *.uprojectdirs files in the given editor's root folder. '''
515 Защищённый блок — try: # Look for .uprojectdirs files in tne Engine/'s parent folder.
517   Записывает в current_path значение editorpath
518   Цикл с условием — while current_path and current_path != os.path.dirname(current_path)
519     Записывает в current_path значение os.path.dirname(current_path)
520     Если os.path.basename(current_path).lower() == 'engine'
521       Записывает в engine_parent значение os.path.dirname(current_path)
522       Выходит из ближайшего цикла или switch — break
523   else
524     Возвращает None
526   Операция — import glob
527   Записывает в uprojectdirs_files значение glob.glob(os.path.join(engine_parent, '*.uprojectdirs'))
531   Записывает в search_paths значение []
532   Цикл — for uprojectdirs_file in uprojectdirs_files
533     Защищённый блок — try
534       В контексте — with open(uprojectdirs_file, 'r') as f
535         Цикл — for line in f
536           Записывает в line значение line.strip()
537           Если line and not line.startswith(';') and not line.startswith('#')
538             Вызывает search_paths.append(line)
539       Обработчик исключения — except
540         Переходит к следующей итерации — continue
544   Цикл — for search_path in search_paths
545     Записывает в full_search_path значение os.path.join(engine_parent, search_path)
546     Если os.path.isdir(full_search_path)
548       Записывает в project_file значение os.path.join(full_search_path, f"{project_name}.uproject")
549       Если os.path.exists(project_file)
550         Возвращает os.path.normpath(project_file)
553       Записывает в subdir_project значение os.path.join(full_search_path, project_name, f"{project_name}.uproject")
554       Если os.path.exists(subdir_project)
555         Возвращает os.path.normpath(subdir_project)
557   Возвращает None
558   Обработчик исключения — except
559     Возвращает None
```

<a id="sym-2112864"></a>

## p4_settings

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/add_config_dialog.py, строка 561 · function

```
p4_settings(self)
```

AST · строки 561–568

```
562 Записывает в settings значение {}
563 Записывает в settings['p4_enabled'] значение self.p4_group.isChecked()
564 Записывает в settings['source_control_workspace'] значение self.p4_workspace_line_edit.text() if self.p4_group.isChecked() else None
565 Записывает в settings['project_workspace'] значение self.p4_project_workspace_line_edit.text() if self.p4_group.isChecked() else None
566 Записывает в settings['p4_sync_path'] значение self.p4_project_path_line_edit.text() if self.p4_group.isChecked() else None
567 Записывает в settings['p4_engine_path'] значение self.p4_engine_path_line_edit.text() if self.p4_group.isChecked() else None
568 Возвращает settings
```

<a id="sym-2112865"></a>

## on_uproject_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/add_config_dialog.py, строка 570 · function

```
on_uproject_changed(self, text)
```

AST · строки 570–585

```
571 Записывает в self.uproject значение os.path.normpath(text)
574 Если not self.config_path_line_edit.text().strip() and self.uproject.lower().endswith('.uproject')
575   Вызывает self.config_path_line_edit.setText(pathlib.PurePath(self.uproject).stem)
578 Если not self.engine_dir_line_edit.text()
579   Защищённый блок — try: # Try going up the path until you find Engine in a sibling folder. This will work for custom build p4 setups.
581     Вызывает self.engine_dir_line_edit.setText(str(Path(self.find_upstream_path_with_name(self.uproject, 'Engine', includeSiblings=True))))
582     Обработчик исключения — except FileNotFoundError
583       Операция — pass
585 Вызывает self.update_button_box()
```

<a id="sym-2112866"></a>

## on_browse_config_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/add_config_dialog.py, строка 587 · function

```
on_browse_config_path(self)
```

AST · строки 587–603

```
588 Записывает в config_path_str, _ значение QtWidgets.QFileDialog.getSaveFileName(self, 'Select config file', str(config.CONFIG_MGR.config_dir), f'Config files (*{config.CONFIG_SUFFIX})')
592 Если not config_path_str
593   Завершает вызов без значения
597 Защищённый блок — try
598   Записывает в config_path_str значение str( config.CONFIG_MGR.get_relative_config_path(config_path_str))
600   Обработчик исключения — except Exception as e
601     Записывает в config_path_str значение str(config.CONFIG_MGR.get_absolute_config_path(config_path_str))
603 Вызывает self.config_path_line_edit.setText(config_path_str)
```

<a id="sym-2112867"></a>

## on_browse_uproject_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/add_config_dialog.py, строка 605 · function

```
on_browse_uproject_path(self, uproject_search_path)
```

AST · строки 605–614

```
607 Записывает в new_file, _ значение QtWidgets.QFileDialog.getOpenFileName(self, "Select uProject file", self.engine_dir, "uProject (*.uproject)")
609 Если not new_file
610   Завершает вызов без значения
612 Записывает в self.uproject значение new_file
613 Записывает в self.uproject значение os.path.normpath(self.uproject)
614 Вызывает self.uproject_line_edit.setText(self.uproject)
```

<a id="sym-2112868"></a>

## on_engine_dir_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/add_config_dialog.py, строка 616 · function

```
on_engine_dir_changed(self, text)
```

AST · строки 616–618

```
617 Записывает в self.engine_dir значение os.path.normpath(text)
618 Вызывает self.update_button_box()
```

<a id="sym-2112869"></a>

## on_browse_engine_dir

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/add_config_dialog.py, строка 620 · function

```
on_browse_engine_dir(self)
```

AST · строки 620–627

```
621 Записывает в new_dir значение QtWidgets.QFileDialog.getExistingDirectory(self, "Select UE 'Engine' directory")
623 Если not new_dir
624   Завершает вызов без значения
626 Записывает в self.engine_dir значение os.path.normpath(str(Path(new_dir)))
627 Вызывает self.engine_dir_line_edit.setText(self.engine_dir)
```

<a id="sym-2112870"></a>

## update_button_box

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/add_config_dialog.py, строка 629 · function

```
update_button_box(self)
```

AST · строки 629–634

```
630 Вызывает self.button_box.button(QtWidgets.QDialogButtonBox.Ok).setEnabled(False)
631 Если (self.config_path_line_edit.hasAcceptableInput() and ((not self.uproject) or os.path.exists(self.uproject)) and self.engine_dir and os.path.exists(self.engine_dir))
634   Вызывает self.button_box.button(QtWidgets.QDialogButtonBox.Ok).setEnabled(True)
```

<a id="sym-2112871"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 47 · function

```
__init__( self, config_dir: pathlib.Path | None = None )
```

AST · строки 47–54

```
51 Вызывает LOGGER.debug('Initializing ConfigManager')
53 Записывает в self.config_dir значение config_dir or self._determine_config_dir()
54 Вызывает LOGGER.debug(f'Config dir set to {self.config_dir}')
```

<a id="sym-2112872"></a>

## _fmt_env_var

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 57 · function

```
str _fmt_env_var(cls, var)
```

AST · строки 57–58

```
58 Возвращает f'%{var}%' if sys.platform.startswith('win') else f'${var}'
```

<a id="sym-2112873"></a>

## _config_dir_valid

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 60 · function

```
bool _config_dir_valid(self, check_dir: pathlib.Path)
```

AST · строки 60–62

```
61 Вызывает check_dir.mkdir(parents=True, exist_ok=True)
62 Возвращает check_dir.is_dir()
```

<a id="sym-2112874"></a>

## _determine_config_dir

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 64 · function

```
pathlib.Path _determine_config_dir(self)
```

AST · строки 64–82

```
65 Записывает в sb_buildver значение ugs_utils.get_sb_buildver()
66 Если sb_branch := sb_buildver.get('BranchName')
67   Записывает в sb_branch значение str(sb_branch).strip('+').replace('+', '_').upper()
68   Записывает в stream_env_var значение f'{self.CONFIG_ENV_VAR}_{sb_branch}'
70   Вызывает LOGGER.debug(f'Looking for config dir override: {self._fmt_env_var(stream_env_var)}')
71   Если stream_dir := os.environ.get(stream_env_var)
72     Записывает в stream_dir значение pathlib.Path(stream_dir)
73     Если self._config_dir_valid(stream_dir)
74       Возвращает stream_dir
76 Вызывает LOGGER.debug(f'Looking for config dir override: {self._fmt_env_var(self.CONFIG_ENV_VAR)}')
77 Если override_dir := os.environ.get(self.CONFIG_ENV_VAR)
78   Записывает в override_dir значение pathlib.Path(override_dir)
79   Если self._config_dir_valid(override_dir)
80     Возвращает override_dir
82 Возвращает self.DEFAULT_CONFIG_DIR
```

<a id="sym-2112875"></a>

## user_settings_file_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 85 · function

```
pathlib.Path user_settings_file_path(self)
```

AST · строки 85–88

```
86 Операция — '''Path to the "global" settings, including the last loaded config.'''
88 Возвращает self.DEFAULT_CONFIG_DIR.joinpath(self.USER_SETTINGS_FILE_NAME)
```

<a id="sym-2112876"></a>

## user_settings_backup_file_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 91 · function

```
pathlib.Path user_settings_backup_file_path(self)
```

AST · строки 91–94

```
92 Операция — '''Path at which a backup is automatically created if we're unable to load.'''
94 Возвращает self.DEFAULT_CONFIG_DIR.joinpath(self.USER_SETTINGS_BACKUP_FILE_NAME)
```

<a id="sym-2112877"></a>

## list_config_paths

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 96 · function

```
list[pathlib.Path] list_config_paths(self)
```

AST · строки 96–110

```
97 Операция — '''
    Returns a list of absolute paths to all config files in the configs dir.
    '''
100 Вызывает self.config_dir.mkdir(parents=True, exist_ok=True)
104 Записывает в config_paths значение [ path for path in self.config_dir.rglob(f'*{CONFIG_SUFFIX}') if (path != self.user_settings_file_path and path != self.user_settings_backup_file_path) ]
110 Возвращает config_paths
```

<a id="sym-2112878"></a>

## get_absolute_config_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 112 · function

```
pathlib.Path get_absolute_config_path( self, config_path: Union[str, pathlib.Path] )
```

AST · строки 112–147

```
116 Операция — '''
    Returns the given string or path object as an absolute config path.

    The string/path is validated to ensure that:
    - It is not empty, or all whitespace
    - It ends with the config path suffix
    - It is not the same path as the user settings file path
    '''
124 Если isinstance(config_path, str)
125   Записывает в config_path значение config_path.strip()
126   Если not config_path
127     Выбрасывает исключение — raise ConfigPathEmptyError('Config path cannot be empty')
129   Записывает в config_path значение pathlib.Path(config_path)
134 Если not config_path.name.endswith(CONFIG_SUFFIX)
135   Записывает в config_path значение config_path.with_name( f'{config_path.name}{CONFIG_SUFFIX}')
138 Если not config_path.is_absolute()
140   Записывает в config_path значение self.config_dir.joinpath(config_path)
142 Если config_path.resolve() == self.user_settings_file_path
143   Выбрасывает исключение — raise ConfigPathIsUserSettingsError( 'Config path cannot be the same as the user settings file ' f'path "{self.user_settings_file_path}"')
147 Возвращает config_path
```

<a id="sym-2112879"></a>

## get_relative_config_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 149 · function

```
pathlib.Path get_relative_config_path( self, config_path: Union[str, pathlib.Path] )
```

AST · строки 149–162

```
153 Операция — '''
    Returns the given string or path object as a config path relative to the
    root configs path.

    An absolute path is generated first to perform all of the same validation
    as get_absolute_config_path() before the relative path is computed and
    returned.
    '''
161 Записывает в config_path значение self.get_absolute_config_path(config_path)
162 Возвращает config_path.relative_to(self.config_dir)
```

<a id="sym-2112880"></a>

## map_name_is_valid

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 168 · function

```
bool map_name_is_valid(map_name: str)
```

AST · строки 168–176

```
169 Операция — """
    Check if map is specified
    """
172 Возвращает (map_name != '' and map_name is not None and map_name != DEFAULT_MAP_TEXT and map_name != 'Default level' and map_name != 'None')
```

<a id="sym-2112881"></a>

## get_game_launch_level_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 179 · function

```
str get_game_launch_level_path()
```

AST · строки 179–208

```
180 Записывает в level значение CONFIG.CURRENT_LEVEL
183 Если not map_name_is_valid(level)
184   Записывает в level значение ''
187   Записывает в engine_ini значение os.path.join(pathlib.Path(CONFIG.UPROJECT_PATH.get_value()).parent, 'Config', 'DefaultEngine.ini')
188   Если not os.path.exists(engine_ini)
189     Вызывает LOGGER.warning("DefaultEngine.ini not found")
190     Возвращает ''
192   Записывает в parser значение ugs_utils.IniParser()
194   Защищённый блок — try
195     В контексте — with open(engine_ini, encoding='utf-8') as engine_ini_file
196       Вызывает parser.read_file(engine_ini_file)
198       Записывает в levels значение parser.try_get('/Script/EngineSettings.GameMapsSettings', 'GameDefaultMap')
201     Если not levels
202       Выбрасывает исключение — raise Exception('Default map is not set in DefaultEngine.ini')
204     Записывает в level значение levels[0]
205     Обработчик исключения — except Exception
206       Вызывает LOGGER.warning("Map is not set. Please select 'Level' to run dedicated server.")
208 Возвращает str(level)
```

<a id="sym-2112882"></a>

## migrate_comma_separated_string_to_list

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 211 · function

```
list[str] migrate_comma_separated_string_to_list(value)
```

AST · строки 211–217

```
212 Если isinstance(value, str)
213   Возвращает value.split(",")
215 Если isinstance(value, list)
216   Возвращает value
217 Выбрасывает исключение — raise NotImplementedError("Migration not handled")
```

<a id="sym-2112883"></a>

## override

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 220 · function

```
override(method)
```

AST · строки 220–222

```
221 Операция — '''Decorator to indicate that a method is overriding a base class method.'''
222 Возвращает method
```

<a id="sym-2112884"></a>

## get_parent_dialog_or_window

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 225 · function

```
QtWidgets.QWidget get_parent_dialog_or_window(widget: QtWidgets.QWidget)
```

AST · строки 225–240

```
226 Операция — '''
    Gets the parent dialog or main window of the given widget.

    Args:
        widget : The widget for which to find the parent dialog or main window.
    '''
232 Если widget is None
233   Возвращает None
235 Записывает в parent значение widget.parentWidget()
237 Цикл с условием — while parent and not isinstance(parent, QtWidgets.QDialog) and not isinstance(parent, QtWidgets.QMainWindow)
238   Записывает в parent значение parent.parentWidget()
240 Возвращает parent
```

<a id="sym-2112885"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 246 · function

```
__init__( self, setting: 'Setting', layout: QtWidgets.QFormLayout, device_name: Optional[str] = None)
```

AST · строки 246–254

```
252 Записывает в self.setting значение setting
253 Записывает в self.layout значение layout
254 Записывает в self.device_name значение device_name
```

<a id="sym-2112886"></a>

## get_instance

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 267 · function

```
get_instance(cls)
```

AST · строки 267–270

```
268 Если cls._instance is None
269   Записывает в cls._instance значение cls()
270 Возвращает cls._instance
```

<a id="sym-2112887"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 281 · function

```
__init__(self, max_milliseconds_per_batch=1000//60)
```

AST · строки 281–295

```
285 Если self.__class__._instance is not None
286   Выбрасывает исключение — raise Exception("This class is a singleton!")
288 Записывает в self.__class__._instance значение self
290 Вызывает super().__init__()
292 Обновляет self.pending_settings операцией : List[BatchItemToCreateUI] = с []
293 Записывает в self.max_milliseconds_per_batch значение max_milliseconds_per_batch
294 Записывает в self.batch_timer значение QtCore.QTimer()
295 Вызывает self.batch_timer.timeout.connect(self.process_next_batch)
```

<a id="sym-2112888"></a>

## add_setting

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 297 · function

```
add_setting( self, setting: 'Setting', form_layout: QtWidgets.QFormLayout, override_device_name: Optional[str] = None)
```

AST · строки 297–315

```
302 Операция — '''
    Adds a setting to the batch manager, to be processed later in a batch.

    Args:
        setting : The setting instance to add.
        form_layout : The layout to add the setting widget to.
        override_device_name : The device name to override. Can be None.
    '''
311 Вызывает self.pending_settings.append(BatchItemToCreateUI(setting, form_layout, override_device_name))
314 Если not self.batch_timer.isActive()
315   Вызывает self.batch_timer.start(0)
```

<a id="sym-2112889"></a>

## process_next_batch

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 317 · function

```
process_next_batch(self)
```

AST · строки 317–345

```
318 Операция — '''
    Processes the next batch of settings, replacing placeholders with the actual widgets.
    '''
321 Записывает в start_time значение QtCore.QElapsedTimer()
322 Вызывает start_time.start()
324 Записывает в settings_done_count значение 0
326 Цикл с условием — while self.pending_settings
327   Записывает в batchitem значение self.pending_settings.pop(0)
328   Обновляет settings_done_count операцией += с 1
331   Записывает в owner значение get_parent_dialog_or_window(batchitem.layout)
332   Если not owner or not owner.isVisible()
333     Переходит к следующей итерации — continue
335   Вызывает batchitem.setting.add_setting_to_layout(batchitem)
338   Если start_time.elapsed() > self.max_milliseconds_per_batch
339     Выходит из ближайшего цикла или switch — break
341 Если not self.pending_settings
342   Вызывает self.batch_timer.stop()
345 Вызывает self.signal_batch_completed.emit(settings_done_count, self.has_pending_work())
```

<a id="sym-2112890"></a>

## has_pending_work

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 347 · function

```
has_pending_work(self)
```

AST · строки 347–348

```
348 Возвращает len(self.pending_settings) > 0
```

<a id="sym-2112891"></a>

## _filter_value

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 380 · function

```
_filter_value(self, value)
```

AST · строки 380–387

```
381 Операция — '''
    Filter function to modify the incoming value before updating or
    overriding the setting.

    The base class implementation does not apply any filtering to values.
    '''
387 Возвращает value
```

<a id="sym-2112892"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 389 · function

```
__init__( self, attr_name: str, nice_name: str, value, tool_tip: Optional[str] = None, show_ui: bool = True, allow_reset: bool = True, migrate_data: Optional[Callable[[Any], None]] = None, category: str = 'Misc', allow_override_style: bool = True, )
```

AST · строки 389–458

```
401 Операция — '''
    Create a new Setting object.

    Args:
        attr_name   : Internal name.
        nice_name   : Display name.
        value       : The initial value of this Setting.
        tool_tip    : Tooltip to show in the UI for this Setting.
        show_ui     : Whether to show this Setting in the Settings UI.
        allow_reset : Allows showing a reset button when the value differs from the default.
        migrate_data: Optional function to migrate data already stored when value structure changes.
        category    : Used for UI grouping with other properties.
    '''
414 Вызывает super().__init__()
416 Записывает в self.attr_name значение attr_name
417 Записывает в self.nice_name значение nice_name
418 Записывает в self.category значение category
419 Записывает в self.allow_override_style значение allow_override_style
421 Операция — ''' updating_widgets is a flag to avoid update recursion. 
    The Setting value or override cannot be set when True, except the first
    time in the recursion.
    '''
425 Записывает в self.updating_widgets значение False
427 Записывает в value значение self._filter_value(value)
428 Записывает в self._original_value значение self._value = value
434 Записывает в self._overrides значение {}
443 Записывает в self._base_widget значение None
444 Записывает в self._override_widgets значение {}
445 Записывает в self._on_setting_changed_lambdas значение {}
448 Записывает в self._allow_reset значение allow_reset
449 Записывает в self._base_reset_widget значение None
450 Записывает в self._reset_override_widgets значение {}
452 Записывает в self._migrate_data значение migrate_data
454 Обновляет self._get_json_override_fn операцией : Optional[Callable[[Any], Any]] = с None
455 Обновляет self._config_set_override_fn операцией : Optional[Callable[[Any], Any]] = с None
457 Записывает в self.tool_tip значение tool_tip
458 Записывает в self.show_ui значение show_ui
```

<a id="sym-2112893"></a>

## with_get_json_override_fn

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 460 · function

```
with_get_json_override_fn(self, fn: Callable[[Any], Any])
```

AST · строки 460–462

```
461 Записывает в self._get_json_override_fn значение fn
462 Возвращает self
```

<a id="sym-2112894"></a>

## with_config_set_override_fn

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 464 · function

```
with_config_set_override_fn(self, fn: Callable[[Any], Any])
```

AST · строки 464–466

```
465 Записывает в self._config_set_override_fn значение fn
466 Возвращает self
```

<a id="sym-2112895"></a>

## is_overridden

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 468 · function

```
bool is_overridden(self, device_name: str)
```

AST · строки 468–469

```
469 Возвращает device_name in self._overrides
```

<a id="sym-2112896"></a>

## remove_override

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 471 · function

```
remove_override(self, device_name: str)
```

AST · строки 471–472

```
472 Вызывает self._overrides.pop(device_name, None)
```

<a id="sym-2112897"></a>

## update_value

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 474 · function

```
update_value(self, new_value)
```

AST · строки 474–499

```
475 Операция — ''' Sets the base value of this setting.
    Use override_value to override the value for a given device_name.
    '''
480 Если self.updating_widgets
481   Завершает вызов без значения
484 Записывает в self.updating_widgets значение True
486 Защищённый блок — try
487   Записывает в new_value значение self._filter_value(new_value)
489   Если self._value == new_value
490     Завершает вызов без значения
492   Записывает в old_value значение self._value
493   Записывает в self._value значение new_value
495   Вызывает self.signal_setting_changed.emit(old_value, self._value)
496   Вызывает self._refresh_reset_base_widget()
497 finally
499   Записывает в self.updating_widgets значение False
```

<a id="sym-2112898"></a>

## override_value

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 501 · function

```
override_value(self, device_name: str, override)
```

AST · строки 501–529

```
502 Операция — ''' Overrides the base value of this setting for the given device_name

    Args:
        device_name : The device name associated with the new override value.
        override    : The value associated with the device_name.
    '''
509 Если self.updating_widgets
510   Завершает вызов без значения
513 Записывает в self.updating_widgets значение True
515 Защищённый блок — try
516   Записывает в override значение self._filter_value(override)
519   Если (device_name in self._overrides and self._overrides[device_name] == override)
521     Завершает вызов без значения
523   Записывает в self._overrides[device_name] значение override
524   Вызывает self.signal_setting_overridden.emit(device_name, self._value, override)
526   Вызывает self._refresh_reset_override_widget(device_name)
527 finally
529   Записывает в self.updating_widgets значение False
```

<a id="sym-2112899"></a>

## get_value

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 531 · function

```
get_value(self, device_name: Optional[str] = None)
```

AST · строки 531–544

```
532 Операция — ''' Reads the value of this setting.

    Args:
        device_name : Use to read the value overridden for the given device_name
    '''
537 Вложенное определение — def get_value(self, device_name: Optional[str] = None):
543 Записывает в value значение get_value(self, device_name)
544 Возвращает self._migrate_data(value) if self._migrate_data is not None else value
```

<a id="sym-2112900"></a>

## get_value::get_value

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 537 · function

```
get_value::get_value(self, device_name: Optional[str] = None)
```

AST · строки 537–541

```
538 Защищённый блок — try
539   Возвращает self._overrides[device_name]
540   Обработчик исключения — except KeyError
541     Возвращает self._value
```

<a id="sym-2112901"></a>

## get_value_json

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 546 · function

```
get_value_json(self, device_name: Optional[str] = None)
```

AST · строки 546–553

```
548 Записывает в value значение self.get_value(device_name)
550 Если self._get_json_override_fn
551   Записывает в value значение self._get_json_override_fn(value)
553 Возвращает value
```

<a id="sym-2112902"></a>

## update_value_from_config

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 555 · function

```
update_value_from_config(self, new_value)
```

AST · строки 555–560

```
557 Если self._config_set_override_fn
558   Записывает в new_value значение self._config_set_override_fn(new_value)
560 Вызывает self.update_value(new_value)
```

<a id="sym-2112903"></a>

## override_value_from_config

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 562 · function

```
override_value_from_config(self, device_name: str, override)
```

AST · строки 562–567

```
564 Если self._config_set_override_fn
565   Записывает в override значение self._config_set_override_fn(override)
567 Вызывает self.override_value(device_name, override)
```

<a id="sym-2112904"></a>

## on_device_name_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 569 · function

```
on_device_name_changed(self, old_name: str, new_name: str)
```

AST · строки 569–574

```
570 Если old_name in self._overrides.keys()
571   Записывает в self._overrides[new_name] значение self._overrides.pop(old_name)
573 Если old_name in self._override_widgets.keys()
574   Записывает в self._override_widgets[new_name] значение (self._override_widgets.pop(old_name))
```

<a id="sym-2112905"></a>

## reset

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 576 · function

```
reset(self)
```

AST · строки 576–579

```
577 Записывает в self._value значение self._original_value
578 Записывает в self._overrides значение {}
579 Записывает в self._override_widgets значение {}
```

<a id="sym-2112906"></a>

## _create_widgets

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 581 · function

```
Union[QtWidgets.QWidget,QtWidgets.QLayout] _create_widgets( self, override_device_name: Optional[str] = None)
```

AST · строки 581–599

```
584 Операция — '''
    Create the widgets necessary to manipulate this Setting in the UI.

    Settings that can appear in the UI must provide their own
    implementation of this function. If override highlighting is desired,
    the implementation should also set the override widget member variable.

    This function should return the "top-level" widget or layout. In
    some cases such as the BoolSetting this will just be a QCheckBox,
    whereas in others like the FilePathSetting, this will be a QHBoxLayout
    that contains line edit and button widgets.
    '''
596 Выбрасывает исключение — raise NotImplementedError( f'No UI for Setting "{self.nice_name}". ' 'Settings that are intended to display in the UI must ' 'derive from the Setting class and override _create_widgets().')
```

<a id="sym-2112907"></a>

## _on_widget_value_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 601 · function

```
_on_widget_value_changed( self, new_value, override_device_name: Optional[str] = None)
```

AST · строки 601–625

```
604 Операция — '''
    Update this Setting in response to a change in value caused by UI
    manipulation.

    The value is applied as an override if appropriate, in which case if
    an override widget has been identified, it will be highlighted.

    It should not be necessary to override this function in derived
    classes.
    '''
614 Если override_device_name is None
615   Вызывает self.update_value(new_value)
616   Вызывает self._refresh_reset_override_widgets()
617   Завершает вызов без значения
619 Записывает в old_value значение self.get_value(override_device_name)
620 Если new_value != old_value
621   Вызывает self.override_value(override_device_name, new_value)
623 Если self.allow_override_style
624   Если (widget := self.get_widget(override_device_name))
625     Вызывает sb_widgets.set_qt_property(widget, "override", self.is_overridden(override_device_name))
```

<a id="sym-2112908"></a>

## _on_setting_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 627 · function

```
_on_setting_changed( self, new_value, override_device_name: Optional[str] = None)
```

AST · строки 627–639

```
630 Операция — '''
    Callback invoked when the value of this Setting changes.

    This can be implemented in derived classes to update the appropriate
    UI elements in response to value changes *not* initiated by the
    Setting's UI. The default implementation does nothing. '''
639 Операция — pass
```

<a id="sym-2112909"></a>

## _on_setting_overridden

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 641 · function

```
_on_setting_overridden( self, new_value, override_device_name: str)
```

AST · строки 641–653

```
645 Операция — '''
    Callback invoked when the override value of this Setting changes.

    This can be implemented in derived classes to update the appropriate
    UI elements.

    The default implementation does nothing.
    '''
653 Операция — pass
```

<a id="sym-2112910"></a>

## create_ui

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 655 · function

```
None create_ui( self, override_device_name: Optional[str] = None, form_layout: Optional[QtWidgets.QFormLayout] = None)
```

AST · строки 655–672

```
660 Операция — '''
    Create the UI for this Setting. The widget will be added incrementally by the batch manager.
    '''
665 Если not self.show_ui
666   Возвращает None
668 Если form_layout
670   Вызывает self.get_create_ui_batch_manager().add_setting(self, form_layout, override_device_name)
672 Возвращает None
```

<a id="sym-2112911"></a>

## add_setting_to_layout

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 674 · function

```
add_setting_to_layout(self, item: BatchItemToCreateUI)
```

AST · строки 674–706

```
675 Операция — '''
    Adds a setting to the provided layout.

    Args:
        item (BatchItemToCreateUI):
            The batch item containing the setting information, layout, and an optional 
            device name.
    '''
685 Записывает в top_level_widget значение self._create_widgets(item.device_name)
687 Записывает в widget значение self.get_widget(item.device_name)
688 Если widget and self.is_overridden(item.device_name)
689   Вызывает sb_widgets.set_qt_property(widget, "override", True)
692 Вызывает self._register_on_setting_changed(top_level_widget, item.device_name)
694 Если top_level_widget and item.layout
697   Записывает в setting_label значение QtWidgets.QLabel()
698   Вызывает setting_label.setText(self.nice_name)
699   Если self.tool_tip
700     Вызывает setting_label.setToolTip(self.tool_tip)
703   Записывает в field_widget значение self._decorate_with_reset_widget(item.device_name, top_level_widget)
706   Вызывает item.layout.addRow(setting_label, field_widget)
```

<a id="sym-2112912"></a>

## get_create_ui_batch_manager

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 709 · function

```
get_create_ui_batch_manager()
```

AST · строки 709–710

```
710 Возвращает SettingsBatchManagerToCreateUI.get_instance()
```

<a id="sym-2112913"></a>

## _pre_on_setting_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 712 · function

```
_pre_on_setting_changed(self, old_value, new_value, override_device_name)
```

AST · строки 712–719

```
713 Операция — ''' Called when the base value of the setting changes. '''
718 Если not self.is_overridden(override_device_name)
719   Вызывает self._on_setting_changed(new_value, override_device_name=override_device_name)
```

<a id="sym-2112914"></a>

## _register_on_setting_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 721 · function

```
_register_on_setting_changed(self, top_level_widget: QtWidgets.QWidget, override_device_name: str)
```

AST · строки 721–751

```
722 Операция — ''' Registers the callbacks when the value of the setting changes. '''
726 Записывает в self_weak_ref значение weakref.ref(self)
728 Вложенное определение — def pre_on_setting_changed_weak(old_value, new_value):
734 Вызывает self.signal_setting_changed.connect(pre_on_setting_changed_weak)
738 Вложенное определение — def on_widget_destroyed_weak(destroyed_object=None):
751 Вызывает top_level_widget.destroyed.connect(on_widget_destroyed_weak)
```

<a id="sym-2112915"></a>

## _register_on_setting_changed::pre_on_setting_changed_weak

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 728 · function

```
_register_on_setting_changed::pre_on_setting_changed_weak(old_value, new_value)
```

AST · строки 728–732

```
729 Операция — ''' Captures override_device_name but not self to avoid memory leaks due to strong reference '''
730 Записывает в self_instance значение self_weak_ref()
731 Если self_instance is not None
732   Вызывает self_instance._pre_on_setting_changed(old_value, new_value, override_device_name)
```

<a id="sym-2112916"></a>

## _register_on_setting_changed::on_widget_destroyed_weak

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 738 · function

```
_register_on_setting_changed::on_widget_destroyed_weak(destroyed_object=None)
```

AST · строки 738–749

```
739 Операция — ''' Captures override_device_name but not self to avoid memory leaks due to strong reference '''
740 Записывает в self_instance значение self_weak_ref()
741 Если self_instance is not None
744   Защищённый блок — try
745     Вызывает self_instance.signal_setting_changed.disconnect(pre_on_setting_changed_weak)
746     Обработчик исключения — except (RuntimeError, TypeError)
747       Операция — pass
749   Вызывает self_instance._on_widget_destroyed(override_device_name=override_device_name)
```

<a id="sym-2112917"></a>

## _on_widget_destroyed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 753 · function

```
_on_widget_destroyed(self, destroyed_object=None, override_device_name: str | None = None)
```

AST · строки 753–759

```
754 Операция — ''' Called when the widget associated with the given override_device_name is destroyed. '''
755 Вызывает self.set_widget(widget=None, override_device_name=override_device_name)
756 Если override_device_name is None
757   Записывает в self._base_reset_widget значение None
758 Иначе
759   Вызывает self._reset_override_widgets.pop(override_device_name, None)
```

<a id="sym-2112918"></a>

## _decorate_with_reset_widget

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 761 · function

```
_decorate_with_reset_widget(self, override_device_name: str, setting_editor_widget: QtWidgets.QWidget)
```

AST · строки 761–798

```
763 Если not self._allow_reset and override_device_name is None
764   Возвращает setting_editor_widget
766 Записывает в horizontal_box значение QtWidgets.QWidget()
767 Записывает в horizontal_layout значение QtWidgets.QHBoxLayout(horizontal_box)
768 Вызывает horizontal_layout.setContentsMargins(0, 0, 0, 0)
769 Вызывает horizontal_layout.setSpacing(3)
771 Если isinstance(setting_editor_widget, QtWidgets.QWidget)
772   Вызывает horizontal_layout.addWidget(setting_editor_widget)
773 Иначе, если isinstance(setting_editor_widget, QtWidgets.QLayout)
774   Вызывает horizontal_layout.addLayout(setting_editor_widget)
776 Записывает в button значение QtWidgets.QPushButton()
777 Записывает в pixmap значение QtGui.QPixmap(":icons/images/reset_to_default.png")
778 Вызывает button.setIcon(QtGui.QIcon(pixmap))
779 Вызывает button.setFlat(True)
780 Вызывает button.setSizePolicy(QtWidgets.QSizePolicy.Maximum, QtWidgets.QSizePolicy.Maximum)
781 Вызывает button.setMaximumWidth(12)
782 Вызывает button.setMaximumHeight(12)
783 Вызывает button.setToolTip("Reset to default")
784 Вызывает button.setFocusPolicy(QtCore.Qt.FocusPolicy.NoFocus)
785 Вызывает button.pressed.connect( lambda override_device_name=override_device_name: self._on_press_reset_override(override_device_name) )
790 Вызывает horizontal_layout.addWidget(button)
791 Записывает в is_base_reset_widget значение override_device_name is None
792 Если is_base_reset_widget
793   Записывает в self._base_reset_widget значение button
794   Вызывает self._refresh_reset_base_widget()
795 Иначе
796   Записывает в self._reset_override_widgets[override_device_name] значение button
797   Вызывает self._refresh_reset_override_widget(override_device_name)
798 Возвращает horizontal_box
```

<a id="sym-2112919"></a>

## _on_press_reset_override

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 800 · function

```
_on_press_reset_override(self, override_device_name: str)
```

AST · строки 800–814

```
801 Если override_device_name is None
802   Вызывает self.remove_override(override_device_name)
803   Вызывает self.update_value(self._original_value)
804   Вызывает self._base_reset_widget.setVisible(False)
805   Вызывает self._refresh_reset_override_widgets()
806   Завершает вызов без значения
808 Если self.is_overridden(override_device_name)
809   Вызывает self.remove_override(override_device_name)
812   Вызывает self._on_widget_value_changed(self._value, override_device_name)
813   Вызывает self._on_setting_changed(self._value, override_device_name=override_device_name)
814   Вызывает self._reset_override_widgets[override_device_name].setVisible(False)
```

<a id="sym-2112920"></a>

## _refresh_reset_base_widget

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 816 · function

```
_refresh_reset_base_widget(self)
```

AST · строки 816–818

```
817 Если self._base_reset_widget
818   Вызывает self._base_reset_widget.setVisible(self._value != self._original_value)
```

<a id="sym-2112921"></a>

## _refresh_reset_override_widgets

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 820 · function

```
_refresh_reset_override_widgets(self)
```

AST · строки 820–822

```
821 Цикл — for device_name in self._overrides.keys()
822   Вызывает self._refresh_reset_override_widget(device_name)
```

<a id="sym-2112922"></a>

## _refresh_reset_override_widget

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 824 · function

```
_refresh_reset_override_widget(self, device_name: str)
```

AST · строки 824–826

```
825 Если device_name in self._reset_override_widgets
826   Вызывает self._reset_override_widgets[device_name].setVisible(self.is_overridden(device_name))
```

<a id="sym-2112923"></a>

## set_widget

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 828 · function

```
set_widget( self, widget: Optional[QtWidgets.QWidget] = None, override_device_name: Optional[str] = None)
```

AST · строки 828–848

```
831 Операция — '''
    Set the widget to be used to manipulate this Setting, or
    this particular device's override of the Setting. A value of None can be provided for the widget to clear any stored widgets. '''
838 Если widget is None
840   Если override_device_name is None
841     Записывает в self._base_widget значение None
842   Иначе
843     Вызывает self._override_widgets.pop(override_device_name, None)
844 Иначе
845   Если override_device_name is None
846     Записывает в self._base_widget значение widget
847   Иначе
848     Записывает в self._override_widgets[override_device_name] значение widget
```

<a id="sym-2112924"></a>

## get_widget

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 850 · function

```
Optional[QtWidgets.QWidget] get_widget( self, override_device_name: Optional[str] = None)
```

AST · строки 850–860

```
853 Операция — '''
    Get the widget to be used to manipulate this Setting, or
    this particular device's override of the Setting. If no such widget was ever specified, None is returned. '''
859 Возвращает self._override_widgets.get( override_device_name, self._base_widget)
```

<a id="sym-2112925"></a>

## _create_widgets

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 868 · function

```
QtWidgets.QCheckBox _create_widgets( self, override_device_name: Optional[str] = None)
```

AST · строки 868–884

```
871 Записывает в check_box значение QtWidgets.QCheckBox()
872 Вызывает check_box.setChecked(self.get_value(override_device_name))
873 Если self.tool_tip
874   Вызывает check_box.setToolTip(self.tool_tip)
876 Вызывает self.set_widget( widget=check_box, override_device_name=override_device_name)
879 Вызывает check_box.stateChanged.connect( lambda state, override_device_name=override_device_name: self._on_widget_value_changed( bool(state), override_device_name=override_device_name))
884 Возвращает check_box
```

<a id="sym-2112926"></a>

## _on_setting_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 886 · function

```
_on_setting_changed( self, new_value: bool, override_device_name: Optional[str] = None)
```

AST · строки 886–892

```
890 Записывает в widget значение self.get_widget(override_device_name=override_device_name)
891 Если widget
892   Вызывает widget.setChecked(new_value)
```

<a id="sym-2112927"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 900 · function

```
__init__( self, *args, is_read_only: bool = False, **kwargs )
```

AST · строки 900–914

```
906 Операция — '''
    Create a new IntSetting object.

    Args:
        is_read_only    : Whether to make entry field editable or not.
    '''
912 Вызывает super().__init__(*args, **kwargs)
914 Записывает в self.is_read_only значение is_read_only
```

<a id="sym-2112928"></a>

## _create_widgets

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 916 · function

```
QtWidgets.QLineEdit _create_widgets( self, override_device_name: Optional[str] = None)
```

AST · строки 916–939

```
919 Записывает в line_edit значение QtWidgets.QLineEdit()
920 Если self.tool_tip
921   Вызывает line_edit.setToolTip(self.tool_tip)
922 Вызывает line_edit.setValidator(QtGui.QIntValidator())
924 Записывает в value значение str(self.get_value(override_device_name))
925 Вызывает line_edit.setText(value)
926 Вызывает line_edit.setCursorPosition(0)
927 Вызывает line_edit.setReadOnly(self.is_read_only)
929 Вызывает self.set_widget( widget=line_edit, override_device_name=override_device_name)
932 Вызывает line_edit.editingFinished.connect( lambda line_edit=line_edit, override_device_name=override_device_name: self._on_widget_value_changed( int(line_edit.text()), override_device_name=override_device_name))
939 Возвращает line_edit
```

<a id="sym-2112929"></a>

## _on_setting_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 941 · function

```
_on_setting_changed( self, new_value: int, override_device_name: Optional[str] = None)
```

AST · строки 941–952

```
945 Записывает в widget значение self.get_widget(override_device_name=override_device_name)
946 Если not widget
947   Завершает вызов без значения
949 Записывает в old_value значение int(widget.text())
950 Если new_value != old_value
951   Вызывает widget.setText(str(new_value))
952   Вызывает widget.setCursorPosition(0)
```

<a id="sym-2112930"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 960 · function

```
__init__( self, *args, is_read_only: bool = False, **kwargs )
```

AST · строки 960–974

```
966 Операция — '''
    Create a new FloatSetting object.

    Args:
        is_read_only    : Whether to make entry field editable or not.
    '''
972 Вызывает super().__init__(*args, **kwargs)
974 Записывает в self.is_read_only значение is_read_only
```

<a id="sym-2112931"></a>

## _create_widgets

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 976 · function

```
QtWidgets.QLineEdit _create_widgets( self, override_device_name: Optional[str] = None)
```

AST · строки 976–999

```
979 Записывает в line_edit значение QtWidgets.QLineEdit()
980 Если self.tool_tip
981   Вызывает line_edit.setToolTip(self.tool_tip)
982 Вызывает line_edit.setValidator(QtGui.QDoubleValidator())
984 Записывает в value значение str(self.get_value(override_device_name))
985 Вызывает line_edit.setText(value)
986 Вызывает line_edit.setCursorPosition(0)
987 Вызывает line_edit.setReadOnly(self.is_read_only)
989 Вызывает self.set_widget( widget=line_edit, override_device_name=override_device_name)
992 Вызывает line_edit.editingFinished.connect( lambda line_edit=line_edit, override_device_name=override_device_name: self._on_widget_value_changed( float(line_edit.text()), override_device_name=override_device_name))
999 Возвращает line_edit
```

<a id="sym-2112932"></a>

## _on_setting_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1001 · function

```
_on_setting_changed( self, new_value: float, override_device_name: Optional[str] = None)
```

AST · строки 1001–1012

```
1005 Записывает в widget значение self.get_widget(override_device_name=override_device_name)
1006 Если not widget
1007   Завершает вызов без значения
1009 Записывает в old_value значение float(widget.text())
1010 Если new_value != old_value
1011   Вызывает widget.setText(str(new_value))
1012   Вызывает widget.setCursorPosition(0)
```

<a id="sym-2112933"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1020 · function

```
__init__( self, *args, placeholder_text: str = '', is_read_only: bool = False, **kwargs )
```

AST · строки 1020–1037

```
1027 Операция — '''
    Create a new StringSetting object.

    Args:
        placeholder_text: Placeholder for this Setting's value in the UI. is_read_only : Whether to make entry field editable or not. '''
1034 Вызывает super().__init__(*args, **kwargs)
1036 Записывает в self.placeholder_text значение placeholder_text
1037 Записывает в self.is_read_only значение is_read_only
```

<a id="sym-2112934"></a>

## _create_widgets

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1039 · function

```
QtWidgets.QLineEdit _create_widgets( self, override_device_name: Optional[str] = None)
```

AST · строки 1039–1066

```
1042 Записывает в line_edit значение QtWidgets.QLineEdit()
1043 Если self.tool_tip
1044   Вызывает line_edit.setToolTip(self.tool_tip)
1046 Записывает в value значение str(self.get_value(override_device_name))
1047 Вызывает line_edit.setText(value)
1048 Вызывает line_edit.setPlaceholderText(self.placeholder_text)
1049 Вызывает line_edit.setCursorPosition(0)
1050 Вызывает line_edit.setReadOnly(self.is_read_only)
1052 Вызывает self.set_widget( widget=line_edit, override_device_name=override_device_name)
1055 Вложенное определение — def on_editing_finished():
1064 Вызывает line_edit.editingFinished.connect(on_editing_finished)
1066 Возвращает line_edit
```

<a id="sym-2112935"></a>

## _create_widgets::on_editing_finished

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1055 · function

```
_create_widgets::on_editing_finished()
```

AST · строки 1055–1062

```
1056 Вызывает self._on_widget_value_changed( line_edit.text().strip(), override_device_name=override_device_name)
1062 Вызывает line_edit.setText(self.get_value(override_device_name))
```

<a id="sym-2112936"></a>

## _on_setting_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1068 · function

```
_on_setting_changed( self, new_value: str, override_device_name: Optional[str] = None)
```

AST · строки 1068–1079

```
1072 Записывает в widget значение self.get_widget(override_device_name=override_device_name)
1073 Если not widget
1074   Завершает вызов без значения
1076 Записывает в old_value значение widget.text().strip()
1077 Если new_value != old_value
1078   Вызывает widget.setText(new_value)
1079   Вызывает widget.setCursorPosition(0)
```

<a id="sym-2112937"></a>

## _getFileSystemPath

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1091 · function

```
str _getFileSystemPath( self, parent: Optional[QtWidgets.QWidget] = None, start_path: str = '')
```

AST · строки 1091–1097

```
1094 Выбрасывает исключение — raise NotImplementedError( f'Setting "{self.nice_name}" uses the FileSystemPathSetting ' 'class directly. A derived class (e.g. DirectoryPathSetting or ' 'FilePathSetting) must be used instead.')
```

<a id="sym-2112938"></a>

## _getStartPath

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1099 · function

```
str _getStartPath(self)
```

AST · строки 1099–1107

```
1100 Операция — ''' Returns a reasonable start path for the file dialog'''
1102 Записывает в start_path значение str(pathlib.Path.home())
1104 Если (SETTINGS.LAST_BROWSED_PATH and os.path.exists(SETTINGS.LAST_BROWSED_PATH))
1105   Записывает в start_path значение SETTINGS.LAST_BROWSED_PATH
1107 Возвращает start_path
```

<a id="sym-2112939"></a>

## _create_widgets

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1109 · function

```
QtWidgets.QHBoxLayout _create_widgets( self, override_device_name: Optional[str] = None)
```

AST · строки 1109–1139

```
1112 Записывает в line_edit значение super()._create_widgets( override_device_name=override_device_name)
1115 Записывает в edit_layout значение QtWidgets.QHBoxLayout()
1116 Вызывает edit_layout.addWidget(line_edit)
1118 Записывает в browse_btn значение QtWidgets.QPushButton('Browse')
1119 Вызывает browse_btn.setFocusPolicy(QtCore.Qt.FocusPolicy.NoFocus)
1120 Вызывает edit_layout.addWidget(browse_btn)
1122 Вложенное определение — def on_browse_clicked():
1137 Вызывает browse_btn.clicked.connect(on_browse_clicked)
1139 Возвращает edit_layout
```

<a id="sym-2112940"></a>

## _create_widgets::on_browse_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1122 · function

```
_create_widgets::on_browse_clicked()
```

AST · строки 1122–1135

```
1123 Записывает в start_path значение self._getStartPath()
1125 Записывает в fs_path значение self._getFileSystemPath( parent=browse_btn, start_path=start_path)
1127 Если len(fs_path) > 0 and os.path.exists(fs_path)
1128   Записывает в fs_path значение os.path.normpath(fs_path)
1130   Вызывает self._on_widget_value_changed( fs_path, override_device_name=override_device_name)
1134   Записывает в SETTINGS.LAST_BROWSED_PATH значение os.path.dirname(fs_path)
1135   Вызывает SETTINGS.save()
```

<a id="sym-2112941"></a>

## _getFileSystemPath

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1148 · function

```
str _getFileSystemPath( self, parent: Optional[QtWidgets.QWidget] = None, start_path: str = '')
```

AST · строки 1148–1152

```
1151 Возвращает QtWidgets.QFileDialog.getExistingDirectory( parent=parent, dir=start_path)
```

<a id="sym-2112942"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1161 · function

```
__init__( self, *args, file_path_filter: str = '', **kwargs )
```

AST · строки 1161–1175

```
1167 Операция — '''
    Create a new FilePathSetting object.

    Args:
        file_path_filter: Filter to use in the file browser.
    '''
1173 Вызывает super().__init__(*args, **kwargs)
1175 Записывает в self.file_path_filter значение file_path_filter
```

<a id="sym-2112943"></a>

## _getStartPath

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1177 · function

```
str _getStartPath(self)
```

AST · строки 1177–1185

```
1178 Операция — ''' Override from base class'''
1180 Записывает в current_path значение self.get_value()
1182 Если os.path.exists(current_path)
1183   Возвращает current_path
1185 Возвращает super()._getStartPath()
```

<a id="sym-2112944"></a>

## _getFileSystemPath

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1187 · function

```
str _getFileSystemPath( self, parent: Optional[QtWidgets.QWidget] = None, start_path: str = '' )
```

AST · строки 1187–1196

```
1191 Операция — ''' Override from base class'''
1193 Записывает в file_path, _ значение QtWidgets.QFileDialog.getOpenFileName( parent=parent, dir=start_path, filter=self.file_path_filter)
1196 Возвращает file_path
```

<a id="sym-2112945"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1205 · function

```
__init__( self, *args, placeholder_text: str = '', is_read_only: bool = False, **kwargs )
```

AST · строки 1205–1215

```
1213 Обновляет self.truncate_files_with_extensions операцией : list[str] = с []
1215 Вызывает super().__init__(*args, placeholder_text=placeholder_text, is_read_only=is_read_only, **kwargs)
```

<a id="sym-2112946"></a>

## _filter_value

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1217 · function

```
str _filter_value(self, value: Optional[str])
```

AST · строки 1217–1233

```
1218 Операция — '''
    Clean the p4 path value by removing whitespace and trailing '/'.
    '''
1221 Если not value
1222   Возвращает ''
1224 Записывает в value значение value.strip()
1227 Записывает в value_lower значение value.lower()
1228 Цикл — for ext in self.truncate_files_with_extensions
1229   Если value_lower.endswith(ext.lower())
1230     Записывает в value значение value[:value.rfind('/')]
1231     Выходит из ближайшего цикла или switch — break
1233 Возвращает value.rstrip('/')
```

<a id="sym-2112947"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1242 · function

```
__init__( self, *args, possible_values: Optional[list] = None, **kwargs )
```

AST · строки 1242–1256

```
1248 Операция — '''
    Create a new OptionSetting object.

    Args:
        possible_values: Possible values for this Setting.
    '''
1254 Вызывает super().__init__(*args, **kwargs)
1256 Записывает в self.possible_values значение possible_values or []
```

<a id="sym-2112948"></a>

## _create_widgets

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1258 · function

```
NonScrollableComboBox _create_widgets( self, override_device_name: Optional[str] = None, *, widget_class: Type[NonScrollableComboBox] = NonScrollableComboBox )
```

AST · строки 1258–1280

```
1262 Записывает в combo значение widget_class()
1263 Если self.tool_tip
1264   Вызывает combo.setToolTip(self.tool_tip)
1266 Цикл — for value in self.possible_values
1267   Вызывает combo.addItem(str(value), value)
1269 Вызывает combo.setCurrentIndex( combo.findData(self.get_value(override_device_name)))
1272 Вызывает self.set_widget(widget=combo, override_device_name=override_device_name)
1275 Вызывает combo.currentIndexChanged.connect( lambda index, override_device_name=override_device_name, combo=combo: self._on_widget_value_changed( combo.itemData(index), override_device_name=override_device_name))
1280 Возвращает combo
```

<a id="sym-2112949"></a>

## _on_setting_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1282 · function

```
_on_setting_changed( self, new_value, override_device_name: Optional[str] = None)
```

AST · строки 1282–1295

```
1286 Записывает в widget значение self.get_widget(override_device_name=override_device_name)
1287 Если not widget
1288   Завершает вызов без значения
1290 Записывает в old_value значение widget.currentText()
1291 Записывает в new_str_value значение str(new_value)
1292 Если new_str_value != old_value
1293   Записывает в index значение widget.findText(new_str_value)
1294   Если index != -1
1295     Вызывает widget.setCurrentIndex(index)
```

<a id="sym-2112950"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1306 · function

```
__init__( self, *args, refresh_callback: Optional[Callable[[Optional[str]], None]] = None, **kwargs )
```

AST · строки 1306–1322

```
1312 Операция — '''
    Args:
        refresh_callback: If provided, a refresh button is shown next to
            the combo. Clicking it invokes the callback with the override
            device name; the callback is expected to (eventually) call
            update_possible_values().
    '''
1319 Вызывает super().__init__(*args, **kwargs)
1320 Записывает в self._refresh_callback значение refresh_callback
1321 Вызывает self.signal_possible_values_changed.connect( self._refresh_possible_values)
```

<a id="sym-2112951"></a>

## update_possible_values

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1324 · function

```
update_possible_values(self, possible_values: list)
```

AST · строки 1324–1332

```
1325 Операция — '''
    Replace the set of selectable options and refresh any live widgets.
    '''
1328 Если self.possible_values == possible_values
1329   Завершает вызов без значения
1331 Записывает в self.possible_values значение list(possible_values)
1332 Вызывает self.signal_possible_values_changed.emit()
```

<a id="sym-2112952"></a>

## _refresh_possible_values

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1335 · function

```
_refresh_possible_values(self)
```

AST · строки 1335–1349

```
1336 Записывает в widgets значение {None: self._base_widget, **self._override_widgets}
1337 Цикл — for device_name, widget in widgets.items()
1338   Если widget is None
1339     Переходит к следующей итерации — continue
1344   В контексте — with QtCore.QSignalBlocker(widget)
1345     Вызывает widget.model().removeRows(1, widget.count() - 1)
1346     Записывает в selected_values значение self.get_value(device_name)
1347     Вызывает widget.add_items( selected_values, self.possible_values or selected_values)
1349     Вызывает widget.on_stateChanged(None)
```

<a id="sym-2112953"></a>

## _create_widgets

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1351 · function

```
sb_widgets.MultiSelectionComboBox|QtWidgets.QHBoxLayout _create_widgets( self, override_device_name: Optional[str] = None )
```

AST · строки 1351–1392

```
1354 Записывает в combo значение sb_widgets.MultiSelectionComboBox()
1355 Если self.tool_tip
1356   Вызывает combo.setToolTip(self.tool_tip)
1358 Записывает в selected_values значение self.get_value(override_device_name)
1359 Записывает в possible_values значение ( self.possible_values if len(self.possible_values) > 0 else selected_values)
1362 Вызывает combo.add_items(selected_values, possible_values)
1364 Вызывает self.set_widget( widget=combo, override_device_name=override_device_name)
1367 Вызывает combo.signal_selection_changed.connect( lambda entries, override_device_name=override_device_name: self._on_widget_value_changed( entries, override_device_name=override_device_name))
1372 Если self._refresh_callback is None
1373   Возвращает combo
1377 Вызывает combo.setSizePolicy( QtWidgets.QSizePolicy.Expanding, QtWidgets.QSizePolicy.Preferred)
1380 Записывает в btn_refresh значение sb_widgets.ControlQPushButton()
1381 Вызывает btn_refresh.setIcon(QtGui.QIcon(':/icons/images/icon_refresh.png'))
1382 Вызывает btn_refresh.setProperty("frameless", True)
1383 Вызывает btn_refresh.setToolTip("Refresh list")
1384 Вызывает btn_refresh.setDefault(False)
1385 Вызывает btn_refresh.setAutoDefault(False)
1386 Вызывает btn_refresh.clicked.connect( lambda: self._refresh_callback(override_device_name))
1389 Записывает в layout значение QtWidgets.QHBoxLayout()
1390 Вызывает layout.addWidget(combo)
1391 Вызывает layout.addWidget(btn_refresh)
1392 Возвращает layout
```

<a id="sym-2112954"></a>

## _on_setting_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1394 · function

```
_on_setting_changed( self, new_value, override_device_name: Optional[str] = None)
```

AST · строки 1394–1419

```
1398 Записывает в widget значение self.get_widget(override_device_name=override_device_name)
1399 Если not widget
1400   Завершает вызов без значения
1402 Записывает в widget_model значение widget.model()
1403 Записывает в widget_items значение [widget_model.item(i, 0) for i in range(widget.count())]
1404 Записывает в widget_items значение [item for item in widget_items if item.isEnabled()]
1406 Записывает в old_value значение [ item.data(QtCore.Qt.UserRole) for item in widget_items if item.checkState() == QtCore.Qt.Checked]
1410 Если new_value != old_value
1411   Записывает в selected_item_texts значение []
1412   Цикл — for item in widget_items
1413     Если item.data(QtCore.Qt.UserRole) in new_value
1414       Вызывает item.setCheckState(QtCore.Qt.Checked)
1415       Вызывает selected_item_texts.append(item.text())
1416     Иначе
1417       Вызывает item.setCheckState(QtCore.Qt.Unchecked)
1419   Вызывает widget.setEditText(widget.separator.join(selected_item_texts))
```

<a id="sym-2112955"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1427 · function

```
__init__( self, array_index: int, editor_widget: QtWidgets.QWidget, insert_item_callback: Optional[Callable[[], None]] = None, duplicate_item_callback: Optional[Callable[[], None]] = None, delete_item_callback: Optional[Callable[[], None]] = None, parent=None )
```

AST · строки 1427–1463

```
1436 Вызывает super().__init__(parent=parent)
1437 Записывает в self._editor_widget значение editor_widget
1438 Записывает в self._insert_item_callback значение insert_item_callback
1439 Записывает в self._duplicate_item_callback значение duplicate_item_callback
1440 Записывает в self._delete_item_callback значение delete_item_callback
1442 Записывает в layout значение QtWidgets.QHBoxLayout(self)
1443 Вызывает layout.setSpacing(1)
1444 Вызывает layout.setContentsMargins(0, 0, 0, 0)
1447 Вызывает layout.addItem( QtWidgets.QSpacerItem(10, 0, QtWidgets.QSizePolicy.Maximum, QtWidgets.QSizePolicy.Maximum) )
1451 Записывает в self._index_label значение QtWidgets.QLabel()
1452 Вызывает self._index_label.setFixedWidth(20)
1453 Вызывает self.update_index(array_index)
1454 Вызывает layout.addWidget(self._index_label)
1456 Вызывает layout.addWidget(editor_widget)
1458 Записывает в element_actions значение DropDownMenuComboBox()
1459 Вызывает element_actions.on_select_option.connect(self._on_view_option_selected)
1460 Вызывает element_actions.addItem(self.INSERT_TEXT)
1461 Вызывает element_actions.addItem(self.DUPLICATE_TEXT)
1462 Вызывает element_actions.addItem(self.DELETE_TEXT)
1463 Вызывает layout.addWidget(element_actions)
```

<a id="sym-2112956"></a>

## _on_view_option_selected

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1465 · function

```
_on_view_option_selected(self, selected_item)
```

AST · строки 1465–1471

```
1466 Если selected_item == self.INSERT_TEXT
1467   Вызывает self._insert_item_callback()
1468 Иначе, если selected_item == self.DUPLICATE_TEXT
1469   Вызывает self._duplicate_item_callback()
1470 Иначе, если selected_item == self.DELETE_TEXT
1471   Вызывает self._delete_item_callback()
```

<a id="sym-2112957"></a>

## editor_widget

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1474 · function

```
editor_widget(self)
```

AST · строки 1474–1475

```
1475 Возвращает self._editor_widget
```

<a id="sym-2112958"></a>

## update_index

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1477 · function

```
update_index(self, index: int)
```

AST · строки 1477–1478

```
1478 Вызывает self._index_label.setText(str(index))
```

<a id="sym-2112959"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1489 · function

```
__init__( self, *args, **kwargs )
```

AST · строки 1489–1503

```
1494 Операция — '''
    Create a new ListSetting object.

    Args:
        value : list
    '''
1500 Вызывает super().__init__(*args, **kwargs)
1502 Записывает в self.array_count_labels значение {}
1503 Записывает в self.element_layouts значение {}
```

<a id="sym-2112960"></a>

## create_element

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1505 · function

```
Tuple[QtWidgets.QWidget,object] create_element(self, override_device_name: str, index: int)
```

AST · строки 1505–1510

```
1506 Операция — '''
    Called when a new array element is supposed to be created.
    @returns The widget to use for editing and the default value for the new array element
    '''
1510 Выбрасывает исключение — raise NotImplementedError("Subclasses must override this")
```

<a id="sym-2112961"></a>

## update_element_value

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1512 · function

```
update_element_value(self, editor_widget: QtWidgets.QWidget, list_value: list, index: int)
```

AST · строки 1512–1516

```
1513 Операция — '''
    Called to update the editor_widget with the the value from list_value[index].
    '''
1516 Выбрасывает исключение — raise NotImplementedError("Subclasses must override this")
```

<a id="sym-2112962"></a>

## _create_widgets

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1518 · function

```
_create_widgets(self, override_device_name: Optional[str] = None)
```

AST · строки 1518–1540

```
1519 Записывает в root значение QtWidgets.QWidget()
1520 Записывает в root_layout значение QtWidgets.QVBoxLayout(root)
1521 Вызывает root_layout.setSpacing(1)
1522 Вызывает root_layout.setContentsMargins(1, 1, 1, 1)
1524 Вызывает root_layout.addWidget( self._create_header(override_device_name) )
1528 Записывает в elements_root значение QtWidgets.QWidget()
1529 Записывает в elements_layout значение QtWidgets.QVBoxLayout(elements_root)
1530 Записывает в self.element_layouts[override_device_name] значение elements_layout
1531 Вызывает elements_layout.setSpacing(1)
1532 Вызывает elements_layout.setContentsMargins(8, 5, 2, 2)
1533 Вызывает root_layout.addWidget( elements_root )
1537 Вызывает self.set_widget( widget=root, override_device_name=override_device_name)
1539 Вызывает self._on_setting_changed(self.get_value(override_device_name), override_device_name)
1540 Возвращает root
```

<a id="sym-2112963"></a>

## _create_header

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1542 · function

```
QtWidgets.QWidget _create_header(self, override_device_name)
```

AST · строки 1542–1584

```
1543 Записывает в header значение QtWidgets.QWidget()
1544 Записывает в header_layout значение QtWidgets.QHBoxLayout(header)
1545 Вызывает header_layout.setSpacing(5)
1546 Вызывает header_layout.setContentsMargins(0, 0, 0, 0)
1548 Записывает в array_count_label значение QtWidgets.QLabel()
1549 Записывает в self.array_count_labels[override_device_name] значение array_count_label
1550 Вызывает array_count_label.setFixedWidth(100)
1551 Вызывает self._update_array_count_label(override_device_name)
1553 Записывает в add_button значение QtWidgets.QPushButton()
1554 Записывает в pixmap значение QtGui.QPixmap(":icons/images/PlusSymbol_12x.png")
1555 Вызывает add_button.setIcon(QtGui.QIcon(pixmap))
1556 Вызывает add_button.setFlat(True)
1557 Вызывает add_button.setSizePolicy(QtWidgets.QSizePolicy.Maximum, QtWidgets.QSizePolicy.Maximum)
1558 Вызывает add_button.setMaximumWidth(12)
1559 Вызывает add_button.setMaximumHeight(12)
1560 Вызывает add_button.setFocusPolicy(QtCore.Qt.FocusPolicy.NoFocus)
1561 Вызывает add_button.pressed.connect( lambda override_device_name=override_device_name: self._on_press_add(override_device_name) )
1566 Записывает в clear_button значение QtWidgets.QPushButton()
1567 Записывает в pixmap значение QtGui.QPixmap(":icons/images/empty_set_12x.png")
1568 Вызывает clear_button.setIcon(QtGui.QIcon(pixmap))
1569 Вызывает clear_button.setFlat(True)
1570 Вызывает clear_button.setSizePolicy(QtWidgets.QSizePolicy.Maximum, QtWidgets.QSizePolicy.Maximum)
1571 Вызывает clear_button.setMaximumWidth(12)
1572 Вызывает clear_button.setMaximumHeight(12)
1573 Вызывает clear_button.setFocusPolicy(QtCore.Qt.FocusPolicy.NoFocus)
1574 Вызывает clear_button.pressed.connect( lambda override_device_name=override_device_name: self._on_press_clear(override_device_name) )
1579 Вызывает header_layout.addWidget(array_count_label)
1580 Вызывает header_layout.addWidget(add_button)
1581 Вызывает header_layout.addWidget(clear_button)
1582 Вызывает header_layout.addItem(QtWidgets.QSpacerItem(0, 0, QtWidgets.QSizePolicy.Expanding, QtWidgets.QSizePolicy.Minimum))
1584 Возвращает header
```

<a id="sym-2112964"></a>

## _update_array_count_label

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1586 · function

```
_update_array_count_label(self, override_device_name: str)
```

AST · строки 1586–1588

```
1587 Записывает в current_value значение self.get_value(override_device_name)
1588 Вызывает self.array_count_labels[override_device_name].setText(f"{len(current_value)} Elements")
```

<a id="sym-2112965"></a>

## _on_press_add

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1590 · function

```
_on_press_add(self, override_device_name: str)
```

AST · строки 1590–1599

```
1591 Записывает в current_value значение self.get_value(override_device_name)
1592 Записывает в row_widget, default_value значение self._create_element_row(override_device_name, len(current_value))
1593 Вызывает self.element_layouts[override_device_name].addWidget( row_widget )
1597 Вызывает self._on_widget_value_changed(current_value + [default_value], override_device_name)
1599 Вызывает self._on_setting_changed(self.get_value(override_device_name), override_device_name)
```

<a id="sym-2112966"></a>

## _on_press_clear

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1601 · function

```
_on_press_clear(self, override_device_name: str)
```

AST · строки 1601–1609

```
1602 Вызывает self._on_widget_value_changed([], override_device_name)
1604 Записывает в container_layout значение self.element_layouts[override_device_name]
1605 Цикл — for i in reversed(range(container_layout.count()))
1606   Вызывает container_layout.itemAt(i).widget().setParent(None)
1609 Вызывает self._on_setting_changed(self.get_value(override_device_name), override_device_name)
```

<a id="sym-2112967"></a>

## _insert_at

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1611 · function

```
_insert_at(self, override_device_name: str, index: int)
```

AST · строки 1611–1623

```
1612 Записывает в current_value значение self.get_value(override_device_name)
1613 Записывает в row_widget, default_value значение self._create_element_row(override_device_name, len(current_value))
1614 Вызывает self.element_layouts[override_device_name].addWidget( row_widget )
1618 Записывает в copied_value значение current_value.copy()
1619 Вызывает copied_value.insert(index, default_value)
1621 Вызывает self._on_widget_value_changed(copied_value, override_device_name)
1623 Вызывает self._on_setting_changed(self.get_value(override_device_name), override_device_name)
```

<a id="sym-2112968"></a>

## _duplicate_at

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1625 · function

```
_duplicate_at(self, override_device_name: str, index: int)
```

AST · строки 1625–1637

```
1626 Записывает в current_value значение self.get_value(override_device_name)
1627 Записывает в row_widget, _ значение self._create_element_row(override_device_name, len(current_value))
1628 Вызывает self.element_layouts[override_device_name].addWidget( row_widget )
1632 Записывает в copied_value значение current_value.copy()
1633 Вызывает copied_value.insert(index, current_value[index])
1635 Вызывает self._on_widget_value_changed(copied_value, override_device_name)
1637 Вызывает self._on_setting_changed(self.get_value(override_device_name), override_device_name)
```

<a id="sym-2112969"></a>

## _remove_at

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1639 · function

```
_remove_at(self, override_device_name: str, index: int)
```

AST · строки 1639–1646

```
1640 Записывает в current_value значение self.get_value(override_device_name)
1641 Записывает в copied_value значение current_value.copy()
1642 Операция — del copied_value[index]
1644 Вызывает self._on_widget_value_changed(copied_value, override_device_name)
1646 Вызывает self._on_setting_changed(self.get_value(override_device_name), override_device_name)
```

<a id="sym-2112970"></a>

## _create_element_row

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1648 · function

```
Tuple[ListRow,object] _create_element_row(self, override_device_name: str, index: int)
```

AST · строки 1648–1660

```
1649 Записывает в editing_widget, default_value значение self.create_element(override_device_name, index)
1650 Записывает в row значение ListRow( index, editing_widget, lambda override_device_name=override_device_name, index=index: self._insert_at(override_device_name, index), lambda override_device_name=override_device_name, index=index: self._duplicate_at(override_device_name, index), lambda override_device_name=override_device_name, index=index: self._remove_at(override_device_name, index) )
1660 Возвращает row, default_value
```

<a id="sym-2112971"></a>

## _on_setting_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1663 · function

```
None _on_setting_changed( self, new_value: list, override_device_name: Optional[str] = None )
```

AST · строки 1663–1669

```
1669 Вызывает self.update_list_ui(new_value=new_value, override_device_name=override_device_name)
```

<a id="sym-2112972"></a>

## _on_setting_overridden

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1672 · function

```
None _on_setting_overridden( self, new_value, override_device_name: str )
```

AST · строки 1672–1678

```
1678 Вызывает self.update_list_ui(new_value=new_value, override_device_name=override_device_name)
```

<a id="sym-2112973"></a>

## update_list_ui

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1680 · function

```
None update_list_ui( self, new_value, override_device_name: str )
```

AST · строки 1680–1715

```
1685 Операция — '''
    Update the UI to reflect the given list value.

    Args:
        new_value (list):
            The new list of values that should be represented in the UI.

        override_device_name (Optional[str]):
            The name of the device to which the override applies.
            If provided, updates the UI for the specific device.
    '''
1697 Записывает в container_layout значение self.element_layouts[override_device_name]
1699 Записывает в new_len значение len(new_value)
1700 Записывает в new_list_is_bigger значение container_layout.count() < new_len
1701 Записывает в new_list_is_smaller значение container_layout.count() > new_len
1702 Если new_list_is_bigger
1703   Цикл — for missing_index in range(container_layout.count(), len(new_value), 1)
1704     Записывает в new_array_row, _ значение self._create_element_row(override_device_name, missing_index)
1705     Вызывает container_layout.addWidget(new_array_row)
1707 Если new_list_is_smaller
1708   Цикл — for added_index in reversed(range(new_len, container_layout.count(), 1))
1709     Вызывает container_layout.itemAt(added_index).widget().deleteLater()
1711 Цикл — for index in range(new_len)
1712   Обновляет array_row операцией : ListRow = с container_layout.itemAt(index).widget()
1713   Вызывает self.update_element_value(array_row.editor_widget, new_value, index)
1715 Вызывает self._update_array_count_label(override_device_name)
```

<a id="sym-2112974"></a>

## _on_widget_destroyed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1717 · function

```
_on_widget_destroyed(self, destroyed_object=None, override_device_name: str | None = None)
```

AST · строки 1717–1722

```
1718 Вызывает super()._on_widget_destroyed(destroyed_object, override_device_name)
1721 Вызывает self.element_layouts.pop(override_device_name, None)
1722 Вызывает self.array_count_labels.pop(override_device_name, None)
```

<a id="sym-2112975"></a>

## create_element

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1731 · function

```
Tuple[QtWidgets.QWidget,object] create_element(self, override_device_name: str, index: int)
```

AST · строки 1731–1737

```
1732 Записывает в line_edit значение QtWidgets.QLineEdit()
1733 Вызывает line_edit.editingFinished.connect( lambda line_edit=line_edit, override_device_name=override_device_name, index=index: self._on_editor_widget_changed(line_edit, override_device_name, index) )
1737 Возвращает line_edit, ""
```

<a id="sym-2112976"></a>

## _on_editor_widget_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1739 · function

```
_on_editor_widget_changed(self, line_edit: QtWidgets.QLineEdit, override_device_name: str, index: int)
```

AST · строки 1739–1753

```
1740 Операция — '''
    Updates the value in the list when the editor widget's value changes. Args: line_edit (QtWidgets.QLineEdit): The line edit widget containing the new value. override_device_name (str): The device name for which the value is being updated. index (int): The index of the element being updated. '''
1748 Записывает в current_list значение self.get_value(override_device_name)
1751 Записывает в copied_value значение current_list.copy()
1752 Записывает в copied_value[index] значение line_edit.text()
1753 Вызывает self._on_widget_value_changed(copied_value, override_device_name)
```

<a id="sym-2112977"></a>

## update_element_value

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1756 · function

```
update_element_value(self, editor_widget: QtWidgets.QLineEdit, list_value: list, index: int)
```

AST · строки 1756–1765

```
1757 Операция — '''
    Updates the editor widget with the value from the list.

    Args:
        editor_widget (QtWidgets.QLineEdit): The widget to be updated.
        list_value (list): The list of values.
        index (int): The index of the value to be set in the widget.
    '''
1765 Вызывает editor_widget.setText(list_value[index])
```

<a id="sym-2112978"></a>

## _create_header

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1768 · function

```
QtWidgets.QWidget _create_header(self, override_device_name: str)
```

AST · строки 1768–1803

```
1769 Операция — '''
    Creates the header widget for the list setting, including the bulk edit button.

    Args:
        override_device_name (str): The device name for which the header is being created.

    Returns:
        QtWidgets.QWidget: The header widget.
    '''
1778 Записывает в header значение super()._create_header(override_device_name)
1779 Записывает в header_layout значение header.layout()
1782 Записывает в pixmap значение QtGui.QPixmap(":icons/images/icon_edit.png")
1784 Записывает в bulk_edit_button значение QtWidgets.QPushButton()
1785 Вызывает bulk_edit_button.setIcon(QtGui.QIcon(pixmap))
1786 Вызывает bulk_edit_button.setToolTip("Bulk Edit")
1787 Вызывает bulk_edit_button.setFlat(True)
1788 Вызывает bulk_edit_button.setSizePolicy(QtWidgets.QSizePolicy.Maximum, QtWidgets.QSizePolicy.Maximum)
1789 Вызывает bulk_edit_button.setMaximumWidth(12)
1790 Вызывает bulk_edit_button.setMaximumHeight(12)
1791 Вызывает bulk_edit_button.setFocusPolicy(QtCore.Qt.FocusPolicy.NoFocus)
1792 Вызывает bulk_edit_button.pressed.connect( lambda override_device_name=override_device_name: self._on_press_bulk_edit(override_device_name) )
1797 Вызывает header_layout.insertWidget(2, bulk_edit_button)
1800 Записывает в separator значение QtWidgets.QSpacerItem(12, 0, QtWidgets.QSizePolicy.Fixed, QtWidgets.QSizePolicy.Minimum)
1801 Вызывает header_layout.insertItem(3, separator)
1803 Возвращает header
```

<a id="sym-2112979"></a>

## _on_press_bulk_edit

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1805 · function

```
_on_press_bulk_edit(self, override_device_name: str)
```

AST · строки 1805–1835

```
1806 Операция — '''
    Opens a dialog to allow bulk editing of the list of strings.

    Args:
        override_device_name (str): The device name for which the bulk edit is being performed.
    '''
1813 Записывает в current_list значение self.get_value(override_device_name)
1816 Записывает в filtered_list значение [item for item in current_list if item.strip()]
1818 Записывает в dialog значение QtWidgets.QDialog()
1819 Вызывает dialog.setWindowTitle(f"Bulk Edit {self.nice_name}")
1820 Записывает в layout значение QtWidgets.QVBoxLayout(dialog)
1822 Записывает в text_edit значение QtWidgets.QPlainTextEdit()
1823 Вызывает text_edit.setPlainText("\n".join(filtered_list))
1824 Вызывает layout.addWidget(text_edit)
1826 Записывает в button_box значение QtWidgets.QDialogButtonBox(QtWidgets.QDialogButtonBox.Ok | QtWidgets.QDialogButtonBox.Cancel)
1827 Вызывает button_box.accepted.connect(dialog.accept)
1828 Вызывает button_box.rejected.connect(dialog.reject)
1829 Вызывает layout.addWidget(button_box)
1831 Записывает в result значение dialog.exec()
1832 Если result == QtWidgets.QDialog.Accepted
1833   Записывает в new_text значение text_edit.toPlainText()
1834   Записывает в new_list значение [line for line in new_text.splitlines() if line.strip()]
1835   Вызывает self._on_widget_value_changed(new_list, override_device_name)
```

<a id="sym-2112980"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1845 · function

```
__init__( self, *args, file_path_filter: str = '', **kwargs )
```

AST · строки 1845–1852

```
1851 Вызывает super().__init__(*args, **kwargs)
1852 Записывает в self.file_path_filter значение file_path_filter
```

<a id="sym-2112981"></a>

## create_element

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1855 · function

```
Tuple[QtWidgets.QWidget,object] create_element(self, override_device_name: str, index: int)
```

AST · строки 1855–1882

```
1856 Записывает в row значение QtWidgets.QWidget()
1857 Записывает в row_layout значение QtWidgets.QHBoxLayout(row)
1858 Вызывает row_layout.setContentsMargins(0, 0, 0, 0)
1859 Вызывает row_layout.setSpacing(2)
1861 Записывает в line_edit значение QtWidgets.QLineEdit()
1862 Вызывает row_layout.addWidget(line_edit)
1864 Записывает в browse_btn значение QtWidgets.QPushButton('Browse')
1865 Вызывает browse_btn.setFocusPolicy(QtCore.Qt.FocusPolicy.NoFocus)
1866 Вызывает row_layout.addWidget(browse_btn)
1869 Записывает в row.line_edit значение line_edit
1870 Записывает в row.browse_btn значение browse_btn
1872 Вызывает line_edit.editingFinished.connect( lambda line_edit=line_edit, override_device_name=override_device_name, index=index: self._on_editor_widget_changed(line_edit, override_device_name, index) )
1877 Вызывает browse_btn.clicked.connect( lambda _checked=False, line_edit=line_edit, override_device_name=override_device_name, index=index: self._on_browse_clicked(line_edit, override_device_name, index) )
1882 Возвращает row, ""
```

<a id="sym-2112982"></a>

## update_element_value

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1885 · function

```
update_element_value(self, editor_widget: QtWidgets.QWidget, list_value: list, index: int)
```

AST · строки 1885–1886

```
1886 Вызывает editor_widget.line_edit.setText(list_value[index])
```

<a id="sym-2112983"></a>

## _on_editor_widget_changed

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1888 · function

```
_on_editor_widget_changed(self, line_edit: QtWidgets.QLineEdit, override_device_name: str, index: int)
```

AST · строки 1888–1894

```
1889 Записывает в current_list значение self.get_value(override_device_name)
1890 Если index >= len(current_list)
1891   Завершает вызов без значения
1892 Записывает в copied_value значение current_list.copy()
1893 Записывает в copied_value[index] значение line_edit.text()
1894 Вызывает self._on_widget_value_changed(copied_value, override_device_name)
```

<a id="sym-2112984"></a>

## _get_start_path

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1896 · function

```
str _get_start_path(self, current_value: str)
```

AST · строки 1896–1901

```
1897 Если current_value and os.path.exists(current_value)
1898   Возвращает current_value
1899 Если SETTINGS.LAST_BROWSED_PATH and os.path.exists(SETTINGS.LAST_BROWSED_PATH)
1900   Возвращает SETTINGS.LAST_BROWSED_PATH
1901 Возвращает str(pathlib.Path.home())
```

<a id="sym-2112985"></a>

## _on_browse_clicked

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1903 · function

```
_on_browse_clicked(self, line_edit: QtWidgets.QLineEdit, override_device_name: str, index: int)
```

AST · строки 1903–1917

```
1904 Записывает в start_path значение self._get_start_path(line_edit.text())
1905 Записывает в fs_path, _ значение QtWidgets.QFileDialog.getOpenFileName( parent=line_edit, dir=start_path, filter=self.file_path_filter)
1908 Если not fs_path
1909   Завершает вызов без значения
1911 Записывает в fs_path значение os.path.normpath(fs_path)
1912 Вызывает line_edit.setText(fs_path)
1914 Записывает в SETTINGS.LAST_BROWSED_PATH значение os.path.dirname(fs_path)
1915 Вызывает SETTINGS.save()
1917 Вызывает self._on_editor_widget_changed(line_edit, override_device_name, index)
```

<a id="sym-2112986"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1939 · function

```
__init__( self, categories: list[str], verbosity_levels: list[str], parent: Optional[QtCore.QObject] = None)
```

AST · строки 1939–1967

```
1944 Операция — '''
    Create a new LoggingModel object.

    Args:
        categories      : List of logging category names.
        verbosity_levels: List of possible verbosity level settings for
                          a category.
        parent          : The QObject parent of this object.
    '''
1953 Вызывает super().__init__(parent=parent)
1955 Записывает в self._categories значение categories or []
1956 Записывает в self._user_categories значение []
1957 Записывает в self._verbosity_levels значение verbosity_levels or []
1959 Вызывает self.setColumnCount(LoggingModel.NUM_COLUMNS)
1960 Вызывает self.setHorizontalHeaderLabels(['Category', 'Verbosity Level'])
1961 Вызывает self.horizontalHeaderItem( LoggingModel.CATEGORY_COLUMN).setToolTip( 'The name of the category of logging messages')
1964 Вызывает self.horizontalHeaderItem( LoggingModel.VERBOSITY_COLUMN).setToolTip( 'The level of verbosity at which to emit messages for the ' 'category')
```

<a id="sym-2112987"></a>

## categories

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1970 · function

```
list[str] categories(self)
```

AST · строки 1970–1971

```
1971 Возвращает self._categories
```

<a id="sym-2112988"></a>

## user_categories

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1974 · function

```
list[str] user_categories(self)
```

AST · строки 1974–1975

```
1975 Возвращает self._user_categories
```

<a id="sym-2112989"></a>

## verbosity_levels

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1978 · function

```
list[str] verbosity_levels(self)
```

AST · строки 1978–1979

```
1979 Возвращает self._verbosity_levels
```

<a id="sym-2112990"></a>

## is_user_category

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1981 · function

```
bool is_user_category(self, category: str)
```

AST · строки 1981–1988

```
1982 Операция — '''
    Returns True if the given category was added after the
    model was initialized.
    '''
1986 Возвращает ( category in self.user_categories and category not in self.categories)
```

<a id="sym-2112991"></a>

## add_user_category

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 1990 · function

```
bool add_user_category(self, category: str)
```

AST · строки 1990–2006

```
1991 Операция — '''
    Adds a row for the category to the model.

    Returns True if the category was added, or False otherwise.
    '''
1996 Если category in self.categories or category in self.user_categories
1997   Возвращает False
1999 Вызывает self._user_categories.append(category)
2001 Записывает в root_item значение self.invisibleRootItem()
2003 Вызывает root_item.appendRow( [QtGui.QStandardItem(category), QtGui.QStandardItem(None)])
2006 Возвращает True
```

<a id="sym-2112992"></a>

## remove_user_category

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2008 · function

```
bool remove_user_category(self, category: str)
```

AST · строки 2008–2030

```
2009 Операция — '''
    Removes the category from the model.

    Returns True if the category was removed, or False otherwise.
    '''
2014 Если not self.is_user_category(category)
2015   Возвращает False
2017 Вызывает self._user_categories.remove(category)
2019 Записывает в category_items значение self.findItems( category, column=LoggingModel.CATEGORY_COLUMN)
2021 Если not category_items
2022   Возвращает False
2024 Записывает в root_item значение self.invisibleRootItem()
2026 Записывает в row значение category_items[0].index().row()
2028 Вызывает root_item.removeRow(row)
2030 Возвращает True
```

<a id="sym-2112993"></a>

## category_at

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2032 · function

```
category_at(self, index: QtCore.QModelIndex)
```

AST · строки 2032–2033

```
2033 Возвращает self.invisibleRootItem().child(index.row(), LoggingModel.CATEGORY_COLUMN).text()
```

<a id="sym-2112994"></a>

## category_verbosities

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2036 · function

```
collections.OrderedDict category_verbosities(self)
```

AST · строки 2036–2053

```
2037 Операция — '''
    Returns the data currently stored in the model as a dictionary
    mapping each category name to a verbosity level (or None).
    '''
2041 Записывает в value значение collections.OrderedDict()
2043 Записывает в root_item значение self.invisibleRootItem()
2045 Цикл — for row in range(root_item.rowCount())
2046   Записывает в category_item значение root_item.child( row, LoggingModel.CATEGORY_COLUMN)
2048   Записывает в verbosity_level_item значение root_item.child( row, LoggingModel.VERBOSITY_COLUMN)
2051   Записывает в value[category_item.text()] значение verbosity_level_item.text() or None
2053 Возвращает value
```

<a id="sym-2112995"></a>

## category_verbosities

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2056 · function

```
category_verbosities( self, value: Optional[dict[str, Optional[str]]])
```

AST · строки 2056–2084

```
2059 Операция — '''
    Sets the data in the model using the given dictionary of category
    names to verbosity levels (or None).
    '''
2063 Записывает в value значение value or collections.OrderedDict()
2066 Записывает в value значение collections.OrderedDict(sorted(value.items(), key=lambda item: str(item[0]).lower()))
2068 Вызывает self.beginResetModel()
2069 Записывает в count_before значение self.rowCount()
2071 Записывает в root_item значение self.invisibleRootItem()
2072 Цикл — for category, verbosity_level in value.items()
2073   Если (category not in self._categories and category not in self._user_categories)
2075     Вызывает self._user_categories.append(category)
2077   Вызывает root_item.appendRow( [QtGui.QStandardItem(category), QtGui.QStandardItem(verbosity_level)])
2083 Вызывает self.removeRows(0, count_before)
2084 Вызывает self.endResetModel()
```

<a id="sym-2112996"></a>

## flags

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2086 · function

```
QtCore.Qt.ItemFlags flags(self, index: QtCore.QModelIndex)
```

AST · строки 2086–2098

```
2087 Операция — '''
    Returns the item flags for the item at the given index.
    '''
2090 Если not index.isValid()
2091   Возвращает QtCore.Qt.ItemIsEnabled
2093 Записывает в item_flags значение (QtCore.Qt.ItemIsEnabled | QtCore.Qt.ItemIsSelectable)
2095 Если index.column() == LoggingModel.VERBOSITY_COLUMN
2096   Обновляет item_flags операцией |= с QtCore.Qt.ItemIsEditable
2098 Возвращает item_flags
```

<a id="sym-2112997"></a>

## __init__

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2109 · function

```
__init__( self, verbosity_levels: list[str], parent: QtWidgets.QTreeView)
```

AST · строки 2109–2116

```
2113 Вызывает super().__init__(parent=parent)
2114 Записывает в self._verbosity_levels значение verbosity_levels or []
2115 Записывает в self._parent значение parent
2116 Записывает в self._selected_categories значение []
```

<a id="sym-2112998"></a>

## createEditor

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2118 · function

```
sb_widgets.NonScrollableComboBox createEditor( self, parent: QtWidgets.QWidget, option: QtWidgets.QStyleOptionViewItem, index: QtCore.QModelIndex)
```

AST · строки 2118–2142

```
2122 Записывает в editor значение sb_widgets.NonScrollableComboBox(parent)
2123 Вызывает editor.addItems(self._verbosity_levels)
2126 Записывает в current_value значение index.model().data(index)
2127 Если current_value in self._verbosity_levels
2128   Записывает в current_index значение self._verbosity_levels.index(current_value)
2129   Вызывает editor.setCurrentIndex(current_index)
2131 Записывает в edited_category значение self._parent.model().category_at(index)
2132 Вызывает editor.onHoverScrollBox.connect( lambda edited_category=edited_category: self.on_hover_combo_box(edited_category) )
2137 Вызывает editor.activated.connect( lambda combo_index, editor=editor: self.on_current_index_changed(combo_index, editor) )
2142 Возвращает editor
```

<a id="sym-2112999"></a>

## setEditorData

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2144 · function

```
setEditorData( self, editor: QtWidgets.QWidget, index: QtCore.QModelIndex)
```

AST · строки 2144–2148

```
2146 Вызывает editor.blockSignals(True)
2147 Вызывает editor.setCurrentIndex(editor.currentIndex())
2148 Вызывает editor.blockSignals(False)
```

<a id="sym-2113000"></a>

## setModelData

Plugins/VirtualProduction/Switchboard/Source/Switchboard/switchboard/config.py, строка 2150 · function

```
setModelData( self, editor: QtWidgets.QWidget, model: QtCore.QAbstractItemModel, index: QtCore.QModelIndex)
```

AST · строки 2150–2153

```
2153 Вызывает model.setData(index, editor.currentText() or None)
```

