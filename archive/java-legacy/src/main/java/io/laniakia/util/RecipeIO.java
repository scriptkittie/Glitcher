package io.laniakia.util;

import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.List;
import java.util.Map;
import java.util.Properties;

import io.laniakia.algo.GlitchAlgorithm;
import io.laniakia.algo.GlitchController;

/** Reads and writes portable effect-chain recipes (no source image is embedded). */
public final class RecipeIO {
	private static final String VERSION = "1";
	private RecipeIO() { }

	public static void save(Path path, GlitchController controller) throws IOException {
		Properties p = new Properties();
		p.setProperty("recipe.version", VERSION);
		List<GlitchAlgorithm> algorithms = controller.getAlgorithmList();
		p.setProperty("effects.count", Integer.toString(algorithms.size()));
		for (int i = 0; i < algorithms.size(); i++) {
			GlitchAlgorithm a = algorithms.get(i);
			String prefix = "effect." + i + ".";
			if (a.getName() == null) throw new IOException("Effect has no registered type: " + a);
			p.setProperty(prefix + "type", a.getName().name());
			p.setProperty(prefix + "seed", Long.toString(a.getSeed()));
			p.setProperty(prefix + "iterations", Integer.toString(a.getIterations()));
			List<Map.Entry<String, Object>> params = new ArrayList<>(a.getPixelGlitchParameters().entrySet());
			params.sort(Comparator.comparing(Map.Entry::getKey));
			p.setProperty(prefix + "params.count", Integer.toString(params.size()));
			for (int j = 0; j < params.size(); j++) {
				Object value = params.get(j).getValue();
				if (!(value instanceof Number || value instanceof Boolean || value instanceof String))
					throw new IOException("Unsupported parameter value for " + params.get(j).getKey());
				String key = prefix + "param." + j + ".";
				p.setProperty(key + "name", params.get(j).getKey());
				p.setProperty(key + "type", value instanceof Boolean ? "boolean" : value instanceof Number ? "number" : "string");
				p.setProperty(key + "value", value.toString());
			}
		}
		try (OutputStream out = Files.newOutputStream(path)) { p.store(out, "Glitch Kernel effect recipe"); }
	}

	public static GlitchController load(Path path) throws Exception {
		Properties p = new Properties();
		try (InputStream in = Files.newInputStream(path)) { p.load(in); }
		if (!VERSION.equals(p.getProperty("recipe.version"))) throw new IOException("Unsupported recipe version");
		int count = Integer.parseInt(p.getProperty("effects.count", "-1"));
		if (count < 0 || count > 1000) throw new IOException("Invalid effect count");
		GlitchController controller = new GlitchController();
		for (int i = 0; i < count; i++) {
			String prefix = "effect." + i + ".";
			GlitchTypes type = GlitchTypes.valueOf(p.getProperty(prefix + "type"));
			int paramCount = Integer.parseInt(p.getProperty(prefix + "params.count", "0"));
			if (paramCount < 0 || paramCount > 1000) throw new IOException("Invalid parameter count");
			java.util.Map<String, Object> params = new java.util.LinkedHashMap<>();
			for (int j = 0; j < paramCount; j++) {
				String key = prefix + "param." + j + ".";
				String name = p.getProperty(key + "name");
				String value = p.getProperty(key + "value");
				if (name == null || value == null) throw new IOException("Incomplete effect parameter");
				switch (p.getProperty(key + "type")) {
				case "boolean": params.put(name, Boolean.valueOf(value)); break;
				case "number": params.put(name, parseNumber(value)); break;
				case "string": params.put(name, value); break;
				default: throw new IOException("Invalid parameter type");
				}
			}
			GlitchAlgorithm a = controller.addAlgorithm(type, params);
			a.setSeed(Long.parseLong(p.getProperty(prefix + "seed")));
			a.setIterations(Integer.parseInt(p.getProperty(prefix + "iterations")));
			if (a.getIterations() < 1 || a.getIterations() > 10000) throw new IOException("Invalid iteration count");
		}
		return controller;
	}

	private static Number parseNumber(String s) throws IOException {
		try { if (s.contains(".") || s.contains("e") || s.contains("E")) return Double.valueOf(s); return Integer.valueOf(s); }
		catch (NumberFormatException ex) { throw new IOException("Invalid numeric parameter", ex); }
	}
}
