"""Behavioral checks against the pinned CPU reference."""
import json
import tempfile
import unittest
from pathlib import Path

import numpy as np
from reference import SENTENCES, generate, load_model


class ReferenceTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.model = load_model()
        cls.data = generate(cls.model)

    def test_vectors_and_similarity(self):
        vectors = np.array(self.data["embeddings"])
        similarity = np.array(self.data["cosine_similarity"])
        self.assertEqual(vectors.shape, (len(SENTENCES), 384))
        self.assertTrue(np.isfinite(vectors).all())
        np.testing.assert_allclose(np.linalg.norm(vectors, axis=1), 1, atol=1e-5)
        self.assertAlmostEqual(similarity[0, 5], 1, delta=1e-5)
        np.testing.assert_allclose(similarity, similarity.T, atol=1e-6)

    def test_individual_and_batch(self):
        individually = self.model.encode(SENTENCES, batch_size=1, normalize_embeddings=True,
                                         show_progress_bar=False, device="cpu")
        np.testing.assert_allclose(individually, self.data["embeddings"], atol=1e-5, rtol=0)

    def test_padding_and_truncation(self):
        ids = self.data["input_ids"]
        masks = self.data["attention_masks"]
        self.assertEqual(len(ids[-1]), 256)
        self.assertEqual(sum(masks[-1]), 256)
        self.assertLess(sum(masks[0]), 256)
        for row, mask in zip(ids, masks):
            self.assertEqual(mask, sorted(mask, reverse=True))
            self.assertTrue(all(token == self.model.tokenizer.pad_token_id
                                for token, active in zip(row, mask) if not active))
        full = self.model.tokenizer(SENTENCES[-1], truncation=False)["input_ids"]
        self.assertGreater(len(full), 256)
        self.assertEqual(ids[-1][-1], self.model.tokenizer.sep_token_id)

    def test_fixture_serialization_and_repeat(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "fixture.json"
            path.write_text(json.dumps(self.data), encoding="utf-8")
            saved = json.loads(path.read_text(encoding="utf-8"))
            self.assertEqual(saved["input_ids"], self.data["input_ids"])
        repeated = generate(self.model)
        np.testing.assert_allclose(repeated["embeddings"], self.data["embeddings"], atol=1e-6, rtol=0)
        np.testing.assert_allclose(repeated["cosine_similarity"], self.data["cosine_similarity"], atol=1e-6, rtol=0)


if __name__ == "__main__":
    unittest.main()
