from setuptools import setup
from setuptools.command.install import install
import shutil, os, sys

class PostInstallCommand(install):
    def run(self):
        install.run(self)
        if sys.platform == 'win32':
            dlls = ['secure_comm_capi.dll', 'secure_comm_core.dll']
            src = os.path.abspath(os.path.join('..', '..', 'build', 'Release'))
            dst = os.path.abspath(os.path.dirname(__file__))
            for dll in dlls:
                shutil.copy(os.path.join(src, dll), dst)

setup(
    cmdclass={'install': PostInstallCommand},
)
