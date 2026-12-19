# Sondeo de la API de Blender instalada: motores, formatos, codecs y contornos.
import bpy, sys
R = bpy.types.RenderSettings.bl_rna.properties
print("VERSION", bpy.app.version_string)
print("MOTORES", [e.identifier for e in R['engine'].enum_items])
IF = bpy.types.ImageFormatSettings.bl_rna.properties
print("FORMATOS", [e.identifier for e in IF['file_format'].enum_items])
print("PROF_COLOR", [e.identifier for e in IF['color_depth'].enum_items])
FF = bpy.types.FFmpegSettings.bl_rna.properties
print("CONTENEDORES", [e.identifier for e in FF['format'].enum_items])
print("CODECS", [e.identifier for e in FF['codec'].enum_items])
print("freestyle", 'use_freestyle' in R.keys())
print("objeto tipos", [e.identifier for e in bpy.types.Object.bl_rna.properties['type'].enum_items])
print("modificadores", [e.identifier for e in bpy.types.Modifier.bl_rna.properties['type'].enum_items if 'LINE' in e.identifier or 'GREASE' in e.identifier or 'SOLID' in e.identifier])
print("datos gp", [a for a in dir(bpy.data) if 'grease' in a])
EE = bpy.types.SceneEEVEE.bl_rna.properties
print("EEVEE props", [p for p in EE.keys() if any(k in p for k in ('taa','ray','shadow','gtao','fast','bloom','clamp','volum','horizon'))])
V = bpy.types.ColorManagedViewSettings.bl_rna.properties
print("VIEW", [e.identifier for e in V['view_transform'].enum_items] if 'view_transform' in V.keys() else None)
print("LOOKS", [e.identifier for e in V['look'].enum_items][:40])
print("gpu", bpy.context.preferences.addons.keys())
try:
    prefs = bpy.context.preferences.addons['cycles'].preferences
    prefs.refresh_devices()
    print("CYCLES DEV", [(d.name, d.type) for d in prefs.devices])
except Exception as e:
    print("cycles prefs", e)
